#!/usr/bin/env python3
"""Build and verify the four distribution archives without publishing anything.

Use an isolated source directory to make provenance independent of libgit2's
support for the repository's object format. The preview mode never attributes
working-tree changes to a Git commit.
"""
import argparse
from dataclasses import dataclass
import hashlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import tarfile
import tempfile

from inventory import CRATES, ROOT

REPOSITORY = "fazzatti/colibri-rust"
URL = "https://github.com/" + REPOSITORY
PROVENANCE = "COLIBRI_PROVENANCE.json"
WORKSPACE = ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml")
BASICS = ("Cargo.toml", "README.md", "LICENSE")
AUXILIARY = {
    "stellar-colibri-testkit": {
        "src/recorder/report.js", "src/recorder/report.html", "src/env/README.md",
        "src/env/protocol30.xdr", "src/env/profiles/quickstart.xdr", "src/env/profiles/testnet.xdr",
        "src/env/profiles/mainnet.xdr", "src/env/soroban/invoke/protocol30.wasm",
        "src/env/soroban/invoke/THIRD_PARTY.txt",
    },
}
INTERNAL = {
    "stellar-colibri": set(),
    "stellar-colibri-bindgen": {"stellar-colibri"},
    "stellar-colibri-testkit": {"stellar-colibri"},
    "stellar-colibri-verify": {"stellar-colibri", "stellar-colibri-testkit"},
}
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
TARGET = ROOT / "target/distribution"
MAX_SIZE = 12_000_000


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def version_tuple(version):
    require(isinstance(version, str) and re.fullmatch(
        r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)", version
    ), "Expected a stable major.minor.patch version")
    return tuple(map(int, version.split(".")))


def release_record(data):
    require(isinstance(data, dict) and data.keys() == {"version", "ready"} and
            type(data["ready"]) is bool, "Expected a version and an explicit boolean ready flag")
    version_tuple(data["version"])
    return data


def git(*args, root=ROOT):
    return subprocess.check_output(["git", *args], cwd=root, text=True).strip()


def object_id(algorithm, value):
    require(algorithm in {"sha1", "sha256"}, f"Unsupported Git object format {algorithm}")
    size = hashlib.new(algorithm).digest_size * 2
    require(isinstance(value, str) and re.fullmatch("[a-f0-9]{" + str(size) + "}", value)
            and value != "0" * size, f"Expected a full {algorithm} object ID")
    return value


def blob_id(algorithm, data):
    return hashlib.new(algorithm, f"blob {len(data)}\0".encode() + data).hexdigest()


def checked_commit(files, root=ROOT):
    """Compare raw staged input bytes with the exact blobs in the checked-out tree."""
    algorithm = git("rev-parse", "--show-object-format", root=root)
    commit = object_id(algorithm, git("rev-parse", "HEAD", root=root))
    require(not git("status", "--porcelain", "--untracked-files=normal", root=root),
            "A committed distribution requires a clean Git checkout")
    entries = git("ls-tree", "-rz", commit, "--", *WORKSPACE, *CRATES, root=root)
    blobs = {}
    for row in entries.split("\0"):
        if row:
            meta, name = row.split("\t", 1)
            mode, kind, oid = meta.split()
            if kind == "blob" and mode in ("100644", "100755"):
                blobs[name] = oid
    for name, data in files.items():
        require(blobs.get(name) == blob_id(algorithm, data), f"Uncommitted package input {name}")
    return {"algorithm": algorithm, "commit": commit}


def metadata(root, packaged=False):
    args = ["cargo", "metadata", "--offline", "--format-version", "1", "--no-deps"]
    if not packaged:
        args.append("--locked")
    return json.loads(subprocess.check_output(args, cwd=root))["packages"]


def validate_manifests(packages, version):
    require(len(packages) == len(CRATES) and {p["name"] for p in packages} == set(CRATES),
            "Review the workspace distribution package list")
    for p in packages:
        name = p["name"]
        require(p["version"] == version and p["repository"] == URL and p["license"] == "MIT"
                and p["edition"] == "2024" and p["readme"] == "README.md" and p["publish"] is None,
                f"Unexpected release metadata for {name}")
        require("version.workspace = true" in Path(p["manifest_path"]).read_text().splitlines(),
                f"{name} must use the workspace version")
        local = {d["name"]: d["req"] for d in p["dependencies"] if "path" in d and d["kind"] != "dev"}
        require(local == {n: "=" + version for n in INTERNAL[name]}, f"Check the version pins for {name}")
        if name == "stellar-colibri":
            require(not p["features"], "Runtime consumers must not need feature selection")


def configuration(root=ROOT):
    data = release_record(json.loads((root / "verification/release.json").read_bytes()))
    version = data["version"]
    validate_manifests(metadata(root), version)
    sections = re.split(r"^## (.+)$", (root / "CHANGELOG.md").read_text(), flags=re.M)
    require(len(sections) >= 3 and sections[1] == version and
            all(f"**{crate} {version}**" in sections[2] for crate in CRATES),
            "Add release notes for every package under the workspace version")
    return data, sections[2].strip()


def regular(path):
    require(path.is_file() and not path.is_symlink(), f"Expected a regular file at {path}")
    return path.read_bytes()


def source_files(root):
    files = {key: regular(root / key) for key in WORKSPACE}
    for crate in CRATES:
        package = root / crate
        require(not package.is_symlink() and (package / "src").is_dir()
                and not (package / "src").is_symlink(), f"Expected local sources for {crate}")
        for name in BASICS:
            files[f"{crate}/{name}"] = regular(package / name)
        other = set()
        for path in (package / "src").rglob("*"):
            require(not path.is_symlink(), f"Symlink in package inputs at {path}")
            if path.is_dir():
                continue
            if path.suffix != ".rs":
                other.add(path.relative_to(package).as_posix())
            files[path.relative_to(root).as_posix()] = regular(path)
        require(other == AUXILIARY.get(crate, set()), f"Review non-Rust files for {crate}: {other}")
    return files


@dataclass(frozen=True)
class Snapshot:
    version: str
    files: dict
    revision: object

    def package(self, crate):
        prefix = crate + "/"
        contents = {k[len(prefix):]: v for k, v in self.files.items() if k.startswith(prefix)}
        evidence = {
            "schema": 1, "name": crate, "version": self.version, "repository": URL,
            "distribution": "committed" if self.revision else "preview", "git": self.revision,
            "workspaceSha256": {k: sha(self.files[k]) for k in WORKSPACE},
            "sourceSha256": {k: sha(v) for k, v in contents.items()},
        }
        contents[PROVENANCE] = (json.dumps(evidence, indent=2, sort_keys=True) + "\n").encode()
        return contents

    def export(self, root):
        require(not root.is_symlink() and not root.exists(), "Distribution directory must be new")
        require(not any((d / ".git").exists() for d in root.resolve().parents),
                "Use a temporary distribution directory outside Git")
        root.mkdir(parents=True)
        for name in WORKSPACE:
            (root / name).write_bytes(self.files[name])
        for crate in CRATES:
            for name, data in self.package(crate).items():
                path = root / crate / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
        self.check(root)

    def check(self, path):
        require(source_files(path) == self.files, "Workspace inputs changed during packaging")
        for name in CRATES:
            require(regular(path / name / PROVENANCE) == self.package(name)[PROVENANCE],
                    f"Provenance changed during packaging for {name}")

    def filename(self, name):
        return f"{name}-{self.version}.crate"


def snapshot(committed, root=ROOT):
    info, _ = configuration(root)
    files = source_files(root)
    revision = checked_commit(files, root) if committed else None
    return Snapshot(info["version"], files, revision)


def checked_contents(raw, crate, source):
    """Require exactly the allowlisted original files plus Cargo's two generated files."""
    prefix = f"{crate}-{source.version}/"
    expected = source.package(crate)
    expected["Cargo.toml.orig"] = expected.pop("Cargo.toml")
    permitted = set(expected) | {"Cargo.lock", "Cargo.toml"}
    contents = {}
    require(len(raw) <= MAX_SIZE, "Archive too large")
    with tarfile.open(fileobj=io.BytesIO(raw), mode="r|gz") as archive:
        for member in archive:
            key = member.name[len(prefix):]
            require(member.name == prefix + key and member.isfile() and key in permitted
                    and key not in contents, f"Unexpected package member {member.name}")
            require(0 <= member.size <= MAX_SIZE, f"Unexpected size for {member.name}")
            if key in expected:
                require(member.size == len(expected[key]), f"Unexpected length for {member.name}")
            data = archive.extractfile(member).read()
            require(data and (key not in expected or data == expected[key]),
                    f"Unexpected bytes for {member.name}")
            contents[key] = data
    require(contents.keys() == permitted, f"Missing entries for {crate}: {permitted - contents.keys()}")
    return contents

def compare_metadata(original, packaged):
    fields = ("name", "version", "edition", "repository", "license", "metadata",
              "rust_version", "features", "readme", "description", "categories", "keywords")
    require(all(original[k] == packaged[k] for k in fields),
            f"Changed published metadata for {original['name']}")

    def targets(p):
        return {(t["name"], tuple(t["kind"])) for t in p["targets"] if t["kind"] in (["lib"], ["bin"])}

    def dependency(d):
        return (d["name"], d["kind"], d["target"], d["rename"], d["req"], d["optional"],
                d["uses_default_features"], tuple(sorted(d["features"])))

    require(targets(original) == targets(packaged), "Published target list differs")
    require(all(d["source"] == REGISTRY and "path" not in d for d in packaged["dependencies"]),
            "The normalized manifest must use the public registry for all dependencies")
    actual = {dependency(d) for d in packaged["dependencies"]}
    expected = {dependency(d) for d in original["dependencies"]
                if d["kind"] != "dev" or "path" not in d}
    require(expected == actual, f"Changed distribution dependencies: {actual ^ expected}")


def cargo(args, directory, target, offline=False):
    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    if offline:
        env["CARGO_NET_OFFLINE"] = "true"
    print("+ cargo", *args, flush=True)
    subprocess.run(["cargo", *args], env=env, cwd=directory, check=True)


def write_files(root, files):
    for key, data in files.items():
        path = root / key
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)


def build_archives(source, root, *, offline=False, verify=True, target=TARGET):
    """Assemble inside a new non-Git workspace. Verify every archive before using it."""
    source.export(root)
    packages = {p["name"]: p for p in metadata(root)}
    args = ["package", "--locked", "--workspace", "--registry", "crates-io"]
    # Cargo 1.96 cannot always read the hash of an unpublished dependency
    # from its own temporary registry in offline mode. Compile the checked
    # archives individually below when registry access is disabled.
    if not verify or offline:
        args.append("--no-verify")
    # Cargo names the temporary workspace registry after the target directory.
    # Reusing it can compile an older extraction of an unpublished dependency
    # with the same version. Stage beside the unique, non-Git source export.
    stage = root.parent / (root.name + "-artifacts")
    stage.mkdir()
    cargo(args, root, stage, offline)
    source.check(root)
    archives = {}
    for crate in CRATES:
        data = (stage / "package" / source.filename(crate)).read_bytes()
        contents = checked_contents(data, crate, source)
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            write_files(path, contents)
            (path / "rust-toolchain.toml").write_bytes(source.files["rust-toolchain.toml"])
            [info] = metadata(path, packaged=True)
            compare_metadata(packages[crate], info)
        archives[crate] = data
        print(f"Matched {len(contents)} files in {crate}  SHA-256 {sha(data)}", flush=True)
    validate_locks(source, archives)
    if verify and offline:
        verify_offline(source, archives, target)
    write_files(target / "package", {source.filename(k): v for k, v in archives.items()})
    return archives


def validate_locks(source, archives):
    """Ensure every required unpublished dependency resolves to the archive just measured."""
    for crate in CRATES:
        files = checked_contents(archives[crate], crate, source)
        for dep in INTERNAL[crate]:
            [entry] = [s for s in files["Cargo.lock"].decode().split("[[package]]")
                       if f'name = "{dep}"' in s.splitlines()]
            require(f'version = "{source.version}"' in entry and f'source = "{REGISTRY}"' in entry
                    and f'checksum = "{sha(archives[dep])}"' in entry,
                    f"Incorrect lockfile for {crate} dependency {dep}")


def verify_offline(source, archives, target):
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        (root / "rust-toolchain.toml").write_bytes(source.files["rust-toolchain.toml"])
        for crate in CRATES:
            write_files(root / crate, checked_contents(archives[crate], crate, source))
        for crate in CRATES:
            args = ["build", "--offline"]
            for dep in sorted(INTERNAL[crate]):
                args.extend(["--config", f"patch.crates-io.{dep}.path={json.dumps(str(root / dep))}"])
            cargo(args, root / crate, target, offline=True)


def consumer(source, archives, *, public=False, offline=False, target=TARGET):
    """Resolve one standalone application against extracted packages or the public index."""
    with tempfile.TemporaryDirectory() as temp:
        project = Path(temp)
        (project / "rust-toolchain.toml").write_bytes(source.files["rust-toolchain.toml"])
        lines = ['[package]', 'name = "colibri-public-consumer"', 'version = "0.0.0"',
                 'publish = false', 'edition = "2024"', 'rust-version = "1.93"', '[dependencies]']
        for name in CRATES:
            key = "colibri" if name == "stellar-colibri" else name
            features = ', features = ["env"]' if name == "stellar-colibri-testkit" else ""
            lines.append(f'{key} = {{ package = "{name}", version = "={source.version}"{features} }}')
        if not public:
            lines.append("[patch.crates-io]")
            for crate in CRATES:
                files = checked_contents(archives[crate], crate, source)
                write_files(project / "packages" / crate, files)
                lines.append(f'{crate} = {{ path = "packages/{crate}" }}')
        (project / "Cargo.toml").write_text("\n".join(lines) + "\n")
        program = ROOT / "verification/distribution_consumer.rs"
        wasm = ROOT / "examples/contract-bindings/contract/counter.wasm"
        write_files(project / "src", {"main.rs": program.read_bytes(), "counter.wasm": wasm.read_bytes()})
        (project / "Cargo.lock").write_bytes(source.files["Cargo.lock"])
        cargo(["generate-lockfile"], project, target, offline)
        locks = (project / "Cargo.lock").read_text().split("[[package]]")
        for name in CRATES:
            [entry] = [s for s in locks if f'name = "{name}"' in s.splitlines()]
            require(f'version = "{source.version}"' in entry, f"Unexpected package version for {name}")
            if public:
                require(f'source = "{REGISTRY}"' in entry and f'checksum = "{sha(archives[name])}"'
                        in entry, f"Expected the checked crates.io release of {name}")
            else:
                require("source =" not in entry, f"Local consumer must use the extracted {name}")
        cargo(["run", "--locked"], project, target, offline)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--committed", action="store_true", help="verify input Git blobs and include the full commit")
    parser.add_argument("--offline", action="store_true")
    args = parser.parse_args()
    source = snapshot(args.committed)
    print("Committed release candidate" if source.revision else "Local preview without a Git identity", flush=True)
    with tempfile.TemporaryDirectory() as temp:
        archives = build_archives(source, Path(temp) / "workspace", offline=args.offline)
        consumer(source, archives, offline=args.offline)
    print("Checked all four packages and their independent consumer in", TARGET / "package")


if __name__ == "__main__":
    main()
