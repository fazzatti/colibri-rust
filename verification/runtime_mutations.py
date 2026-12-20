"""Execute one reviewed Rust behavior change at a time against an explicit named test.

The temporary-build approach follows the MIT-licensed Convee runtime
mutation checks. The published sources have no switch or test side door.
"""
from collections import defaultdict
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from inventory import CRATES, ROOT, rust_digest, sources

SWITCH = "COLIBRI_TEST_MUTATION"
CATALOG = ROOT / "verification" / "runtime-mutants.jsonl"
REPORT = ROOT / "target" / "mutation"
SWITCH_SOURCE = """
pub(crate) fn colibri_mutation(id: &str) -> bool {
    std::env::var_os("COLIBRI_TEST_MUTATION").is_some_and(|value| value == id)
}
"""


def inputs():
    extra = [Path(__file__).resolve(), CATALOG]
    for folder in ("fixtures", "generated"):
        extra.extend(p for p in (ROOT / "verification" / folder).rglob("*") if p.is_file()
                     and "__pycache__" not in p.parts and p.name != ".DS_Store")
    return rust_digest(extra)


def classify(case, code, output, timed_out=False):
    if timed_out:
        return "timeout"
    if code == 0:
        return "survived"
    failed = re.findall(r"^test (\S+) \.\.\. FAILED$", output, re.M)
    summaries = re.findall(
        r"^test result: FAILED\. 0 passed; 1 failed; 0 ignored; 0 measured; \d+ filtered out; finished in [0-9.]+s$",
        output, re.M,
    )
    if code == 101 and failed == [case] and len(summaries) == 1:
        return "killed"
    return "invalid"


def catalog():
    cases = [json.loads(line) for line in CATALOG.read_text().splitlines()]
    ids = {row["id"] for row in cases}
    if len(ids) != len(cases) or len(ids) < 352 or any(not re.fullmatch("[a-z0-9-]+", v) for v in ids):
        raise ValueError("Review the mutation inventory")
    if {Path(row["file"]).parts[0] for row in cases} != set(CRATES):
        raise ValueError("Each release crate needs mutation controls")
    return cases


def insert(code, edits):
    changes = []
    for edit in edits:
        before, after = edit["before"], edit["after"]
        if before == after or not before or code.count(before) != 1:
            raise ValueError(f"Review mutation {edit}")
        offset = code.index(before)
        end = offset + len(before)
        key = json.dumps(edit["id"])
        changes.append((offset, end,
                        f"(if crate::colibri_mutation({key}) {{ {after} }} else {{ {before} }})"))
    previous = len(code)
    for start, end, change in sorted(changes, reverse=True):
        if end > previous:
            raise ValueError(f"Overlapping mutations near {start}")
        code = code[:start] + change + code[end:]
        previous = start
    return code


def prepare(temp, cases):
    expected = sources()
    for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
        shutil.copy2(ROOT / name, temp / name)
    for crate in CRATES:
        shutil.copytree(ROOT / crate, temp / crate)
    for part in ("fixtures", "generated"):
        folder = Path("verification", part)
        shutil.copytree(ROOT / folder, temp / folder, ignore=shutil.ignore_patterns("__pycache__"))
    edits = defaultdict(list)
    for row in cases:
        filename = Path(row["file"])
        if filename not in expected:
            raise ValueError(f"Mutation outside production code {filename}")
        edits[filename].append(row)
    for path, rows in edits.items():
        (temp / path).write_text(insert((temp / path).read_text(), rows))
    for crate in CRATES:
        with (temp / crate / "src/lib.rs").open("a") as out:
            out.write(SWITCH_SOURCE)


def environment():
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target" / "runtime-mutants"),
               CARGO_TERM_COLOR="never", RUST_BACKTRACE="0", CARGO_PROFILE_TEST_DEBUG="0",
               CARGO_INCREMENTAL="0")
    env.pop(SWITCH, None)
    return env


def compile_tests(temp, env):
    print("Compiling the isolated Rust test workspace", flush=True)
    result = subprocess.run(["cargo", "test", "--locked", "--workspace", "--lib", "--tests",
                             "--no-run", "--message-format=json"], cwd=temp, env=env,
                            stdout=subprocess.PIPE, text=True, timeout=1400)
    programs = {}
    for line in result.stdout.splitlines():
        record = json.loads(line)
        if record["reason"] == "compiler-message" and record["message"]["level"] == "error":
            print(record["message"]["rendered"], flush=True)
        if record["reason"] != "compiler-artifact" or not record["profile"]["test"] or not record["executable"]:
            continue
        source = Path(record["target"]["src_path"]).resolve().relative_to(temp.resolve())
        if source.parts[0] not in CRATES:
            raise ValueError(source)
        key = (source.parts[0], record["target"]["name"])
        if key in programs:
            raise ValueError(f"Ambiguous target {key}")
        programs[key] = record["executable"]
    result.check_returncode()
    return programs


def execute(temp, programs, test, env):
    crate, target, case = test.split("::", 2)
    binary = programs[crate, target]
    output = subprocess.run([binary, "--exact", case, "--color", "never", "--test-threads=1"],
                            cwd=temp / crate, env=env, text=True, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, timeout=30)
    return case, output.returncode, output.stdout


def check_baseline(temp, programs, tests, env):
    for test in sorted(tests):
        case, code, output = execute(temp, programs, test, env)
        if code or f"test {case} ... ok\n" not in output:
            raise RuntimeError(f"Invalid baseline for {test}\n{output}")
    print(f"All {len(tests)} separate baselines passed", flush=True)


def main():
    (REPORT / "report.json").unlink(missing_ok=True)
    before = inputs()
    cases = catalog()
    env = environment()
    REPORT.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory() as tmp:
        temp = Path(tmp)
        prepare(temp, cases)
        programs = compile_tests(temp, env)
        check_baseline(temp, programs, {row["test"] for row in cases}, env)
        records = []
        for row in cases:
            try:
                name, code, output = execute(temp, programs, row["test"], {**env, SWITCH: row["id"]})
                status = classify(name, code, output)
            except subprocess.TimeoutExpired:
                status, output = "timeout", ""
            print(status, row["id"], "by", row["test"], flush=True)
            records.append(dict(row, status=status))
            (REPORT / (row["id"] + ".log")).write_text(output or status)
        failures = [r["id"] for r in records if r["status"] != "killed"]
        n = len(records)
        killed = n - len(failures)
        if inputs() != before:
            raise ValueError("Inputs changed during mutation checks. Run again against the final sources.")
        report = dict(inputs=before, killed=killed, total=n, score=100 * killed / n, results=records,
                      method="One type-correct change per fresh process. Detection requires the named test to pass on the baseline and fail under mutation.")
        (REPORT / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        if failures:
            raise RuntimeError(f"Surviving or invalid faults {failures}")
        print(f"Detected all {n} mutations across {len({r['file'] for r in records})} files")


if __name__ == "__main__":
    main()
