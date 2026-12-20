#!/usr/bin/env python3
"""Prove the checked Rust decisions, verify the models and demand negative controls."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from proof_controls import (PROOFS, MODELS, PRODUCTION, KANI_CONTROLS, MODEL_CONTROLS, SMT,
                            change, kani_controls, model_controls)
from proof_tools import ROOT, DAFNY, KANI, Z3, with_z3, setup_kani, setup_dafny, require_kani, require_dafny

OUT = ROOT / "target" / "formal"


def audit():
    wrappers = (PROOFS / "lib.rs").read_text()
    files = {p.name: p.read_text() for p in PROOFS.glob("*.rs")}
    imports = re.findall(r'^#\[path = "(.+)"\]', wrappers, re.M)
    if {str((PROOFS / path).resolve().relative_to(ROOT)) for path in imports} != set(map(str, PRODUCTION)):
        raise ValueError("Kani must read the production decision modules directly")
    harnesses = set()
    for filename, source in files.items():
        if re.search(r"kani::(?:stub|assume\(false|unwind\(0\))|should_panic|kani::proof_for_contract", source):
            raise ValueError(f"Unexpected proof directive in {filename}")
        names = re.findall(r"^#\[kani::proof\]\n(?:#\[kani::unwind\(\d+\)\]\n)?fn (\w+)\(\)", source, re.M)
        harnesses.update(Path(filename).stem + "::" + name for name in names)
    controls = {name for name, *_ in KANI_CONTROLS}
    if harnesses != controls or len(harnesses) != len(KANI_CONTROLS) or len(harnesses) < 31 or not SMT < harnesses:
        raise ValueError(f"Every Rust proof needs a failing negative control {harnesses ^ controls}")

    source = "\n".join(files.values())
    for path in PRODUCTION:
        code = (ROOT / path).read_text()
        if re.search(r"cfg.*\bkani\b", code):
            raise ValueError(f"Conditional proof logic in {path}")
        for function in re.findall(r"\bpub (?:const )?fn (\w+)\(", code):
            if not re.search(rf"\b{function}\(", source):
                raise ValueError(f"No proof calls {function} in {path}")

    for name, path, before, after, expected in KANI_CONTROLS:
        change((ROOT / path).read_text(), before, after)
        if f'"{expected}"' not in files[name.split("::")[0] + ".rs"]:
            raise ValueError(f"Missing safety assertion for {name}")
    models = sorted(MODELS.glob("*.dfy"))
    if {f.stem for f in models} != {stem for stem, *_ in MODEL_CONTROLS} or len(models) < 9:
        raise ValueError("Every Dafny model needs a negative control")
    claims = []
    for path in models:
        code = path.read_text()
        if re.search(r"\b(?:assume|expect|axiom|extern)\b|verify\s+false|{:only|{:focus|decreases\s*\*", code):
            raise ValueError(f"Unchecked Dafny directive in {path}")
        claims.extend(re.findall(r"^\s*lemma (\w+)\(", code, re.M))
    if len(claims) < 40:
        raise ValueError("Review changes to the Dafny claims")
    for stem, claim, before, after in MODEL_CONTROLS:
        code = (MODELS / (stem + ".dfy")).read_text()
        if "lemma " + claim + "(" not in code:
            raise ValueError(f"Missing claim {claim}")
        change(code, before, after)
    print(f"Audited {len(harnesses)} Rust harnesses and {len(claims)} mathematical lemmas.", flush=True)
    return harnesses, models, claims


def digest():
    paths = [ROOT / src for src in PRODUCTION]
    paths.extend(PROOFS.glob("*.rs"))
    paths.extend([PROOFS / "Cargo.toml", PROOFS / "Cargo.lock"])
    paths.extend(MODELS.glob("*.dfy"))
    paths.extend([Path(__file__), Path(__file__).with_name("proof_controls.py"),
                  Path(__file__).with_name("proof_tools.py")])
    return {str(p.resolve().relative_to(ROOT)): sha256(p.read_bytes()).hexdigest() for p in sorted(paths)}


def verify(command, cwd, filename, env=None):
    print("+", *map(str, command), flush=True)
    with subprocess.Popen(command, cwd=cwd, env=env, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True) as proc:
        with (OUT / filename).open("w") as log:
            for line in proc.stdout:
                print(line, end="", flush=True)
                log.write(line)
    if proc.returncode:
        raise ValueError(f"Verification failed. See {OUT / filename}")
    return (OUT / filename).read_text()


def check_kani(text, harnesses):
    names = re.findall(r"Checking harness ([\w:]+)\.\.\.", text)
    n = len(harnesses)
    if (set(names) != harnesses or len(names) != n or text.count("VERIFICATION:- SUCCESSFUL") != n
            or f"Complete - {n} successfully verified harnesses, 0 failures, {n} total." not in text):
        raise ValueError(f"Incomplete solver results. Missing {harnesses - set(names)}")


def check_models(text):
    result = re.search(r"program verifier finished with (\d+) verified, 0 errors", text)
    if not result or int(result[1]) < 88 or "Warning:" in text:
        raise ValueError("Dafny did not verify the expected models without warnings")
    return int(result[1])


def rust_checks(harnesses, jobs, include_controls):
    # Retain the direct boundary identity in the SAT group. Check the full
    # integer quotient and remainder relation using SMT on the same production code.
    launcher, base = require_kani()
    with with_z3(base) as env:
        for names, solver, filename in [
            (harnesses - SMT, [], "kani.log"),
            (SMT, ["--cbmc-args", "--z3"], "kani-smt.log"),
        ]:
            select = [arg for name in sorted(names) for arg in ("--harness", name)]
            checked = verify([launcher, "kani", "--output-format", "terse", "--jobs", jobs,
                              "-Z", "unstable-options", "--harness-timeout", "180s", "--exact",
                              *select, *solver], PROOFS, filename, env=env)
            check_kani(checked, names)
        if include_controls:
            kani_controls(launcher, env, OUT / "controls")


def main(args):
    harnesses, models, lemmas = audit()
    if args.audit:
        return
    before = digest()
    controls = OUT / "controls"
    controls.mkdir(exist_ok=True, parents=True)
    summary = {"inputs": before, "negativeControls": not args.proofs_only}
    if args.setup:
        # The pinned Dafny release also supplies the Z3 used by CBMC.
        setup_dafny()
    if not args.models_only:
        if args.setup:
            setup_kani()
        rust_checks(harnesses, args.jobs, not args.proofs_only)
        summary["kani"] = dict(version=KANI, harnesses=sorted(harnesses), z3=Z3, smt=sorted(SMT),
                               controls=0 if args.proofs_only else len(KANI_CONTROLS))
    if not args.rust_only:
        dafny = require_dafny()
        checked = verify([dafny, "verify", *models, "--cores", args.jobs, "--verification-time-limit", "30"],
                         ROOT, "models.log")
        verified = check_models(checked)
        if not args.proofs_only:
            model_controls(dafny, controls)
        summary["dafny"] = dict(version=DAFNY, verified=verified, lemmas=lemmas,
                                controls=0 if args.proofs_only else len(MODEL_CONTROLS))
    if digest() != before:
        raise ValueError("Sources changed during verification. Rerun against the final inputs.")
    full = not (args.rust_only or args.models_only or args.proofs_only)
    report = OUT / ("summary.json" if full else "partial.json")
    report.write_text(json.dumps(summary, indent=2) + "\n")
    print("Formal checks passed", report)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--setup", action="store_true", help="provision the pinned tools in .local/formal")
    parser.add_argument("--jobs", default=str(min(3, os.cpu_count() or 1)), help="parallel solver jobs")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--rust-only", action="store_true", help="only check production Rust paths")
    mode.add_argument("--models-only", action="store_true", help="only check the Dafny models")
    mode.add_argument("--audit", action="store_true", help="validate the proof inventory without solvers")
    parser.add_argument("--proofs-only", action="store_true", help="skip mutation controls during development")
    args = parser.parse_args()
    if not args.jobs.isdecimal() or int(args.jobs) < 1:
        parser.error("--jobs must be a positive integer")
    try:
        main(args)
    except (ValueError, subprocess.SubprocessError, OSError) as e:
        print(e, file=sys.stderr)
        raise SystemExit(1)
