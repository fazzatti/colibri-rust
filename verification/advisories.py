#!/usr/bin/env python3
"""Audit every lockfile. Keep historical contracts separate from maintained dependencies."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

from inventory import ROOT

# The five original guest projects are input data for exact Wasm reproduction.
# No exception applies to an SDK, example application, consumer or verification tool.
GUESTS = {
    "examples/contract-bindings/contract/Cargo.lock",
    "examples/contract/contract/Cargo.lock",
    "examples/delegated-signers/contracts/Cargo.lock",
    "examples/sep41-token/contract/Cargo.lock",
    "examples/webauth/contracts/Cargo.lock",
}
ACTIVE = {
    "Cargo.lock", "examples/Cargo.lock", "examples/contract-bindings/consumer/Cargo.lock",
    "verification/quality/Cargo.lock", "verification/proofs/Cargo.lock",
    "verification/consumers/Cargo.lock", "stellar-colibri-testkit/enforcing-host/Cargo.lock",
}
EXAMPLES = ROOT / "verification/fixtures/example-fixtures.json"
REFERENCE = "d2f0ae7d636f31e5f7431d9427924252e73d37cf"
# Each record identifies the advisory, package and exact version in a frozen guest.
GUEST_FINDINGS = {
    ("yanked", "serde", "1.0.229"),
    ("yanked", "serde_core", "1.0.229"),
    ("yanked", "serde_derive", "1.0.229"),
    ("yanked", "pin-project-lite", "0.2.17"),
    ("RUSTSEC-2026-0387", "crypto-bigint", "0.5.5"),
    ("RUSTSEC-2026-0620", "curve25519-dalek", "4.1.3"),
    ("RUSTSEC-2026-0620", "curve25519-dalek", "5.0.0"),
    ("RUSTSEC-2026-0649", "serde_json", "1.0.151"),
    ("RUSTSEC-2026-0650", "serde_json", "1.0.151"),
    ("RUSTSEC-2026-0659", "serde_json", "1.0.151"),
    *((f"RUSTSEC-2026-{number:04}", "heapless", "0.8.0") for number in range(574, 583)),
}


def files(root=ROOT):
    raw = subprocess.check_output([
        "git", "ls-files", "-z", "--cached", "--others", "--exclude-standard",
        "--", "Cargo.lock", "*/Cargo.lock"
    ], cwd=root)
    locks = {entry for entry in raw.decode().split("\0") if entry}
    if locks != ACTIVE | GUESTS:
        raise ValueError(f"Review lockfile inventory {sorted(locks ^ (ACTIVE | GUESTS))}")
    return sorted(ACTIVE) + sorted(GUESTS)


def guest(path, data, reference):
    if path not in GUESTS:
        return False
    if (reference["commit"] != REFERENCE or
            reference["files"][path] != hashlib.sha256(data).hexdigest()):
        raise ValueError(f"Guest source changed. Review its dependencies and rebuild {path}.")
    return True


def review(report, frozen=False):
    issues = report["vulnerabilities"]
    if (not report["database"]["advisory-count"] or not report["lockfile"]["dependency-count"]
            or report["settings"]["ignore"] or report["settings"]["target_arch"]
            or report["settings"]["target_os"] or report["settings"]["severity"]
            or "unsound" not in report["settings"]["informational_warnings"]
            or len(issues["list"]) != issues["count"] or issues["found"] != bool(issues["list"])):
        raise ValueError("Incomplete advisory scan")
    findings, historical = [], []
    for group, rows in [("vulnerability", issues["list"]), *report["warnings"].items()]:
        for row in rows:
            package = row["package"]
            advisory = row.get("advisory") or {}
            item = (advisory.get("id", group), package["name"], package["version"])
            if group in {"unmaintained", "notice"}:
                print("  Warning", *item)
            elif frozen and group in {"vulnerability", "unsound", "yanked"} and item in GUEST_FINDINGS:
                historical.append(item)
            else:
                findings.append(item)
    return sorted(findings), sorted(historical)


def scan(path, *, offline):
    command = [os.environ.get("CARGO_AUDIT", "cargo-audit"), "audit",
               "--json", "--file", path, "--deny", "unsound", "--deny", "yanked"]
    if offline:
        command.extend(["--no-fetch", "--no-yanked"])
    result = subprocess.run(command, cwd=ROOT, text=True, capture_output=True)
    if result.stderr:
        print(result.stderr, file=sys.stderr, end="")
    if result.returncode not in (0, 1) or "error:" in result.stderr.lower():
        raise ValueError(f"Advisory database or registry lookup failed for {path}")
    report = json.loads(result.stdout)
    return result.returncode, report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true", help="local advisory snapshot, skip yanked versions")
    args = parser.parse_args()
    if args.offline:
        print("Local diagnostic only. Registry yanks and advisory database freshness are unchecked.")
    reference = json.loads(EXAMPLES.read_text())
    directory = ROOT / "target/advisories"
    directory.mkdir(parents=True, exist_ok=True)
    failures = []
    known = set()
    for path in files():
        file = ROOT / path
        if file.is_symlink() or not file.is_file():
            raise ValueError(f"Missing regular file {path}")
        content = file.read_bytes()
        frozen = guest(path, content, reference)
        print("Checking", path, "(pinned upstream guest)" if frozen else "(maintained)", flush=True)
        code, report = scan(path, offline=args.offline)
        if content != file.read_bytes():
            raise ValueError(f"Lockfile changed during audit {path}")
        (directory / (path.replace("/", "-") + ".json")).write_text(json.dumps(report, indent=2) + "\n")
        findings, historical = review(report, frozen)
        if code and not findings and not historical:
            raise ValueError(f"Unexplained audit failure for {path}")
        for finding in findings:
            print("  Blocked", *finding)
            failures.append((path, finding))
        if historical:
            print(f"  {len(historical)} findings in the original reference lock. See target/advisories.")
            known.update(historical)
    for row in sorted(known):
        print("Historical guest dependency", *row)
    if failures:
        raise SystemExit(f"Blocked by {len(failures)} dependency findings.")
    print(f"Checked {len(ACTIVE)} maintained lockfiles and {len(GUESTS)} original contract lockfiles.")
    if known:
        print("Historical guest sources have known advisories. Use only for isolated reproduction.")


if __name__ == "__main__":
    main()
