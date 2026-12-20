"""Join the reviewed rustdoc graph to the declarations printed by stable Rust."""
from collections import defaultdict
from functools import lru_cache
from html import unescape
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[2]
import rust_api
import defaults

CRATES = dict(zip(rust_api.LIBRARIES, ("runtime", "testkit", "bindings", "verifier")))
HTML = ROOT / "target/doc"
BOOK = ROOT / "docs"
SOURCES = {"function": "fn", "type_alias": "type"}
MEMBERS = {"struct_field": "structfield", "variant": "variant", "assoc_type": "associatedtype",
           "assoc_const": "associatedconstant", "trait_method": "method", "function": "method"}


def parent(path):
    return path.rsplit("::", 1)[0]


def leaf(path):
    return path.rsplit("::", 1)[-1]


def filename(path, kind):
    parts = path.split("::")
    if kind == "module":
        return HTML.joinpath(*parts, "index.html")
    return HTML.joinpath(*parts[:-1], f"{SOURCES.get(kind, kind)}.{parts[-1]}.html")


def plain(text):
    text = re.sub(r"<(?:br|wbr|div)\b[^>]*>", " ", text)
    text = unescape(re.sub(r"<[^>]*>", "", text)).replace("\u200b", "")
    text = re.sub(r"\s+", " ", text).replace("( ", "(").replace(", )", ")")
    return text.replace("]pub ", "] pub ").replace(" ,", ",").replace(")where ", ") where ").strip()


@lru_cache(maxsize=32)
def read(path):
    return path.read_text()


def signature(html, field, kind, name):
    if field:
        prefix = MEMBERS[kind]
        label = f'{prefix}.{name}'
        if prefix == "method" and f'id="tymethod.{name}"' in html:
            label = f"tymethod.{name}"
        pos = html.index(f'id="{label}"')
        if kind == "struct_field":
            start = html.index("<code>", pos)
            return plain(html[start:html.index("</code>", start)])
        section = html[pos:html.index("</section>", pos)]
        start = section.index('class="code-header">') + len('class="code-header">')
        return plain(section[start:])
    found = re.search(r'<pre class="rust item-decl"><code>(.*?)</code></pre>', html, re.S)
    if not found:
        raise ValueError(f"No public declaration for {name}")
    text = plain(found[1])
    if kind in {"enum", "struct", "trait"}:
        text = text.split(" {", 1)[0]
        # Rustdoc emits one file per alias. Case-insensitive filesystems
        # can serve an alias (SDEX) at the definition's path (Sdex).
        # Restore only the identifier, retaining the actual generic bounds.
        text = re.sub(rf"^(pub {kind} )(?i:{re.escape(name)})\b",
                      lambda match: match[1] + name, text)
    return text


def source_item(item):
    span = item["span"]
    first, col = span["begin"]
    last, end = span["end"]
    lines = read(ROOT / span["filename"]).splitlines()[first-1:last]
    lines[-1] = lines[-1][:end-1]
    lines[0] = lines[0][col-1:]
    return "\n".join(lines)


def declaration(entry, item, file, field):
    kind = entry["kind"]
    if kind == "module":
        return ""
    if kind == "external":
        return item["inner"]["use"]["source"]
    if kind == "function":
        # Show the signature a provider implements, before async_trait adds a boxed future.
        original = source_item(item).split("{", 1)[0].strip().rstrip(";")
        if original.startswith("async fn "):
            return " ".join(original.split()).replace("( ", "(").replace(", )", ")")
    return signature(read(file), field, kind, item["name"])


def variant_fields(item, index):
    form = item["inner"].get("variant", {}).get("kind")
    if isinstance(form, dict) and "struct" in form:
        for child in form["struct"]["fields"]:
            row = index[str(child)]
            yield source_item(row).rstrip(","), row["docs"]


def specializations(doc):
    """Recover the receiver when methods exist only on a concrete generic type."""
    result = {}
    for item in doc["index"].values():
        impl = item["inner"].get("impl")
        if not impl or impl["trait"] or item["crate_id"] or not item["span"]:
            continue
        target = source_item(item).split("{", 1)[0].strip()
        if target.startswith("impl ") and "<" in target:
            result.update(dict.fromkeys(impl["items"], target[5:]))
    return result


def load():
    entries, items, groups = {}, {}, defaultdict(list)
    collisions, receivers = defaultdict(list), {}

    def observe(path, item):
        if path in items:
            collisions[path].append(items[path])
        items[path] = item
        receivers[path] = special

    for crate in CRATES:
        doc = json.loads((rust_api.DOCS / "doc" / f"{crate}.json").read_text())
        special = specializations(doc)
        exports = rust_api.walk(doc, on_item=observe)
        for key, entry in exports.items():
            item = items[key]
            entry.update(docs=item["docs"], fields=list(variant_fields(item, doc["index"])))
            if entry["kind"] in {"enum", "struct"}:
                entry["default"] = defaults.describe(doc["index"], item, source_item)
            if parent(key) == crate or exports[parent(key)]["kind"] == "module":
                groups[crate, item["id"]].append(key)
        entries.update(exports)
    rust_api.check_surface(entries)
    for names in groups.values():
        # A re-export might have a different name or a rustdoc redirect page.
        def priority(path):
            file = filename(path, entries[path]["kind"])
            defined = file.is_file() and 'http-equiv="refresh"' not in read(file)[:1000]
            return (not defined, leaf(path) != items[path]["name"], -path.count("::"), path)
        best = min(names, key=priority)
        for path in names:
            entries[path]["canonical"] = best
    for path, entry in entries.items():
        if "canonical" not in entry:
            entry["canonical"] = entries[parent(path)]["canonical"] + "::" + leaf(path)
        canonical = entry["canonical"]
        if canonical not in entries:
            raise ValueError(f"Unresolved path {path} to {canonical}")
        if canonical != path:
            continue
        field = parent(path) not in CRATES and entries[parent(path)]["kind"] != "module"
        owner = parent(path) if field else path
        file = filename(owner, entries[owner]["kind"])
        try:
            # Fields and methods can share a name, as can methods in different
            # concrete impls. The public API inventory counts each path only once.
            variants = []
            for item in [*collisions[path], items[path]]:
                span = item["span"]
                row = dict(entry, docs=item["docs"], receiver=receivers[path].get(item["id"]))
                if collisions[path]:
                    row.update(kind=next(iter(item["inner"])),
                               location=f'{span["filename"]}:{span["begin"][0]}')
                if row["receiver"] and row["kind"] == "function":
                    row["decl"] = " ".join(source_item(item).split("{", 1)[0].split())
                else:
                    row["decl"] = declaration(row, item, file, field)
                variants.append(row)
            entry.update(variants[-1], alternatives=variants[:-1],
                         implementations=sorted(set(implementations(file, entry["kind"]))))
        except Exception as e:
            raise ValueError(f"Unresolved declaration for {path} at {file}") from e
    return entries


def implementations(file, kind):
    """Collect SDK-owned implementations, excluding blanket impls from dependencies."""
    if kind not in {"trait", "struct", "enum"}:
        return
    html = read(file)
    for group in re.finditer(r'<section id="impl-[^"]+" class="impl".*?</section>', html, re.S):
        block = group[0]
        source = re.search(r'href="[^"]*src/(stellar_colibri\w*)/([^"]+\.rs)\.html#(\d+)', block)
        header = re.search(r'<h3 class="code-header">(.*?)</h3>', block, re.S)
        if not source or not header:
            continue
        decl = plain(header[1])
        if " for " not in decl or re.search(
            r" (?:Clone|Debug|Copy|Eq|Hash|PartialEq|PartialOrd|Ord|Serialize|Deserialize<'de>|"
            r"Default|StructuralPartialEq|Display|FromStr) for ", decl
        ):
            continue
        crate, path, line = source.groups()
        location = f"{crate.replace('_', '-')}/src/{path}:{line}"
        yield (decl, location)
