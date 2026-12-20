#!/usr/bin/env python3
"""Build isolated consumers and measure real final executables. No user configuration changes."""
import argparse
from collections import defaultdict
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
SUITE = ROOT / "verification/consumers"
OUTPUT = ROOT / "target/consumers"
FIXTURES = ROOT / "verification/fixtures/ledgers"
BINS = ("amount", "codec", "signer", "read", "stream")
DEVELOPMENT = {"stellar-colibri-testkit", "stellar-colibri-bindgen", "stellar-colibri-verify",
               "stats_alloc", "soroban-sdk", "soroban-env-host", "wasmtime", "resvg"}
SDK = ROOT / "stellar-colibri"


def digest():
    state = sha256()
    paths = [SDK / "Cargo.toml", ROOT / "Cargo.toml", SUITE / "Cargo.lock", SUITE / "Cargo.toml"]
    paths.extend((SDK / "src").rglob("*.rs"))
    paths.extend(SUITE.glob("*/src/*.rs"))
    paths.extend(SUITE.glob("*/Cargo.toml"))
    for path in sorted(paths):
        state.update(str(path.relative_to(ROOT)).encode() + b"\0")
        state.update(sha256(path.read_bytes()).digest())
    return state.hexdigest()


def get(*args, env=None, cwd=SUITE):
    return subprocess.check_output(args, cwd=cwd, env=env, text=True).strip()


def run(*args, env=None):
    print("+", *map(str, args), flush=True)
    subprocess.run(args, cwd=SUITE, env=env, check=True)


def dependencies(name, env):
    cmd = ("cargo", "tree", "--locked", "-p", f"probe-{name}")
    paths = OUTPUT / name
    paths.mkdir(exist_ok=True, parents=True)
    features = get(*cmd, "-e", "normal,build,features", env=env)
    (paths / "features.txt").write_text(features + "\n")
    (paths / "duplicates.txt").write_text(get(*cmd, "-e", "normal,build", "-d", env=env) + "\n")
    nodes = get(*cmd, "-e", "normal,build", "--prefix", "none", "--format", "{p}", env=env)
    versions = defaultdict(set)
    for line in nodes.splitlines():
        package, version, *_ = line.split()
        versions[package].add(version)
    for package in ("stellar-colibri", "stellar-xdr", "convee"):
        if len(versions[package]) != 1:
            raise ValueError(f"Expected exactly one {package} in {name}")
    unwanted = DEVELOPMENT.intersection(versions)
    if unwanted:
        raise ValueError(f"Unexpected dependencies in {name}: {sorted(unwanted)}")
    if "stellar-colibri feature" in features and re.search(
            r'stellar-colibri feature "(?!default")', features):
        raise ValueError(f"Unexpected SDK feature selection in {name}")
    return {"dependencyVersions": sum(map(len, versions.values())) - 1,
            "duplicateNames": sorted(k for k, v in versions.items() if len(v) > 1)}


def tree_rss(root, processes):
    """Sum resident KiB only for the requested PID and its live descendants."""
    children = defaultdict(list)
    sizes = {}
    for row in processes.splitlines():
        pid, parent, kib = map(int, row.split())
        children[parent].append(pid)
        sizes[pid] = kib
    total = 0
    work = [root]
    while work:
        current = work.pop()
        total += sizes.get(current, 0)
        work.extend(children[current])
    return total * 1024


def timed_build(env, name, *, cold=False):
    args = ["cargo", "build", "--release", "--locked", "-p", f"probe-{name}"]
    if cold:
        args.append("--timings")
    print("+", *args, flush=True)
    started = time.perf_counter()
    peak = 0
    with subprocess.Popen(args, cwd=SUITE, env=env) as cargo:
        if cold:
            while cargo.poll() is None:
                table = get("ps", "-axo", "pid=,ppid=,rss=")
                peak = max(peak, tree_rss(cargo.pid, table))
                time.sleep(0.1)
        if code := cargo.wait():
            raise subprocess.CalledProcessError(code, args)
    return round(time.perf_counter() - started, 3), peak


def args_for(name):
    if name == "stream":
        return [FIXTURES / "xdr_lcm-v2_60044284.json"]
    return []


def symbols(binary):
    sysroot = Path(get("rustc", "--print", "sysroot"))
    host = get("rustc", "--print", "host-tuple")
    tools = sysroot / "lib/rustlib" / host / "bin"
    table = get(tools / "llvm-nm", "--defined-only", "--demangle", binary)
    rows = table.splitlines()
    if not rows:
        raise ValueError("Symbol table unavailable. Remove custom strip settings.")
    sizes = get(tools / "llvm-size", binary).splitlines()[-1].split()
    symbols = {namespace: sum(namespace + "::" in line for line in rows)
               for namespace in ["stellar_colibri", "convee", "stellar_xdr", "png", "reqwest",
                                 "tokio", "wasmparser", "ed25519_dalek", "rustls"]}
    return {"binaryBytes": binary.stat().st_size, "textBytes": int(sizes[0]),
            "visibleNames": symbols}


def measure(name, env):
    info = dependencies(name, env)
    with tempfile.TemporaryDirectory(prefix="build-", dir=OUTPUT) as temp:
        env = dict(env, CARGO_TARGET_DIR=temp)
        cold, peak = timed_build(env, name, cold=True)
        if peak <= 0:
            raise ValueError("Cannot sample Cargo process memory")
        shutil.copyfile(Path(temp, "cargo-timings/cargo-timing.html"), OUTPUT/name/"timing.html")
        warm, _ = timed_build(env, name)
        # Clean this leaf in the disposable target directory. The dependency cache stays warm.
        run("cargo", "clean", "--release", "-p", f"probe-{name}", env=env)
        rebuild, _ = timed_build(env, name)
        binary = Path(temp, "release", f"probe-{name}")
        run(binary, *args_for(name), env=env)
        info.update(symbols(binary))
        info.update(coldSeconds=cold, warmSeconds=warm, leafRebuildSeconds=rebuild,
                    peakSampledTreeRss=peak)
    print(name, json.dumps(info), flush=True)
    return info


def benchmark(env, rounds):
    run("cargo", "build", "--release", "--locked", "-p", "probe-throughput", env=env)
    exe = Path(env["CARGO_TARGET_DIR"], "release", "probe-throughput")
    print("+", exe, FIXTURES, rounds, flush=True)
    data = json.loads(get(exe, FIXTURES, str(rounds), env=env))
    print(json.dumps(data, indent=2), flush=True)
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--measure", action="store_true", help="clean and incremental release builds for every consumer")
    parser.add_argument("--throughput", action="store_true", help="time captured ledger decoding and operation streaming")
    parser.add_argument("--rounds", default=8, type=int, choices=range(1, 129), metavar="1..128")
    args = parser.parse_args()
    OUTPUT.mkdir(exist_ok=True, parents=True)
    env = dict(os.environ, CARGO_TARGET_DIR=str(SUITE / "target"))
    if args.offline:
        env["CARGO_NET_OFFLINE"] = "true"
    state = dict(sources=digest(), compiler=get("rustc", "-Vv"),
                 cargo=get("cargo", "-V"), platform=sys.platform)
    if args.measure:
        print("Using fresh build directories, pinned dependencies and cached downloads", flush=True)
        results = {name: measure(name, env) for name in BINS}
        state["consumers"] = results
    elif not args.throughput:
        for name in BINS:
            dependencies(name, env)
            run("cargo", "run", "--locked", "-p", f"probe-{name}", "--", *args_for(name), env=env)
    if args.throughput:
        state["throughput"] = benchmark(env, args.rounds)
    if state["sources"] != digest():
        raise SystemExit("SDK or probe sources changed. Repeat against a stable snapshot.")
    if args.measure or args.throughput:
        file = "measurements.json" if args.measure else "throughput.json"
        (OUTPUT / file).write_text(json.dumps(state, indent=2) + "\n")
        print("Results in", OUTPUT / file)


if __name__ == "__main__":
    main()
