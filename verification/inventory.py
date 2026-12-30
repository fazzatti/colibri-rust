"""Check that coverage includes the production sources in all Colibri packages."""
import hashlib
import json
from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[1]


CRATES = ("stellar-colibri", "stellar-colibri-bindgen",
          "stellar-colibri-testkit", "stellar-colibri-verify")
DECLARATIONS = set(map(Path, (
    "stellar-colibri/src/asset/mod.rs",
    "stellar-colibri/src/error/codes.rs",
    "stellar-colibri/src/pipelines/mod.rs",
    "stellar-colibri/src/plugins/mod.rs",
    "stellar-colibri/src/processes/mod.rs",
    "stellar-colibri/src/sep1/data.rs",
    "stellar-colibri-verify/src/processes/mod.rs",
    "stellar-colibri-verify/src/providers/mod.rs",
    "stellar-colibri-verify/src/runners/mod.rs",
)))


def rust_digest(extra=()):
    """Identify the exact manifests, production code, Rust tests and profile-specific files."""
    paths = [ROOT / name for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml")]
    for crate in CRATES:
        package = ROOT / crate
        paths.append(package / "Cargo.toml")
        for folder in ("src", "tests"):
            paths.extend((package / folder).rglob("*.rs"))
        for pattern in ("*.json", "*.wasm", "*.wat"):
            paths.extend((package / "tests").rglob(pattern))
        paths.extend((package / "src").rglob("*.xdr"))
        paths.extend((package / "src").rglob("*.wasm"))
    guest = ROOT / "stellar-colibri-testkit/enforcing-host"
    paths.extend(guest / name for name in ("Cargo.toml", "Cargo.lock", "src/lib.rs"))
    paths.extend(extra)
    state = hashlib.sha256()
    for path in sorted(paths):
        state.update(str(path.relative_to(ROOT)).encode() + b"\0")
        state.update(hashlib.sha256(path.read_bytes()).digest())
    return state.hexdigest()


def sources():
    """Enumerate release sources independently of the compiler or Git index."""
    actual = {p.name for p in ROOT.glob("stellar-colibri*") if (p/"Cargo.toml").exists()}
    if actual != set(CRATES):
        raise ValueError(f"review crate list {sorted(actual)}")
    paths = set()
    for crate in CRATES:
        for path in (ROOT / crate / "src").rglob("*.rs"):
            name = path.relative_to(ROOT)
            code = path.read_text()
            if re.search(r"#\s*\[.*\bcoverage\s*\(\s*off\s*\)", code):
                raise ValueError(f"disabled instrumentation in {name}")
            if re.search(r"^\s*#\[(?:tokio::)?test(?:\(|\])", code, re.M):
                raise ValueError(f"move tests from {name} into {crate}/tests/")
            if name in DECLARATIONS and re.search(
                    r"^\s*(?:pub(?:\([^)]+\))?\s+)?(?:async\s+)?(?:const\s+)?"
                    r"(?:impl\b|fn\b[^;]*\{|macro_rules!)", code, re.M):
                raise ValueError(f"new executable declaration in {name}")
            paths.add(name)
    if DECLARATIONS - paths:
        raise ValueError(f"stale declarations inventory {DECLARATIONS - paths}")
    return paths - DECLARATIONS


def gaps(report, missing):
    """Find the least-missed instantiation at each affected source location."""
    groups = {}
    for function in report.get("functions", ()):
        paths = [Path(path).resolve() for path in function["filenames"]]
        regions = [r for r in function["regions"] if r[7] == 0]
        if not regions or paths[0] not in missing:
            continue
        key = (paths[0], *regions[0][:2])
        groups.setdefault(key, []).append([r for r in regions if r[4] == 0])
    for (path, line, column), candidates in groups.items():
        for start, col, end, ec, *_ in min(candidates, key=len):
            content = path.read_text().splitlines()[start - 1]
            print(f"{path.relative_to(ROOT)}:{line}:{column} missed {start}:{col}-{end}:{ec} "
                  f"{content[col - 1:col + 78]}", flush=True)


def verify(report, expected, *, branches=True):
    files = {}
    for item in report["files"]:
        name = Path(item["filename"]).resolve().relative_to(ROOT)
        if name in files:
            raise ValueError(f"duplicate coverage entry for {name}")
        files[name] = item["summary"]
    if not expected or expected != files.keys():
        missing = sorted(map(str, expected - files.keys()))
        extra = sorted(map(str, files.keys() - expected))
        raise ValueError(f"source inventory changed, missing {missing}, extra {extra}")

    metrics = ["regions", "functions", "lines"]
    if branches:
        metrics.append("branches")
    for key in metrics:
        total = report["totals"][key]
        count = sum(row[key]["count"] for row in files.values())
        incomplete = {name: row[key] for name, row in files.items()
                      if row[key]["covered"] != row[key]["count"]}
        if not count or incomplete or count != total["count"] or total["covered"] != count:
            for name, details in incomplete.items():
                print(f"{name} {key}: {details}", flush=True)
            gaps(report, {ROOT / path for path in incomplete})
            raise ValueError(f"coverage mismatch for {key} {total} across {count} locations")
        if key != "branches" and any(row[key]["count"] == 0 for row in files.values()):
            raise ValueError(f"a source has no {key} counters")
    print(f"Coverage inventory matches all {len(files)} instrumented production sources")


if __name__ == "__main__":
    [data] = json.loads(Path(sys.argv[1]).read_text())["data"]
    verify(data, sources())
