"""Refresh the API reference, check guide examples and optionally render local HTML."""
import argparse
import os
import subprocess

import extract
import reference
import snippets
from extract import BOOK, ROOT, rust_api
from topics import GUIDES


def refresh(write):
    subprocess.run(["cargo", "doc", "--locked", "--workspace", "--all-features", "--no-deps"],
                   cwd=ROOT, check=True,
                   env=dict(os.environ, RUSTDOCFLAGS="-D warnings -D missing-docs",
                            CARGO_TARGET_DIR=str(ROOT / "target")))
    rust_api.document()
    api = extract.load()
    pages = {**reference.generate(api), **reference.contents(api)}
    expected = set(pages) | {BOOK / "README.md"} | {BOOK / "guides" / f"{g}.md" for g in GUIDES}
    stale = []
    for path, content in pages.items():
        if path.exists() and path.read_text() == content:
            continue
        if write:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
        else:
            stale.append(path)
    if stale:
        raise ValueError(f"Run python3 -B verification/book/build.py --write to refresh {stale[0]}")
    unexpected = expected ^ set(BOOK.rglob("*.md"))
    if unexpected:
        raise ValueError(f"Review unexpected or missing pages {unexpected}")
    for key in api:
        path, _ = reference.destination(api, key)
        if path not in pages:
            raise ValueError(f"Missing page for {key}")
    print(f"Checked {len(pages)} generated pages.", flush=True)
    return api


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="Update generated Markdown in docs")
    parser.add_argument("--html", action="store_true", help="Build target/guide/index.html")
    args = parser.parse_args()
    api = refresh(args.write)
    snippets.check()
    if args.html:
        import render
        render.build(api)


if __name__ == "__main__":
    main()
