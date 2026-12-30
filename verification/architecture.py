#!/usr/bin/env python3
"""Check crate isolation and the runtime's explicit cross-module dependencies.

The Rust syntax visitor and graph policy follow the MIT-licensed Convee
architecture checks. Cargo validates resolution, rustdoc validates public names,
and tests exercise the actual imported types and behavior.
"""
import argparse
from collections import defaultdict
import difflib
import json
from pathlib import Path
import re
import subprocess

from distribution import configuration, metadata, require
from inventory import CRATES, DECLARATIONS, ROOT, sources
from quality import scan

RUNTIME = "stellar-colibri"
TESTKIT = "stellar-colibri-testkit"
ENV_DEPS = {
    "ed25519-dalek", "ethnum", "http-body-util", "hyper", "hyper-util", "postcard", "sha2",
    "soroban-env-host", "soroban-simulation", "soroban-wasmi", "stellar-xdr", "wasm-bindgen",
}
REVIEW = ROOT / "verification/architecture.json"
BANNED = {"stellar-colibri-verify", "stellar-colibri-bindgen", "stellar-colibri-testkit",
          "wasmtime", "soroban-sdk", "soroban-env-host", "resvg", "stats_alloc"}


def owner_map(lib):
    modules = set(re.findall(r"^(?:pub )?mod (\w+);", lib, re.M))
    owners = {m: m for m in modules}
    # The crate root is limited to these external imports and a hash helper.
    owners.update({"async_trait": "async_trait", "convee": "convee", "hash": "hash", "xdr": "xdr"})
    for item in re.findall(r"^pub use ([^;]+);", lib, re.M):
        if item in {"async_trait::async_trait", "convee", "stellar_xdr as xdr"}:
            continue
        if "::" not in item:
            name, alias = item.split(" as ")
            require(name in modules, f"Unknown module alias {item}")
            owners[alias] = name
            continue
        name, imports = item.split("::", 1)
        require(name in owners and "::" not in imports and "*" not in imports,
                f"Use named re-exports in the runtime facade: {item}")
        for leaf in imports.strip("{}").split(","):
            alias = leaf.strip().split(" as ")[-1]
            if not alias:
                continue
            require(re.fullmatch(r"\w+", alias) and owners.setdefault(alias, name) == name,
                    f"Ambiguous facade name {alias}")
    return modules, owners


def layers(lib, paths, imports, root=ROOT):
    modules, owners = owner_map(lib)
    graph = {name: set() for name in modules}
    for path in paths:
        if path.parts[0] != RUNTIME or path.parts[2] == "lib.rs":
            continue
        component = Path(path.parts[2]).stem
        require(component in graph, f"Unknown module in {path}")
        # Relative references within a component are fine. Crossing the root
        # must use crate:: so that the syntax pass can assign the edge.
        prefix = "super::" * (len(path.parts) - 2 - int(path.name == "mod.rs"))
        for line in (root / path).read_text().splitlines():
            line = line.strip()
            if not line.startswith("//"):
                require(not re.search(r"\b" + prefix + r"|\bstellar_colibri::|\buse crate as\b", line),
                        f"Use a crate-qualified import in {path}: {line}")
        for name in imports.get(str(path), set()):
            require(name in owners, f"Unresolved crate import {name} in {path}")
            if owners[name] != component:
                graph[component].add(owners[name])
    return {name: " ".join(sorted(edges)) for name, edges in graph.items()}


def dependencies(packages):
    result = {}
    for package in packages:
        name = package["name"]
        require(package["rust_version"] == "1.93", f"Minimum compiler changed for {name}")
        expected = {"env": sorted("dep:" + dep for dep in ENV_DEPS)} if name == TESTKIT else {}
        require(package["features"] == expected, f"Review consumer-facing Cargo features for {name}")
        require(not any("custom-build" in t["kind"] for t in package["targets"]),
                f"Build scripts require review in {name}")
        direct = {}
        for dependency in package["dependencies"]:
            if dependency["kind"] == "dev":
                continue
            crate = dependency["name"]
            optional = name == TESTKIT and crate in ENV_DEPS
            require(dependency["optional"] == optional and dependency["kind"] is None,
                    f"Unexpected build dependency in {name}: {crate}")
            require(not dependency["rename"] and crate not in direct, f"Review alias for {crate}")
            require(not dependency["source"] or dependency["source"].startswith("registry+"),
                    f"Nonregistry source for {crate}")
            features = set(dependency["features"])
            if optional:
                features.add("optional")
            if dependency["uses_default_features"]:
                features.add("default")
            if dependency["target"]:
                features.add(dependency["target"])
            direct[crate] = " ".join(sorted(features))
        result[name] = direct
    require(result.keys() == set(CRATES), "Unexpected workspace")
    return result


def resolved(direct):
    for name, deps in direct.items():
        cmd = ["cargo", "tree", "--locked", "-p", name, "--prefix", "none", "--format", "{p}"]
        if name == TESTKIT:
            base = subprocess.check_output([*cmd, "--edges", "normal", "--depth", "1", "--target", "all"],
                                           cwd=ROOT, text=True).splitlines()
            require({line.split()[0] for line in base[1:]} == set(deps) - ENV_DEPS,
                    "The testkit environment must remain opt-in")
            default = subprocess.check_output([*cmd, "--edges", "normal,build"], cwd=ROOT, text=True)
            require(not {line.split()[0] for line in default.splitlines()} &
                    {"soroban-env-host", "soroban-simulation", "soroban-wasmi"},
                    "Default Quickstart and recorder builds must not link the simulator")
        rows = subprocess.check_output([*cmd, "--all-features", "--edges", "normal", "--depth", "1", "--target", "all"],
                                       cwd=ROOT, text=True).splitlines()
        require(rows and rows[0].startswith(name + " v"), "Unexpected cargo tree output")
        require({row.split()[0] for row in rows[1:]} == set(deps),
                f"Unexpected resolved dependencies for {name}")
        if name == RUNTIME:
            rows = subprocess.check_output([*cmd, "--edges", "normal,build"], cwd=ROOT, text=True)
            versions = defaultdict(set)
            for row in rows.splitlines():
                crate, version, *_ = row.split()
                versions[crate].add(version)
            require(versions["convee"] == {"v1.0.0"}, "Expected the reviewed Rust Convee release")
            require(versions["stellar-xdr"] == {"v30.0.0"}, "Unexpected Stellar protocol types")
            require(not (versions.keys() & BANNED), "Tool or guest dependency in the runtime graph")


def snapshot():
    paths = sources() | DECLARATIONS
    _, imports = scan(paths)
    for name in CRATES:
        lib = (ROOT / name / "src/lib.rs").read_text()
        require("#![deny(missing_docs)]" in lib, f"Missing rustdoc gate in {name}")
        require("#![doc = include_str!(\"../README.md\")]" in lib, f"Missing crate guide in {name}")
    lib = (ROOT / RUNTIME / "src/lib.rs").read_text()
    graph = layers(lib, paths, imports)
    direct = dependencies(metadata(ROOT))
    resolved(direct)
    return dict(packages=direct, runtime=graph)


def check_file(path, actual, write=False):
    if write:
        path.write_text(actual)
    original = path.read_text()
    if original != actual:
        diff = difflib.unified_diff(original.splitlines(), actual.splitlines(), n=2,
                                    fromfile=str(path), tofile="current")
        raise ValueError(f"Review changes to {path.name}\n" + "\n".join(diff))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="refresh the module inventory for review")
    args = parser.parse_args()
    configuration()
    state = snapshot()
    check_file(REVIEW, json.dumps(state, sort_keys=True, indent=2) + "\n", args.write)
    count = sum(len(row.split()) for row in state["runtime"].values())
    print(f"Checked {len(CRATES)} crate dependency sets, {len(state['runtime'])} runtime modules "
          f"and {count} directed imports.")


if __name__ == "__main__":
    main()
