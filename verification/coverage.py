#!/usr/bin/env python3
"""Run branch coverage, patch coverage and the line-based CRAP gate."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

import branches
import inventory
import patch_coverage
import quality

ROOT = inventory.ROOT
TOOLS = ROOT / ".local" / "quality"
NIGHTLY = "nightly-2026-08-21"
LLVM_COV = "0.9.4"


def run(*args, env=None):
    print("+", *map(str, args), flush=True)
    subprocess.run(args, check=True, cwd=ROOT, env=env)


def check_output(env, *cmd):
    result = subprocess.run(cmd, cwd=ROOT, env=env, text=True, capture_output=True)
    return result.stdout.strip() if result.returncode == 0 else ""


def prepare(stable, setup):
    env = os.environ.copy()
    if not shutil.which("rustup"):
        raise SystemExit("Install Rust with rustup before configuring coverage.")
    env["PATH"] = os.pathsep.join([str(TOOLS / "bin"), env["PATH"]])
    if check_output(env, "cargo", "llvm-cov", "--version") != f"cargo-llvm-cov {LLVM_COV}":
        if not setup:
            raise SystemExit(f"Use --setup to install cargo-llvm-cov {LLVM_COV} under {TOOLS}.")
        run("cargo", "install", "cargo-llvm-cov", "--version", LLVM_COV,
            "--locked", "--root", TOOLS, env=env)
    if stable:
        return env
    local = dict(env, RUSTUP_HOME=str(TOOLS / "rustup"))
    for candidate in (local, env):
        if check_output(candidate, "rustup", "which", "--toolchain", NIGHTLY, "rustc"):
            components = check_output(candidate, "rustup", "component", "list",
                                      "--toolchain", NIGHTLY, "--installed")
            if "llvm-tools" in components:
                return dict(candidate, RUSTUP_TOOLCHAIN=NIGHTLY)
    if not setup:
        raise SystemExit(f"Use --setup to install {NIGHTLY} and llvm-tools under {TOOLS}.")
    run("rustup", "toolchain", "install", NIGHTLY, "--no-self-update", "--profile", "minimal",
        "--component", "llvm-tools-preview", env=local)
    return dict(local, RUSTUP_TOOLCHAIN=NIGHTLY)


def digest():
    return inventory.rust_digest()


def coverage(args):
    stable = args.stable
    report = ROOT / "target" / ("stable-coverage" if stable else "coverage")
    report.mkdir(parents=True, exist_ok=True)
    # Never let an interrupted attempt masquerade as a completed report.
    (report / "summary.json").unlink(missing_ok=True)
    info, lines = report / "llvm.json", report / "lines.lcov"
    env = prepare(stable, args.setup)
    if args.offline:
        env["CARGO_NET_OFFLINE"] = "true"
    env["CARGO_LLVM_COV_TARGET_DIR"] = str(
        ROOT / "target" / ("stable-cov-target" if stable else "llvm-cov-target"))
    env.pop("LLVM_COV_FLAGS", None)
    env.pop("CARGO_LLVM_COV_FLAGS", None)
    tool = ("cargo", "llvm-cov")
    flags = () if stable else ("--branch",)
    run("rustc", "--version", env=env)
    run(*tool, "--version", env=env)
    before = digest()
    run(*tool, "clean", "--workspace", env=env)
    run(*tool, "--locked", "--workspace", "--all-features", *flags, "--no-report", env=env)
    run(*tool, "report", *flags, "--json", "--output-path", info, env=env)
    # LCOV is a separate line-location check. Branch and function data come
    # from unfiltered JSON, including the async branches the LCOV exporter
    # cannot handle on the pinned Apple Silicon nightly.
    run(*tool, "report", *flags, "--lcov", "--skip-functions", "--output-path", lines,
        env=dict(env, LLVM_COV_FLAGS="--skip-branches"))
    if not args.no_html:
        run(*tool, "report", *flags, "--html", "--output-dir", report, env=env)
    if before != digest():
        raise SystemExit("Sources changed during coverage. Repeat against a stable snapshot.")
    [data] = json.loads(info.read_text())["data"]
    expected = inventory.sources()
    print("LLVM counts", json.dumps(data["totals"]), flush=True)
    inventory.verify(data, expected, branches=not stable)
    raw = branches.inspect(data, expected, branches=not stable)
    print("All raw source outcomes executed", raw, flush=True)
    if not stable:
        quality.main(info, lines, report / "crap.json")
        patch_coverage.main(lines, report / "patch.json", args.base, local=not args.committed)
    if before != digest():
        raise SystemExit("Sources changed during coverage. Repeat against a stable snapshot.")
    manifest = dict(sources=before, compiler=check_output(env, "rustc", "--version"),
                    cargoLlvmCov=LLVM_COV, llvm=data["totals"], sourceOutcomes=raw)
    (report / "summary.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print("Coverage gates passed", report, flush=True)


def read_report(report, current):
    summary = report / "summary.json"
    if not summary.is_file():
        raise ValueError("No completed coverage report. Run make coverage first.")
    data = json.loads(summary.read_text())
    if data["sources"] != current:
        raise ValueError("Coverage predates the current sources or tests. Run make coverage again.")
    return data


def summarize(counts, risk):
    print(f"{'Metric':<14}{'Covered':>10}{'Total':>10}{'Missed':>10}{'Coverage':>12}")
    for metric in ("lines", "functions", "regions", "branches"):
        row = counts[metric]
        missed = row["count"] - row["covered"]
        print(f"{metric.title():<14}{row['covered']:>10,}{row['count']:>10,}{missed:>10,}{row['percent']:>11.2f}%")
    print(f"Max CRAP {risk['maxCrapLineProxy']:.2f}   Max complexity {risk['maxComplexity']}   "
          f"Limit {risk['complexityLimit']}   Definitions {risk['analyzedFunctions']:,}")


def review(args):
    report = ROOT / "target/coverage"
    data = read_report(report, digest())
    info, lines, scores = report / "llvm.json", report / "lines.lcov", report / "crap.json"
    if args.check or args.crap:
        [raw] = json.loads(info.read_text())["data"]
        if raw["totals"] != data["llvm"]:
            raise ValueError("Inconsistent LLVM coverage. Run make coverage again.")
        if args.check:
            paths = inventory.sources()
            inventory.verify(raw, paths, branches=True)
            branches.inspect(raw, paths, branches=True)
            patch_coverage.main(lines, report / "patch.json", args.base, local=not args.committed)
        else:
            quality.main(info, lines, scores)
    summarize(data["llvm"], json.loads(scores.read_text()))
    print("HTML", report / "html/index.html")
    print("LCOV", lines)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--setup", action="store_true", help="install missing tools in .local/quality")
    parser.add_argument("--offline", action="store_true", help="use cached Cargo dependencies")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--summary", action="store_true", help="show current totals without running tests")
    mode.add_argument("--check", action="store_true", help="validate existing LLVM reports")
    mode.add_argument("--crap", action="store_true", help="rescore existing coverage")
    mode.add_argument("--stable", action="store_true", help="additional stable line, function and region check")
    parser.add_argument("--base", default=os.getenv("PATCH_BASE", "origin/main"), help="Git revision for patch coverage")
    parser.add_argument("--committed", action="store_true", help="require committed production sources in CI")
    parser.add_argument("--no-html", action="store_true", help="omit the HTML view")
    args = parser.parse_args()
    if args.offline:
        os.environ["CARGO_NET_OFFLINE"] = "true"
    try:
        if args.summary or args.check or args.crap:
            review(args)
        else:
            coverage(args)
    except (subprocess.CalledProcessError, ValueError, FileNotFoundError) as e:
        print(e, file=sys.stderr)
        raise SystemExit(1)
