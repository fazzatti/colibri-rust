"""Audit, build and run the independent Rust lessons. Network writes stay on loopback."""
from collections import Counter
from contextlib import contextmanager
from datetime import datetime, timezone
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = ROOT / "examples"
HERE = ROOT / "verification"
CONSUMER = EXAMPLES / "contract-bindings" / "consumer"
PIN = "d2f0ae7d636f31e5f7431d9427924252e73d37cf"
IMAGE = "v697-b1725.1-testing"
STANDALONE = "Standalone Network ; February 2017"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def catalog():
    data = json.loads((HERE / "examples.json").read_text())
    rows = data["lessons"]
    types = Counter(r["kind"] for r in rows)
    if types != Counter({"binary": 61, "support": 4, "tests": 3, "embedded-spec": 4, "guest-build": 2}):
        raise ValueError(f"Review example coverage by role {types}")
    contracts = json.loads((EXAMPLES / "contracts.json").read_text())
    for row in rows:
        path = EXAMPLES / row["target"]
        if not path.is_file() or not path.resolve().is_relative_to(EXAMPLES):
            raise ValueError(path)
        if row["kind"] == "embedded-spec":
            contract = contracts[row["target"]]
            if row["specSha256"] != contract["specSha256"]:
                raise ValueError(f"Review the XDR interface for {path}")
    fixtures = json.loads((HERE / "fixtures/example-fixtures.json").read_text())
    if fixtures["commit"] != PIN or len(fixtures["files"]) != 33:
        raise ValueError("Review the original lesson fixture set")
    for name, digest in fixtures["files"].items():
        if sha((ROOT / name).read_bytes()) != digest:
            raise ValueError(f"Original fixture changed at {name}")
    return data


def declared_consumer_binaries():
    # Fresh checkouts intentionally contain no generated package. Read only the four
    # explicit bin declarations before generation, then check real Cargo metadata.
    manifest = (CONSUMER / "Cargo.toml").read_text()
    targets = {}
    for section in manifest.split("[[bin]]")[1:]:
        name = re.search(r'^name = "([a-z-]+)"$', section, re.M)[1]
        path = re.search(r'^path = "([^"]+)"$', section, re.M)[1]
        if name in targets:
            raise ValueError(f"Repeated generated-client consumer {name}")
        targets[name] = (CONSUMER / path).resolve().relative_to(EXAMPLES).as_posix()
    return targets


def binaries(generated=False):
    targets = {} if generated else declared_consumer_binaries()
    for folder in ((EXAMPLES, CONSUMER) if generated else (EXAMPLES,)):
        metadata = subprocess.check_output(
            ["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"], cwd=folder
        )
        for pkg in json.loads(metadata)["packages"]:
            for target in pkg["targets"]:
                if "bin" not in target["kind"]:
                    continue
                name = target["name"]
                if name in targets:
                    raise ValueError(f"Ambiguous lesson binary {name}")
                targets[name] = Path(target["src_path"]).resolve().relative_to(EXAMPLES).as_posix()
    return targets


def validate(data, docs):
    expected = {r["name"]: r["target"] for r in data["lessons"] if r["kind"] == "binary"}
    if data["additional"] != ["test-quickstart"]:
        raise ValueError("Unexpected extra binaries")
    expected["test-quickstart"] = "stellar-quickstart/test-quickstart.rs"
    if len(expected) != 62 or expected != binaries():
        raise ValueError("Rust targets must match the lesson manifest one to one")
    if docs:
        index = (EXAMPLES / "README.md").read_text()
        for name, path in expected.items():
            lesson = Path(path).parts
            folder = Path(*lesson[:2]) if lesson[0] == "getting-started" else Path(lesson[0])
            guide = folder / "README.md"
            body = (EXAMPLES / guide).read_text()
            if (f"--bin {name}" not in body or f"]({Path(path).relative_to(folder)})" not in body
                    or f"]({guide})" not in index):
                raise ValueError(f"Missing source link, visible command or index entry for {name}")
            if re.search(r"cargo run[^\n]*\s(?:--quiet|-q)\b", body + index):
                raise ValueError(f"Keep Cargo feedback visible in {guide}")
    print("Checked the Rust lessons, support files, tests, builds and embedded specs.")
    print("The additional test-quickstart executable runs the two disposable-network tests.")


def run(argv, env, cwd=EXAMPLES, capture=False):
    print("+", *argv, flush=True)
    result = subprocess.run(argv, cwd=cwd, env=env, check=True, text=True,
                            stdout=subprocess.PIPE if capture else None)
    if capture:
        print(result.stdout, end="", flush=True)
        return result.stdout


def planned(rows, profile):
    """Require complete execution of each group including repeated lifecycle commands."""
    groups = {"offline": {"offline"}, "public": {"public"},
              "local": {"loopback", "network", "recorder"}, "builds": {"build"}}
    selected = set().union(*groups.values()) if profile == "all" else groups[profile]
    expected = Counter(r["name"] for r in rows if r.get("group") in selected)
    # Always needed to build the generated consumer in the second Cargo workspace.
    expected["generate-package"] = 1
    if profile in {"local", "all"}:
        expected.update({"start-quickstart": 2, "stop-quickstart": 2, "restart-quickstart": 1,
                         "run-transactions": 1, "test-quickstart": 1})
    if profile == "builds":
        expected.update({"start-quickstart": 1, "stop-quickstart": 1})
    if profile == "all" and expected.keys() != {r["name"] for r in rows if r["kind"] == "binary"} | {"test-quickstart"}:
        raise ValueError("Every binary needs an execution group")
    return expected


def source_digest():
    """Ignore Cargo products, temporary private network handles and recorder reports."""
    files = [HERE / "examples.json", HERE / "fixtures/example-fixtures.json", Path(__file__).resolve(),
             ROOT / "Cargo.toml", ROOT / "rust-toolchain.toml"]
    for directory in [EXAMPLES, *ROOT.glob("stellar-colibri*")]:
        if not directory.is_dir():
            continue
        for parent, dirs, names in os.walk(directory):
            dirs[:] = [d for d in dirs if d not in {".local", ".output", "__pycache__"}
                       and Path(parent, d) != CONSUMER.parent / "package"
                       and not (d == "target" and directory == EXAMPLES)]
            for name in names:
                path = Path(parent, name)
                if name not in {".DS_Store", ".env"} and (directory == EXAMPLES or path.parent == directory
                                             or directory / "src" in path.parents):
                    files.append(path)
    contents = {f.relative_to(ROOT).as_posix(): sha(f.read_bytes()) for f in sorted(files)}
    return sha(json.dumps(contents, sort_keys=True).encode())


def save_results(output, profile, passed, rows, before):
    expected = planned(rows, profile)
    if expected != passed:
        raise ValueError(f"Example run mismatch. Missing {expected - passed}. Extra {passed - expected}")
    if source_digest() != before:
        raise ValueError("Example sources changed during verification. Run once more with the final files.")
    result = dict(profile=profile, completed=datetime.now(timezone.utc).isoformat(timespec="seconds"),
                  inputs=before, binaries=len(passed), invocations=sum(passed.values()),
                  passed=dict(sorted(passed.items())))
    output.parent.mkdir(exist_ok=True, parents=True)
    output.write_text(json.dumps(result, indent=2) + "\n")
    print(f"Confirmed {len(passed)} distinct binaries and {sum(passed.values())} successful invocations in {output}")


def check_network(network):
    if network["networkPassphrase"] != STANDALONE:
        raise ValueError("Expected a standalone test network")
    for key in ("rpcUrl", "friendbotUrl"):
        url = urlparse(network[key])
        if url.scheme != "http" or url.hostname != "127.0.0.1" or not url.port:
            raise ValueError("Example writes require loopback Quickstart services")


def check_and_build(env, passed):
    run(["cargo", "fmt", "--all", "--check"], env)
    run(["cargo", "clippy", "--locked", "--workspace", "--all-targets", "--", "-D", "warnings"], env)
    run(["cargo", "build", "--locked", "--workspace", "--bins", "--tests"], env)
    run(["cargo", "run", "--locked", "--bin", "generate-package"], env)
    passed["generate-package"] += 1
    if binaries(generated=True) != binaries():
        raise ValueError("Rust targets differ after generating the counter bindings")
    # The standalone consumer imports prettyplease output as a dependency.
    # The SDK regeneration gate checks those generated bytes separately.
    run(["cargo", "fmt", "--package", "counter-lessons", "--check"], env, CONSUMER)
    run(["cargo", "clippy", "--locked", "--all-targets", "--", "-D", "warnings"], env, CONSUMER)
    run(["cargo", "build", "--locked", "--bins"], env, CONSUMER)


def binary(passed, env, name, *args, capture=False):
    output = run([Path(env["CARGO_TARGET_DIR"]) / "debug" / name, *args], env, capture=capture)
    passed[name] += 1
    return output


@contextmanager
def local_network(env, cached, exercise, passed):
    # A separate owner record prevents any interaction with the developer's reusable ledger.
    with tempfile.TemporaryDirectory(prefix="colibri-example-owner-") as directory:
        child = dict(env, COLIBRI_QUICKSTART_STATE=directory)
        args = ["--cached"] if cached else []
        try:
            output = binary(passed, child, "start-quickstart", *args, capture=True)
            match = re.search(r"^export COLIBRI_QUICKSTART_NETWORK='([^']+)'$", output, re.M)
            network = json.loads(match.group(1))
            check_network(network)
            if exercise:
                binary(passed, child, "run-transactions")
            yield dict(child, COLIBRI_QUICKSTART_NETWORK=json.dumps(network))
            if exercise:
                binary(passed, child, "restart-quickstart")
                binary(passed, child, "stop-quickstart")
                binary(passed, child, "start-quickstart", *args)
        finally:
            if Path(directory, "owner.json").exists():
                binary(passed, child, "stop-quickstart", "--destroy")
        if exercise:
            binary(passed, child, "test-quickstart", *args)


def scenario(passed, rows, env, group, flags=()):
    selected = [r for r in rows if r.get("group") == group and r["name"] != "generate-package"]
    for number, row in enumerate(selected, 1):
        name = row["name"]
        print(f"\n[{group} {number}/{len(selected)}] {row['target']}", flush=True)
        output = binary(passed, env, name, *row.get("args", []), *flags, capture=name in ("record-json", "record-html"))
        if output:
            path = re.search(r"^(?:Inspect|Open) (.+)/report\.(?:html|json)$", output, re.M)
            report = Path(path.group(1))
            body = json.loads((report / "report.json").read_text())
            verdicts = [r.get("runnerStatus") for r in body["records"] if r["kind"] == "test"]
            executions = [r for r in body["records"] if r["kind"] == "execution"]
            if not body["complete"] or verdicts != ["passed"] * 4 or len(executions) != 8:
                raise ValueError(f"Unexpected runner evidence in {report}")
            if name == "record-html" and not (report / "report.html").is_file():
                raise ValueError("Missing standalone HTML evidence")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--docs", action="store_true", help="check source links and visible commands")
    parser.add_argument("--build", action="store_true", help="format check, lint and build both workspaces")
    parser.add_argument("--run", choices=["offline", "local", "public", "builds", "all"])
    parser.add_argument("--cached", action="store_true", help="require locally cached Docker images")
    parser.add_argument("--prepared", action="store_true", help="use the separately prepared SEP-58 archive")
    args = parser.parse_args()
    env = dict(os.environ, CARGO_TARGET_DIR=str(EXAMPLES / "target"))
    env.setdefault("COLIBRI_QUICKSTART_IMAGE", IMAGE)
    env.pop("COLIBRI_QUICKSTART_NETWORK", None)
    passed = Counter()
    if args.run:
        record = ROOT / "target/example-results" / (args.run + ".json")
        record.unlink(missing_ok=True)
        before = source_digest()
    data = catalog()
    validate(data, args.docs)
    planned(data["lessons"], "all")
    run([sys.executable, "-B", "contracts.py"], env)
    if args.build or args.run:
        check_and_build(env, passed)
    rows = data["lessons"]
    if args.run in ("offline", "all"):
        scenario(passed, rows, env, "offline")
    if args.run in ("public", "all"):
        scenario(passed, rows, env, "public")
    if args.run in ("local", "builds", "all"):
        local = args.run != "builds"
        with local_network(env, args.cached, local, passed) as network:
            if local:
                scenario(passed, rows, network, "loopback")
                scenario(passed, rows, network, "network")
                scenario(passed, rows, network, "recorder")
            if args.run in ("builds", "all"):
                flags = ["--cached"] if args.cached else []
                if args.prepared:
                    flags.append("--prepared")
                scenario(passed, rows, network, "build", flags)
    if args.run:
        save_results(record, args.run, passed, rows, before)
    print("Example checks passed.")


if __name__ == "__main__":
    main()
