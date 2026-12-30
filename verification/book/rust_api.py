"""Walk rustdoc's public module graph, including renamed and wildcard reexports."""
import argparse
from collections import defaultdict
import difflib
from pathlib import Path
import json
import os
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DOCS = ROOT / "target/api"
NIGHTLY = "nightly-2026-08-21"
LIBRARIES = ("stellar_colibri", "stellar_colibri_testkit", "stellar_colibri_bindgen",
             "stellar_colibri_verify")


def document():
    env = dict(os.environ, RUSTUP_TOOLCHAIN=NIGHTLY, CARGO_TARGET_DIR=str(DOCS))
    local = ROOT / ".local/quality/rustup"
    if (local / "toolchains").is_dir() and list((local / "toolchains").glob(NIGHTLY + "-*")):
        env["RUSTUP_HOME"] = str(local)
    for lib in LIBRARIES:
        subprocess.run(["cargo", "rustdoc", "--locked", "-p", lib.replace("_", "-"), "--lib", "--all-features",
                        "--", "-Zunstable-options", "--output-format", "json"],
                       cwd=ROOT, env=env, check=True)


def walk(doc, *, on_item=None):
    if doc["includes_private"] or doc["format_version"] != 61:
        raise ValueError(f"Use {NIGHTLY} with default visibility for rustdoc JSON")
    index = doc["index"]
    exports = {}

    def record(name, item, kind=None):
        if on_item is not None:
            on_item(name, item)
        span = item.get("span")
        exports[name] = {
            "kind": kind or next(iter(item["inner"])),
            "location": f'{span["filename"]}:{span["begin"][0]}' if span else None,
            "documented": bool(item["docs"]),
        }

    def leaf(parent, child, *, implied=False):
        item = index.get(str(child))
        if not item or not item["name"] or (not implied and item["visibility"] != "public"):
            return
        record(f'{parent}::{item["name"]}', item)

    def members(parent, item):
        inner = item["inner"]
        if "trait" in inner:
            for child in inner["trait"]["items"]:
                leaf(parent, child, implied=True)
        elif "enum" in inner:
            for variant in inner["enum"]["variants"]:
                leaf(parent, variant, implied=True)
        elif "struct" in inner:
            kind = inner["struct"]["kind"]
            if isinstance(kind, dict) and "plain" in kind:
                for field in kind["plain"]["fields"]:
                    leaf(parent, field)
        for impl_id in next(iter(inner.values())).get("impls", ()):
            impl = index[str(impl_id)]["inner"]["impl"]
            if not impl["trait"]:
                for child in impl["items"]:
                    leaf(parent, child)
            elif not impl["blanket_impl"] and impl["trait"]["path"] in {
                "Display", "Ord", "Serialize", "FromStr",
            }:
                for child in impl["items"]:
                    entry = index.get(str(child))
                    if entry and "function" in entry["inner"]:
                        name = parent + "::" + entry["name"]
                        record(name, entry, "trait_method")
                        exports[name]["trait"] = impl["trait"]["path"]

    def module(prefix, item, ancestors):
        if item["id"] in ancestors:
            return
        ancestors = ancestors | {item["id"]}
        for child_id in item["inner"]["module"]["items"]:
            child = index[str(child_id)]
            if child["visibility"] != "public":
                continue
            use = child["inner"].get("use")
            if use:
                target = index.get(str(use["id"]))
                if use["is_glob"]:
                    if target:
                        module(prefix, target, ancestors)
                    continue
                name = prefix + "::" + use["name"]
                if not target:
                    record(name, child, "external")
                    continue
                child = target
            else:
                name = prefix + "::" + child["name"]
            if name in exports:
                continue
            record(name, child)
            if "module" in child["inner"]:
                module(name, child, ancestors)
            else:
                members(name, child)

    root = index[str(doc["root"])]
    module(root["name"], root, set())
    return exports


def collect():
    items = {}
    for library in LIBRARIES:
        items.update(walk(json.loads((DOCS / "doc" / f"{library}.json").read_text())))
    (DOCS / "public.json").write_text(json.dumps(items, indent=2, sort_keys=True) + "\n")
    return items


def public_paths(exports):
    """Group all reachable names by parent and kind, independent of source lines and IDs."""
    parents = defaultdict(list)
    for path, entry in exports.items():
        parent, name = path.rsplit("::", 1)
        kind = entry["kind"]
        if kind not in {"external", "trait_method"} and not entry["documented"]:
            raise ValueError(f"Missing public documentation for {path}")
        parents[(parent, kind)].append(name)
    return "".join(f"{parent} [{kind}] {' '.join(sorted(names))}\n"
                   for (parent, kind), names in sorted(parents.items()))


def check_surface(exports, write=False):
    fixture = HERE / "public-paths.txt"
    paths = public_paths(exports)
    if write:
        fixture.write_text(paths)
    original = fixture.read_text()
    if original != paths:
        diff = difflib.unified_diff(original.splitlines(), paths.splitlines(), n=1,
                                    fromfile="reviewed names", tofile="current names")
        raise ValueError("Review Rust API path changes\n" + "\n".join(diff))
    print(f"Reviewed {len(exports):,} public paths including members and re-exports.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="refresh public paths for review")
    args = parser.parse_args()
    document()
    check_surface(collect(), args.write)
