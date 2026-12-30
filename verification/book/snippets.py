"""Run the guide's self-contained snippets and type-check all service examples."""
import json
from pathlib import Path
import re
import subprocess
import tempfile

from extract import BOOK, CRATES, ROOT


def externs():
    packages = {*CRATES, "tokio", "serde_json"}
    artifacts = {}
    cargo = subprocess.run(["cargo", "build", "--workspace", "--locked", "--lib", "--all-features",
                            "--message-format=json-render-diagnostics"], cwd=ROOT, check=True,
                           stdout=subprocess.PIPE, text=True)
    for line in cargo.stdout.splitlines():
        msg = json.loads(line)
        if msg["reason"] != "compiler-artifact":
            continue
        name = msg["target"]["name"]
        if name in packages:
            for output in msg["filenames"]:
                if output.endswith(".rlib"):
                    artifacts[name] = output
    if artifacts.keys() != packages:
        raise ValueError(f"Missing snippet dependencies {packages - artifacts.keys()}")
    args = ["-L", "dependency=" + str(Path(artifacts["tokio"]).parent)]
    for name, path in sorted(artifacts.items()):
        args += ["--extern", name + "=" + path]
    return args


def counter(tmp, args):
    """Build the documented client in isolation, independent of the examples checkout."""
    package = Path(tmp) / "counter"
    subprocess.run(["cargo", "run", "--locked", "-p", "stellar-colibri-bindgen",
                    "--bin", "colibri-bindgen", "--", "--non-interactive", "--wasm",
                    "examples/contract-bindings/contract/counter.wasm", "--client-name", "Counter",
                    "--output", "package", "--package-name", "example-counter",
                    "--out", str(package)], cwd=ROOT, check=True)
    client = Path(tmp) / "libexample_counter.rlib"
    subprocess.run(["rustc", "--edition=2024", "--crate-type=rlib", "--crate-name",
                    "example_counter", *args, str(package / "src/lib.rs"), "-o", str(client)],
                   cwd=ROOT, check=True)
    return ["--extern", "example_counter=" + str(client)]


def check():
    modules = []
    count = 0
    for page in sorted((BOOK / "guides").glob("*.md")):
        fences = re.findall(r"^```(.*)$", page.read_text(), flags=re.M)
        modes = fences[::2]
        if len(fences) % 2 or any(fences[1::2]) or set(modes) - {"rust", "no_run", "sh", "toml", "text"}:
            raise ValueError(f"Review code blocks in {page}")
        examples = modes.count("rust") + modes.count("no_run")
        if not examples:
            raise ValueError(f"Add a checked Rust example to {page}")
        count += examples
        modules.append(f'#[doc = include_str!({json.dumps(str(page))})]\npub mod {page.stem.replace("-", "_")} {{}}')
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "guide.rs"
        source.write_text("\n".join(modules))
        deps = externs()
        args = ["rustdoc", "--test", "--edition=2024", *deps, *counter(tmp, deps), str(source)]
        output = subprocess.run(args, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if output.returncode:
            raise SystemExit(output.stdout)
        passed = sum(map(int, re.findall(r"test result: ok\. (\d+) passed", output.stdout)))
        if passed != count:
            raise ValueError(f"Expected {count} guide examples, ran {passed}\n{output.stdout}")
        print(f"Checked {count} Rust examples from {len(modules)} guides.")


if __name__ == "__main__":
    check()
