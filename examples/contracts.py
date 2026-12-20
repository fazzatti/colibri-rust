"""Inspect or rebuild the Wasm fixtures independently of the Rust host examples."""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tarfile
import tempfile
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parent
LOCAL = ROOT / ".local" / "contracts"
INDEX = ROOT / "contracts.json"
RUST = "1.96.0"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def uint(data, pos):
    n = 0
    for shift in range(0, 35, 7):
        byte = data[pos]
        pos += 1
        n |= (byte & 127) << shift
        if not byte & 128:
            return n, pos
    raise ValueError("Invalid Wasm section length")


def spec(data):
    """Read the concatenated XDR interface from the contract sections."""
    if data[:8] != b"\0asm\1\0\0\0":
        raise ValueError("Expected a Wasm module")
    position, stream = 8, bytearray()
    while position < len(data):
        kind = data[position]
        size, start = uint(data, position + 1)
        position = start + size
        if position > len(data):
            raise ValueError("Truncated Wasm section")
        if kind == 0:
            length, start = uint(data, start)
            if data[start:start + length] == b"contractspecv0":
                stream.extend(data[start + length:position])
    if not stream:
        raise ValueError("No contract interface in this Wasm")
    return bytes(stream)


def ensure_cli(version, setup):
    """Check the selected executable or provision a verified upstream release locally."""
    local = LOCAL / "tools" / version / "stellar"
    program = shutil.which("stellar")
    for candidate in (str(local) if local.is_file() else None, program):
        if candidate:
            line = subprocess.check_output([candidate, "--version"], text=True).splitlines()[0]
            if line.startswith(f"stellar {version} "):
                print(line, flush=True)
                return candidate
    if not setup:
        raise SystemExit(f"Stellar CLI {version} is required. Pass --setup to download it locally.")
    cpu = {"arm64": "aarch64", "aarch64": "aarch64", "x86_64": "x86_64"}[platform.machine()]
    host = {"Darwin": "apple-darwin", "Linux": "unknown-linux-gnu"}[platform.system()]
    expected = json.loads((ROOT / "stellar-cli.json").read_text())[version][f"{cpu}-{host}"]
    filename = f"stellar-cli-{version}-{cpu}-{host}.tar.gz"
    url = f"https://github.com/stellar/stellar-cli/releases/download/v{version}/{filename}"
    print("Downloading", url, flush=True)
    with urlopen(url, timeout=120) as response:
        data = response.read(40 * 1024 * 1024)
    if sha(data) != expected:
        raise ValueError(f"Unexpected SHA-256 for {filename}")
    local.parent.mkdir(parents=True, exist_ok=True)
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as bundle:
        binary, = [e for e in bundle if e.isfile() and Path(e.name).name == "stellar"]
        with tempfile.NamedTemporaryFile(dir=local.parent, delete=False) as tmp:
            shutil.copyfileobj(bundle.extractfile(binary), tmp)
    os.chmod(tmp.name, 0o755)
    os.replace(tmp.name, local)
    return ensure_cli(version, False)


def rebuild(cli, source, package):
    """Use a separate guest workspace with the original Cargo.lock, outside host workspaces."""
    with tempfile.TemporaryDirectory(prefix="colibri-guest-") as directory:
        temp = Path(directory)
        project = temp / "contract"
        shutil.copytree(source, project, ignore=shutil.ignore_patterns(
            ".local", "target", "artifacts", "*.wasm", "__pycache__"
        ))
        output = temp / "built"
        command = [cli, "contract", "build", "--locked", "--manifest-path", str(project / "Cargo.toml"),
                   "--package", package, "--out-dir", str(output)]
        print("+", *command, flush=True)
        env = dict(os.environ, RUSTUP_TOOLCHAIN=RUST, CARGO_TARGET_DIR=str(LOCAL / "target"))
        subprocess.run(command, cwd=project, check=True, env=env)
        return (output / (package.replace("-", "_") + ".wasm")).read_bytes()


def inspect(name, entry, data):
    if sha(data) != entry["wasmSha256"]:
        raise ValueError(f"Unexpected Wasm digest for {name}. Obtained {sha(data)}")
    if sha(spec(data)) != entry["specSha256"]:
        raise ValueError(f"Unexpected interface digest for {name}")
    if "artifactManifest" in entry:
        path = ROOT / name
        manifest = json.loads((path.parent / "artifacts.sha256.json").read_text())
        if manifest["artifacts"][path.name] != sha(data):
            raise ValueError(f"Artifact manifest mismatch for {name}")
    print(f"Matched {name} and its embedded interface", flush=True)


def main():
    entries = json.loads(INDEX.read_text())
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="rebuild and compare, preserving tracked files")
    mode.add_argument("--write", action="store_true", help="replace lesson builds and interface digests")
    parser.add_argument("--setup", action="store_true", help="download missing CLI versions into examples/.local")
    parser.add_argument("--lesson", choices=sorted({n.split("/")[0] for n, e in entries.items() if e["package"]}))
    args = parser.parse_args()
    tools, changed, manifests = {}, {}, {}
    for name, entry in entries.items():
        lesson = name.split("/")[0]
        if args.lesson and args.lesson != lesson:
            continue
        path = ROOT / name
        if not args.write:
            inspect(name, entry, path.read_bytes())
        if not entry["package"] or not (args.check or args.write):
            continue
        version = entry["cli"]
        if version not in tools:
            tools[version] = ensure_cli(version, args.setup)
        source = path.parent.parent if "artifactManifest" in entry else path.parent
        data = rebuild(tools[version], source, entry["package"])
        if args.check:
            inspect(name, entry, data)
            if data != path.read_bytes():
                raise ValueError(f"Rebuild differs from {path}")
        else:
            changed[path] = data
            entry.update(wasmSha256=sha(data), specSha256=sha(spec(data)))
            if "artifactManifest" in entry:
                file = path.parent / "artifacts.sha256.json"
                manifest = manifests.setdefault(file, json.loads(file.read_text()))
                manifest["artifacts"][path.name] = sha(data)
    if changed:
        for path, data in changed.items():
            path.write_bytes(data)
        for path, metadata in {**manifests, INDEX: entries}.items():
            path.write_text(json.dumps(metadata, indent=2) + "\n")
        print("Review the updated bytes and provenance before adopting the new fixtures.")


if __name__ == "__main__":
    main()
