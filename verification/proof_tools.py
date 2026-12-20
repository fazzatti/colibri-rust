"""Set up the pinned model checker and verifier under the checkout."""
from contextlib import contextmanager
from hashlib import sha256
import os
from pathlib import Path
import platform
import shutil
import subprocess
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
LOCAL = ROOT / ".local" / "formal"
KANI = "0.68.0"
DAFNY = "4.11.0"
Z3 = "4.14.1"

# Native releases. The desktop and CI jobs use the same verifier versions.
KANI_FILES = {
    "aarch64-apple-darwin": "a5d39a5d5e748253a553aa62f295c6c397287927a28e5e32691d7ff2eda0c398",
    "x86_64-apple-darwin": "b1367f694c1350abcae133701f78b3be3fd6e9beb66681a22ea0bcac0cc34808",
    "x86_64-unknown-linux-gnu": "32e2b484d73ede0bbf64a2cf0879c4259422497d8aec4ee67d448de9ae7843d3",
    "aarch64-unknown-linux-gnu": "0042d2688bf1550270def4a79c96aaeea138631818cb4ab5480120f2d51a942c",
}
DAFNY_FILES = {
    ("Darwin", "arm64"): ("arm64-macos-13", "c90c75e7d5db9c6ccbb7127840dfe43f0ac938b039a7ebed146d8ead383a572f"),
    ("Darwin", "x86_64"): ("x64-macos-13", "5fc0de946c5b2fad33f16bd22a5b06f4fd0dfa7f6d770284237e3f1f3ca9f73d"),
    ("Linux", "x86_64"): ("x64-ubuntu-22.04", "a46a9ff7cdd720f7955854c78e95df13f4cfe6b80691b05f8654fe19e8267179"),
}


def run(*args, cwd=ROOT, env=None):
    print("+", *map(str, args), flush=True)
    subprocess.run(args, cwd=cwd, check=True, env=env)


def download(repo, tag, asset, digest):
    target = LOCAL / asset
    LOCAL.mkdir(parents=True, exist_ok=True)
    if target.is_file() and sha256(target.read_bytes()).hexdigest() == digest:
        return target
    url = f"https://github.com/{repo}/releases/download/{tag}/{asset}"
    with TemporaryDirectory(dir=LOCAL) as scratch:
        path = Path(scratch) / asset
        run("curl", "--fail", "--location", "--proto", "=https", "--proto-redir", "=https",
            "--retry", "3", "--retry-all-errors", "--max-time", "240", "--connect-timeout", "15",
            "--output", path, url)
        if sha256(path.read_bytes()).hexdigest() != digest:
            raise SystemExit(f"Unexpected digest for {asset}")
        path.replace(target)
    return target


def host():
    result = subprocess.check_output(["rustc", "-vV"], cwd=ROOT, text=True)
    return next(line.split()[1] for line in result.splitlines() if line.startswith("host:"))


def kani_bundle():
    triple = host()
    if triple not in KANI_FILES:
        raise SystemExit(f"No pinned Kani distribution for {triple}")
    return download("model-checking/kani", f"kani-{KANI}", f"kani-{KANI}-{triple}.tar.gz", KANI_FILES[triple])


def dafny_path():
    return LOCAL / f"dafny-{DAFNY}" / "dafny"


def setup_dafny():
    key = (platform.system(), platform.machine())
    if key not in DAFNY_FILES:
        raise SystemExit(f"Provision Dafny {DAFNY} on PATH for {key}")
    distribution, digest = DAFNY_FILES[key]
    bundle = download("dafny-lang/dafny", f"v{DAFNY}", f"dafny-{DAFNY}-{distribution}.zip", digest)
    if not dafny_path().exists():
        with TemporaryDirectory(dir=LOCAL) as scratch:
            run("unzip", "-q", bundle, "-d", scratch)
            (Path(scratch) / "dafny").rename(dafny_path().parent)
    run(dafny_path(), "--version")


def require_z3():
    tool = dafny_path().parent / "z3" / "bin" / f"z3-{Z3}"
    if not tool.is_file():
        if not (exe := shutil.which("z3")):
            raise SystemExit(f"Run verification/formal.py --setup or provide Z3 {Z3} on PATH.")
        tool = Path(exe).resolve()
    version = subprocess.check_output([tool, "--version"], text=True, cwd=ROOT).strip()
    if version.split()[:3] != ["Z3", "version", Z3]:
        raise SystemExit(f"Expected Z3 {Z3}, received {version}")
    print(version, flush=True)
    return tool


@contextmanager
def with_z3(env):
    # CBMC invokes `z3` by name. Expose only the verified binary to the child
    # processes without changing the user's PATH or the Dafny installation.
    tool = require_z3()
    with TemporaryDirectory() as directory:
        Path(directory, "z3").symlink_to(tool)
        yield dict(env, PATH=os.pathsep.join((directory, env["PATH"])))


def kani_environment():
    return dict(os.environ,
                RUSTUP_HOME=str(LOCAL / "rustup"),
                KANI_HOME=str(LOCAL / "kani"),
                PATH=os.pathsep.join((str(LOCAL / "bin"), os.environ["PATH"])),
                CARGO_NET_OFFLINE="true")


def setup_kani():
    import re
    import tarfile
    launcher = LOCAL / "bin" / "cargo-kani"
    if not launcher.exists() or not (LOCAL / "kani" / f"kani-{KANI}" / "bin" / "kani-driver").exists():
        run("cargo", "install", "kani-verifier", "--locked", "--version", f"={KANI}", "--root", LOCAL)
    if (LOCAL / "kani" / f"kani-{KANI}" / "toolchain" / "bin" / "rustc").is_file():
        return
    bundle = kani_bundle()
    with tarfile.open(bundle, "r:gz") as pack:
        items = [entry for entry in pack if Path(entry.name).name == "rust-toolchain-version"]
        if len(items) != 1:
            raise SystemExit("Cannot identify the build toolchain in the Kani archive")
        toolchain = pack.extractfile(items[0]).read().decode().strip()
    if not re.fullmatch(r"nightly-\d{4}-\d\d-\d\d-" + host(), toolchain):
        raise SystemExit(f"Unexpected toolchain identifier {toolchain}")
    env = kani_environment()
    compiler = LOCAL / "rustup" / "toolchains" / toolchain
    if not (compiler / "bin" / "rustc").is_file():
        run("rustup", "toolchain", "install", toolchain, "--profile", "minimal", "--no-self-update", env=env)
    run(launcher, "setup", "--use-local-bundle", bundle, "--use-local-toolchain", compiler, env=env)


def require_kani():
    launcher = LOCAL / "bin" / "cargo-kani"
    env = kani_environment()
    if not (LOCAL / "kani" / f"kani-{KANI}" / "toolchain" / "bin" / "rustc").is_file():
        raise SystemExit("Run python3 -B verification/formal.py --setup for the pinned Kani installation.")
    version = subprocess.check_output([launcher, "kani", "--version"], text=True, cwd=ROOT, env=env)
    if KANI not in version.split():
        raise SystemExit(f"Expected Kani {KANI}, received {version}")
    print(version.strip(), flush=True)
    return launcher, env


def require_dafny():
    tool = dafny_path() if dafny_path().is_file() else shutil.which("dafny")
    if tool is None:
        raise SystemExit("Run python3 -B verification/formal.py --setup for the pinned Dafny installation.")
    version = subprocess.check_output([tool, "--version"], text=True, cwd=ROOT).strip()
    if version.split("+")[0] != DAFNY:
        raise SystemExit(f"Expected Dafny {DAFNY}, received {version}")
    print("Dafny", version, flush=True)
    return tool
