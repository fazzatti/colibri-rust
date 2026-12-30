"""Render the checked Markdown with the pinned Rust highlighter, without a server."""
from concurrent.futures import ThreadPoolExecutor
from html import escape, unescape
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
from urllib.parse import unquote, urlsplit

from extract import BOOK, CRATES, ROOT, filename, leaf
import reference
from reference import module_page, relative
from snippets import LABELS, block_modes
from topics import CHAPTERS, GUIDES, MODULES

DEST = ROOT / "target/guide"
HOME = BOOK / "README.md"
INDEX = BOOK / "reference/README.md"
GUIDE = {slug: BOOK / f"guides/{slug}.md" for slug in GUIDES}
MODULE = {module_page(k): k for k in MODULES}
VERSION = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.M)[1]
MARK = """<svg viewBox="0 0 40 40" fill="currentColor" aria-hidden="true">
<path d="M1 2L27 18 39 12 30 22 22 29 15 39 18 25 6 16 16 18Z"/>
<path d="M12 1 28 15 25 15Z" opacity=".6"/></svg>"""


def output(page):
    path = DEST / page.relative_to(BOOK)
    return path.with_name("index.html") if path.name == "README.md" else path.with_suffix(".html")


def local_link(page, href):
    parts = urlsplit(href)
    if not parts.path or parts.netloc or parts.scheme:
        return href
    target = Path(os.path.normpath(page.parent / unquote(parts.path)))
    fragment = parts.fragment
    if target.is_relative_to(BOOK):
        target = output(target)
    elif target.suffix == ".rs" and fragment.startswith("L"):
        crate, folder, *rest = target.relative_to(ROOT).parts
        if folder == "src":
            target = (ROOT / "target/doc/src" / crate.replace("-", "_")).joinpath(*rest).with_suffix(".rs.html")
            fragment = fragment[1:]
    return relative(output(page), target) + (("#" + fragment) if fragment else "")


def navigation(page):
    def link(target, label):
        active = ' aria-current="page"' if page == target else ""
        return f'<a href="{relative(output(page), output(target))}"{active}>{escape(label)}</a>'
    items = [link(HOME, "Overview"), link(BOOK / "SUMMARY.md", "All guides"),
             link(INDEX, "API reference")]
    if page.is_relative_to(INDEX.parent):
        for crate, short in CRATES.items():
            items.append(f"<h3>{short.title()}</h3>")
            items.append(link(module_page(crate), crate))
            items.extend(link(module_page(key), key[len(crate)+2:]) for key in sorted(MODULES)
                         if key.startswith(crate + "::"))
    else:
        for chapter, group in CHAPTERS:
            items.append(f"<h3>{chapter}</h3>")
            items.extend(link(GUIDE[key], title) for key, title, _ in group)
    return "".join(items)


HEADINGS = re.compile(r'<h2 id="([^"]+)"><a [^>]+>.*?</a>(.*?)</h2>')


def label_examples(page, markdown, content):
    """Keep run expectations outside the copied code, including on small screens."""
    modes = block_modes(page, markdown)
    wrapper = '<div class="example-wrap">'
    before, *blocks = content.split(wrapper)
    if len(blocks) != len(modes):
        raise ValueError(f"Rustdoc rendered a different number of code blocks in {page}")
    return before + "".join(
        f'{wrapper}<span class="example-label">{LABELS[mode]}</span>{block}'
        for mode, block in zip(modes, blocks)
    )


def guide_sections(name, href, html):
    """Use rustdoc's anchors directly, including its disambiguation of repeated headings."""
    for anchor, heading in HEADINGS.findall(html):
        title = unescape(re.sub(r"<[^>]*>", "", heading))
        if title != "Reference and examples":
            yield [title, f"{href}#{anchor}", name]


def render_page(page, markdown):
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "page.md"
        source.write_text(markdown)
        subprocess.run(["rustdoc", "--edition=2024", "--markdown-no-toc", "-o", tmp, str(source)],
                       cwd=ROOT, check=True)
        rendered = (source.with_suffix(".html")).read_text()
    content = rendered[rendered.index('<h1 class="title">'):rendered.index("</body>")]
    content = re.sub(r'href="([^"]+)"', lambda m: 'href="' + local_link(page, m[1]) + '"', content)
    content = re.sub(r'<tr><td><span id="(item-[^"]+)"></span>', r'<tr id="\1"><td>', content)
    title = escape(markdown.splitlines()[0].removeprefix("# "))
    toc = "".join(f'<a href="#{key}">{label}</a>' for key, label in HEADINGS.findall(content))
    target = output(page)
    base = relative(target, DEST) + "/"
    module = MODULE.get(page, "stellar_colibri")
    native = relative(target, filename(module, "module"))
    section = "API reference" if page.is_relative_to(INDEX.parent) else "SDK guide"
    if page in GUIDE.values():
        content = label_examples(page, markdown, content)
        section = next(chapter for chapter, group in CHAPTERS
                       if any(GUIDE[g] == page for g, _, _ in group))
    cls = "home" if page == HOME else "api" if page in MODULE else "guide"
    doc = f"""<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} · Colibri for Rust</title>
<link rel="stylesheet" href="{base}book.css">
<script defer src="{base}search.js"></script><script defer src="{base}book.js"></script></head>
<body class="{cls}" data-base="{base}">
<a class="skip" href="#content">Skip to content</a>
<header><div>
<button id="menu" aria-controls="nav" aria-expanded="false">Menu</button>
<a class="brand" href="{base}index.html">{MARK}Colibri <span>Rust SDK</span></a>
<a class="navlink" href="{base}SUMMARY.html">Guides</a>
<a class="navlink" href="{base}reference/index.html">API reference</a>
<a class="navlink" href="{native}">Rustdoc ↗</a>
<button id="search" aria-haspopup="dialog">Search the SDK <kbd>/</kbd></button>
</div></header>
<div class="layout"><nav id="nav" aria-label="Documentation">{navigation(page)}</nav>
<main id="content" tabindex="-1"><div class="eyebrow">{escape(section)} <b>/</b> {VERSION}</div>
{content}
<footer><a href="{base}index.html">SDK guide</a><a href="{base}reference/index.html">API reference</a>
<a href="{native}">Native Rust docs ↗</a></footer></main>
<aside aria-label="In this article"><h3>In this article</h3>{toc}</aside></div>
<dialog aria-label="Search documentation">
<form method="dialog"><input type="search" id="query" aria-label="Query"
placeholder="Search guides, types, methods or codes" autocomplete="off">
<button>Close</button></form><div id="feedback" role="status"></div><div id="matches"></div></dialog>
</body></html>"""
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(doc)
    return target, doc


def check(pages, search):
    anchors = {}
    for page, body in pages.items():
        keys = re.findall(r' id="([^"]+)"', body)
        if len(keys) != len(set(keys)):
            raise ValueError(f"Repeated fragment on {page}")
        anchors[page] = set(keys)

    source_lines = {}

    def validate(page, href):
        url = urlsplit(unescape(href))
        if url.scheme or url.netloc:
            return
        target = Path(os.path.normpath(page.parent / unquote(url.path))) if url.path else page
        if target in anchors:
            if url.fragment and unquote(url.fragment) not in anchors[target]:
                raise ValueError(f"Unknown fragment {href} on {page}")
        elif target.name.endswith(".rs.html"):
            if target not in source_lines:
                source_lines[target] = set(re.findall(r'<a href=#(\d+) id=', target.read_text()))
            if url.fragment not in source_lines[target]:
                raise ValueError(f"Unknown source line {href} on {page}")
        elif target.is_relative_to(DEST) or not target.exists():
            raise ValueError(f"Unknown destination {href} on {page}")

    for page, body in pages.items():
        for href in re.findall(r'<a [^>]*href="([^"]+)"', body):
            validate(page, href)
    for row in search:
        validate(output(HOME), row[1])


def build(api):
    anchors = {}

    def marker(key):
        if not key:
            return ""
        tag = "item-" + key.replace("::", "-")
        anchors[key] = "#" + tag
        return f'<span id="{tag}"></span>'

    marked = reference.generate(api, marker)
    sources = {path: marked.get(path) or path.read_text() for path in BOOK.rglob("*.md")}
    with ThreadPoolExecutor(max_workers=4) as pool:
        pages = dict(pool.map(lambda p: render_page(p, sources[p]), sorted(sources)))
    search = []
    for key, name in GUIDES.items():
        body = sources[GUIDE[key]].split("## Reference and examples")[0]
        target = output(GUIDE[key])
        href = relative(output(HOME), target)
        search.append([name, href, "Guide", body.lower()])
        search.extend(guide_sections(name, href, pages[target]))
    conditions = {row["code"]: row["condition"]
                  for rows in reference.families().values() for row in rows}
    for key in sorted({*api, *CRATES}):
        target, section = reference.destination(api, key)
        canonical = api[key]["canonical"] if key in api else key
        href = relative(output(HOME), output(target)) + anchors.get(canonical, section)
        kind = api[key]["kind"].replace("_", " ") if key in api else "crate"
        search.append([key, href, conditions.get(leaf(key), kind)])
    check(pages, search)
    (DEST / "search.js").write_text("const colibriIndex = " + json.dumps(search) + ";\n")
    for file in ("book.css", "book.js"):
        (DEST / file).write_text(Path(__file__).with_name(file).read_text())
    print(f"Checked {len(pages)} pages and {len(search)} search destinations. Open {output(HOME)}.")
