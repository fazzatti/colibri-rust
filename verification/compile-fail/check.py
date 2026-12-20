"""Compile the deliberately invalid consumers and verify all diagnostics."""
import collections
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
FIXTURE = HERE / "type_contracts.rs"
EXPECT = re.compile(r"// expect (E\d{4})$")


def library(package):
    report = subprocess.check_output(
        ["cargo", "check", "--locked", "-p", package, "--lib",
         "--message-format=json-render-diagnostics"], cwd=ROOT, text=True
    )
    for line in report.splitlines():
        record = json.loads(line)
        if (record["reason"] == "compiler-artifact"
                and record["target"]["name"] == package.replace("-", "_")):
            return next(Path(p) for p in record["filenames"] if p.endswith(".rmeta"))
    raise SystemExit("Missing stellar-colibri metadata")


def check():
    expected = collections.Counter()
    for line_no, line in enumerate(FIXTURE.read_text().splitlines(), 1):
        marker = EXPECT.search(line)
        if marker:
            line_no -= int(line.lstrip().startswith("//"))
            expected[(line_no, marker[1])] += 1
    if not expected:
        raise SystemExit("Missing compile-fail cases")
    lib = library("stellar-colibri")
    kit = library("stellar-colibri-testkit")
    verifier = library("stellar-colibri-verify")
    with tempfile.TemporaryDirectory() as output:
        run = subprocess.run([
            os.environ.get("RUSTC", "rustc"), "--crate-type", "lib", "--edition", "2024",
            "--error-format=json", "--emit=metadata", "--out-dir", output,
            "-L", f"dependency={lib.parent}", "--extern", f"stellar_colibri={lib}", "--extern", f"stellar_colibri_testkit={kit}",
            "--extern", f"stellar_colibri_verify={verifier}", str(FIXTURE),
        ], cwd=ROOT, capture_output=True, text=True)
    actual = collections.Counter()
    for message in run.stderr.splitlines():
        diag = json.loads(message)
        if diag["level"] != "error" or diag["message"].startswith("aborting due to"):
            continue
        code = (diag.get("code") or {}).get("code")
        line = next((s["line_start"] for s in diag["spans"] if s["is_primary"]), 0)
        actual[(line, code)] += 1
        if (line, code) not in expected:
            print(diag["rendered"])
    if run.returncode != 1 or actual != expected:
        raise SystemExit(f"Missing {expected-actual}\nUnexpected {actual-expected}")
    print(f"Confirmed {len(expected)} rejected inputs against the public library")


if __name__ == "__main__":
    check()
