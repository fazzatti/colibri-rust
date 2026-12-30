"""Keep links to sources, lessons and verification guides usable in a fresh checkout."""
from pathlib import Path
import posixpath
import re
import subprocess
import sys
import unittest
from unittest.mock import patch
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
REPO = "https://github.com/fazzatti/colibri-rust/"
LINK = re.compile(r"\]\(([^()\s]+)\)")
REMOTE = re.compile(re.escape(REPO) + r"(?:tree|blob)/main/")


def relative(source, link):
    path = REMOTE.sub("", link)
    parts = urlsplit(path)
    if parts.scheme or parts.netloc:
        return None
    if not parts.path:
        return source
    parent = posixpath.dirname(source) if path == link else ""
    return posixpath.normpath(posixpath.join(parent, unquote(parts.path)))


class DocumentationTests(unittest.TestCase):
    def test_case_only_rustdoc_alias_keeps_the_declared_type_name(self):
        with patch.object(sys, "path", [str(ROOT / "verification/book"), *sys.path]):
            from extract import signature
            page = '<pre class="rust item-decl"><code>pub struct SDEX&lt;T&gt; {}</code></pre>'
            self.assertEqual(signature(page, False, "struct", "Sdex"), "pub struct Sdex<T>")

    def test_guide_labels_follow_fence_modes_outside_the_copy_target(self):
        with patch.object(sys, "path", [str(ROOT / "verification/book"), *sys.path]):
            from render import label_examples
            md = "```rust\nrun();\n```\n```no_run\nsubmit();\n```\n"
            code = '<div class="example-wrap"><pre><code>{}</code></pre></div>'
            html = code.format("run();") + code.format("submit();")
            labeled = label_examples("guide", md, html)
            self.assertEqual(re.findall(r'class="example-label">([^<]+)', labeled),
                             ["Rust · Tested offline", "Rust · Compile check"])
            self.assertEqual(re.findall(r"<code>(.*?)</code>", labeled), ["run();", "submit();"])
            with self.assertRaises(ValueError):
                label_examples("guide", md, code.format("run();"))
            with self.assertRaises(ValueError):
                label_examples("guide", md.replace("no_run", "ignore"), html)

    def test_guide_search_preserves_the_rendered_heading_target(self):
        with patch.object(sys, "path", [str(ROOT / "verification/book"), *sys.path]):
            from render import guide_sections
            html = ('<h2 id="advance-1"><a href="#advance-1">link</a>Use <code>advance</code> &amp; check</h2>'
                    '<h2 id="reference"><a href="#reference">link</a>Reference and examples</h2>')
            self.assertEqual(list(guide_sections("Clock", "time.html", html)),
                             [["Use advance & check", "time.html#advance-1", "Clock"]])

    def test_relative_links_resolve_against_the_guide(self):
        self.assertEqual(relative("examples/token/README.md", "../README.md#token"), "examples/README.md")

    def test_package_absolute_links_resolve_against_the_repository(self):
        self.assertEqual(relative("stellar-colibri/README.md", REPO + "tree/main/examples"), "examples")

    def test_external_guides_are_not_local_files(self):
        self.assertIsNone(relative("README.md", "https://docs.rs/convee/"))

    def test_each_local_destination_is_distributed_with_the_sources(self):
        names = subprocess.check_output([
            "git", "ls-files", "--cached", "--others", "--exclude-standard", "-z",
        ], cwd=ROOT).decode().split("\0")
        # Compare inventory strings as well as checking for files on disk. This
        # catches wrong-case paths even on case-insensitive development machines.
        files = {name for name in names if name and (ROOT / name).is_file()}
        paths = files | {str(parent) for name in files for parent in Path(name).parents}
        pages = sorted(name for name in files if name.endswith(".md"))
        self.assertIn("README.md", pages)
        for source in pages:
            for link in LINK.findall((ROOT / source).read_text()):
                target = relative(source, link)
                if target is None:
                    continue
                self.assertTrue(target in paths, f"{source} links to missing {link}")
                anchor = urlsplit(link).fragment
                if anchor and target.endswith(".md"):
                    text = (ROOT / target).read_text()
                    headings = re.findall(r"^#+ +(.+)$", text, re.MULTILINE)
                    anchors = {re.sub(r"[^\w -]", "", title.lower()).replace(" ", "-")
                               for title in headings}
                    self.assertIn(unquote(anchor), anchors, f"{source} links to missing {link}")
