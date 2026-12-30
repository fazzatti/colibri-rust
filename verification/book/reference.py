"""Produce a diffable Markdown reference from Colibri's compiled public surface."""
from collections import defaultdict
from functools import lru_cache
import json
import os
from pathlib import Path
import re
import subprocess

import defaults

from extract import BOOK, CRATES, ROOT, leaf, parent
from topics import GUIDES, IMPORTS, MODULES, RELATED_GUIDES

CODES = "stellar_colibri::error::codes"
KIND = {"type_alias": "Type alias", "struct": "Struct", "enum": "Enum", "trait": "Trait",
        "function": "Function", "constant": "Constant", "static": "Static", "external": "Import"}
TRAITS = {
    "Ord": "Compare two values using their total ordering.",
    "Display": "Format the value with the standard Rust display formatter.",
    "Serialize": "Write the value through a Serde serializer.",
    "FromStr": "Parse text using `str::parse` and handle the associated error.",
}


def relative(page, target):
    return Path(os.path.relpath(target, page.parent)).as_posix()


def module_page(name):
    crate, *parts = name.split("::")
    slug = "-".join(parts).replace("_", "-") or "README"
    return BOOK / "reference" / CRATES[crate] / (slug + ".md")


def text(body):
    s = body.split("```")[0].strip()
    s = re.sub(r"\[(`[^`]+`)\]", r"\1", s)
    s = re.sub(r"\[([A-Za-z]+::\w+)\]", r"`\1`", s)
    return " ".join(s.split()).replace("|", r"\|")


def table(columns, rows):
    if not rows:
        return ""
    return "\n".join("| " + " | ".join(row) + " |" for row in
                     [columns, ["---"] * len(columns), *rows])


def inline(value):
    return "`" + value.replace("|", r"\|") + "`"


def source(page, row):
    path, line = row["location"].rsplit(":", 1)
    return relative(page, ROOT / path) + "#L" + line


def heading(key, row):
    return KIND[row["kind"]] + " " + leaf(key)


def slug(title):
    return title.lower().replace(" ", "-")


def families():
    path = ROOT / "verification/catalog/errors.jsonl"
    groups = defaultdict(list)
    for line in path.read_text().splitlines():
        row = json.loads(line)
        groups[row["family"]].append(row)
    return groups


def codes(api, entries, marker):
    from recovery import ADVICE
    groups = families()
    if groups.keys() != ADVICE.keys():
        raise ValueError(f"Review error contexts {groups.keys() ^ ADVICE.keys()}")
    expected = {CODES + "::" + r["code"] for rows in groups.values() for r in rows}
    if expected != set(entries) - {CODES + "::ALL"}:
        raise ValueError("Error catalog does not match public constants")
    page = module_page(CODES)
    out = [
        "## Look up a failure",
        "Match the typed constant with `error.is(code)`. The condition names below are stable identifiers. "
        "The domain identifies the originating package or subsystem. The displayed message may contain more context. Preserve the original error when you add application context. "
        "Some codes describe inputs rejected by Rust’s type system and remain available for interoperability.",
        "## Constant ALL",
        "`pub const ALL: &[ErrorCode]` lists every built-in code in sorted order. "
        "Use this registry to classify a received code. Each table links to the exact Rust definition.",
        "## By context",
        table(["Context", "Codes"], [
            (f"[{title}](#{slug(title)})", str(len(groups[name])))
            for name, (title, _) in ADVICE.items()]),
    ]
    if len(set(slug(title) for title, _ in ADVICE.values())) != len(ADVICE):
        raise ValueError("Ambiguous error context")
    for name, (title, advice) in ADVICE.items():
        rows = sorted(groups[name], key=lambda r: r["code"])
        out += [f"## {title}", advice]
        data = []
        for row in rows:
            key = row["code"]
            data.append((marker(CODES + "::" + key) + f"[`{key}`]({source(page, api[CODES+'::'+key])})",
                         inline(row["condition"]), inline(row["domain"])))
        out.append(table(["Code", "Condition", "Domain"], data))
    return out


def destination(api, key):
    canonical = api[key]["canonical"] if key in api else key
    if canonical in MODULES:
        return module_page(canonical), ""
    if parent(canonical) not in MODULES:
        canonical = parent(canonical)
    page = module_page(parent(canonical))
    if parent(canonical) == CODES and leaf(canonical) != "ALL":
        return page, "#" + code_anchors()[leaf(canonical)]
    return page, "#" + slug(heading(canonical, api[canonical]))


@lru_cache(maxsize=1)
def code_anchors():
    from recovery import ADVICE
    return {r["code"]: slug(ADVICE[name][0]) for name, rows in families().items() for r in rows}


def link(page, api, key, label=None):
    target, anchor = destination(api, key)
    href = ("" if page == target else relative(page, target)) + anchor
    return f"[{label or inline(leaf(key))}]({href})"


CLI = {
    "stellar_colibri_testkit::recorder::cli": "colibri-recorder",
    "stellar_colibri_bindgen::cli": "colibri-bindgen",
    "stellar_colibri_verify::cli": "colibri-verify",
}


@lru_cache(maxsize=1)
def usage():
    """Use the actual programs so flags and help cannot silently diverge."""
    args = ["cargo", "build", "--locked", "--workspace", "--bins", "--message-format=json-render-diagnostics"]
    messages = subprocess.check_output(args, cwd=ROOT, text=True)
    output = {}
    for row in map(json.loads, messages.splitlines()):
        if row["reason"] == "compiler-artifact" and row["target"]["name"] in CLI.values() and row["executable"]:
            help_text = subprocess.check_output([row["executable"], "--help"], text=True, cwd=ROOT)
            output[row["target"]["name"]] = "\n".join(line.rstrip() for line in help_text.strip().splitlines())
    return output


def member_rows(page, paths, marker, default):
    out = []
    for key, row in paths:
        decl = row["decl"].removesuffix(",")
        if row["fields"]:
            decl += " { " + ", ".join(field for field, _ in row["fields"]) + " }"
        label = f"[{inline(decl)}]({source(page, row)})"
        explanation = text(row["docs"]) if row["docs"] else TRAITS[row["trait"]]
        for field, docs in row["fields"]:
            explanation += " " + inline(field.split(":")[0]) + " " + text(docs)
        if row.get("receiver"):
            label = inline(row["receiver"]) + " · " + label
        if "trait" in row:
            label = inline(row["trait"]) + " · " + label
        initial = []
        if row["kind"] == "struct_field" and (isinstance(default, dict) or default == "derived"):
            initial = [inline(defaults.field_value(default, decl))]
        out.append((marker(key) + label, *initial, explanation))
    return out


def definition(page, api, key, members, marker):
    row = api[key]
    kind, decl = row["kind"], row["decl"]
    out = ["## " + heading(key, row)]
    if kind == "external":
        if decl in api:
            origin = link(page, api, decl, inline(decl))
            body = f"Re-export of {origin}. Both import paths refer to the same definition."
        else:
            body = IMPORTS[leaf(key)] + " Imported from " + inline(decl) + "."
        return out + [body + f" [Import]({source(page, row)})"]
    if kind == "constant" and len(decl) > 260:
        decl = decl.split(" = ")[0]
    out += [text(row["docs"]), f"{inline(decl)} · [Source]({source(page, row)})"]
    default = None
    if row.get("default"):
        default = row["default"]["value"]
        impl = f'[Default implementation]({source(page, row["default"])})'
        fields = (member for k in members for member in [api[k], *api[k]["alternatives"]])
        if isinstance(default, dict) and not any(m["kind"] == "struct_field" for m in fields):
            out.append(impl + " uses " + ", ".join(inline(k + " = " + v) for k, v in default.items()) + ".")
        elif isinstance(default, dict) or default == "derived":
            out.append(impl + ".")
        elif default.startswith(("the ", "interactive ")):
            out.append(impl + (" is " if default.startswith("interactive ") else " selects ") + default + ".")
        else:
            out.append(impl + " selects " + inline(default.replace("Self::", leaf(key) + "::")) + ".")
    sections = (
        ({"variant"}, "Variant and payload"), ({"struct_field"}, "Public field"),
        ({"assoc_const", "assoc_type"}, "Associated item"), ({"function"}, "Method"),
        ({"trait_method"}, "Trait implementation"),
    )
    for group, label in sections:
        paths = [(k if v is api[k] else None, v) for k in members
                 for v in [*api[k]["alternatives"], api[k]] if v["kind"] in group]
        if paths:
            rows = member_rows(page, paths, marker, default)
            columns = [label, "Initial value", "Behavior"] if len(rows[0]) == 3 else [label, "Behavior"]
            out.append(table(columns, rows))
    if row["implementations"]:
        title = "Available implementations" if kind == "trait" else "Conversions and other implementations"
        out.append("**" + title + "**")
        out.append("\n".join(f"- [{inline(signature)}]({source(page, dict(location=location))})"
                             for signature, location in row["implementations"]))
    return out


def generate(api, marker=lambda key: ''):
    """Every path resolves to a module page, definition or member of a definition."""
    pages = {}
    children = defaultdict(list)
    for key in api:
        children[parent(key)].append(key)
    modules = {*CRATES, *(k for k, v in api.items() if v["kind"] == "module" and k == v["canonical"])}
    if modules != MODULES.keys():
        raise ValueError(f"Unassigned guide topics {modules ^ MODULES.keys()}")
    mapped = set(modules)
    for module, guide in MODULES.items():
        page = module_page(module)
        out = ["# " + module, f"[API reference](../README.md) · [{GUIDES[guide]}](../../guides/{guide}.md)"]
        if module not in CRATES:
            docs = api[module]["docs"]
            # Modules that embed a README have their own examples in Rustdoc.
            # Keep the summary in this index and link to the checked walkthroughs.
            out.append(text(docs.split("\n\n")[0] if module in RELATED_GUIDES else docs))
        else:
            out.append(f"Import this crate as `{module}`. Select a module for its complete signatures. "
                       "The re-exports below are shorter paths to those same definitions.")
        if module in RELATED_GUIDES:
            related = [f"[{GUIDES[s]}](../../guides/{s}.md)" for s in RELATED_GUIDES[module]]
            out.extend(["## Walkthroughs", "\n".join("- " + item for item in related)])
        if module in CLI:
            binary = CLI[module]
            out += ["## Command line", f"Run `cargo run --locked --bin {binary} -- --help` from the workspace root.",
                    "```text\n" + usage()[binary] + "\n```"]
        entries = sorted(children[module], key=lambda k: (leaf(k).lower(), k))
        if module == CODES:
            out += codes(api, entries, marker)
            mapped.update(entries)
        else:
            submodules, aliases, primary = [], [], []
            for key in entries:
                row = api[key]
                if row["canonical"] != key:
                    aliases.append((inline(leaf(key)), link(page, api, key, inline(row["canonical"]))))
                elif row["kind"] == "module":
                    submodules.append((link(page, api, key), text(row["docs"].split("\n\n")[0])))
                else:
                    primary.append(key)
            if submodules:
                out.extend(["## Modules", table(["Module", "Purpose"], submodules)])
            if primary:
                out.append("## On this page")
                for kind in KIND:
                    items = [link(page, api, k) for k in primary if api[k]["kind"] == kind]
                    if items:
                        out.append(f"**{KIND[kind]}** " + " · ".join(items))
            if aliases:
                out += ["## Re-exports", table(["Also available here", "Definition"], aliases)]
            for key in primary:
                members = sorted(children[key], key=lambda k: (api[k]["location"].split(":")[0],
                                                                int(api[k]["location"].split(":")[-1]), k))
                out += definition(page, api, key, members, marker)
                mapped.add(key)
                mapped.update(members)
        if page in pages:
            raise ValueError(f"Duplicate reference page {page}")
        pages[page] = "\n\n".join(out) + "\n"
    absent = [k for k, v in api.items() if v["canonical"] not in mapped]
    if absent:
        raise ValueError(f"Missing reference coverage {absent[:10]}")
    return pages


def contents(api):
    from topics import CHAPTERS
    page = BOOK / "reference/README.md"
    out = ["# API reference", "[SDK guide](../README.md) · [All guides](../SUMMARY.md) · "
           "[Error catalog](runtime/error-codes.md) · [Runnable examples](../../examples/README.md)",
           "Choose the crate you import, then open its module. Each type groups its public fields, "
           "variants, associated items and methods. Select a signature to inspect the source. "
           "A re-export links to the original declaration. Importing either path gives the same item.",
           "## Crate roots", table(["Crate", "Role"], [
               (link(page, api, crate), purpose) for crate, purpose in zip(CRATES, [
                   "Runtime for Stellar and Soroban applications",
                   "In-memory Stellar, Quickstart, observers and test reports",
                   "Typed Rust client generation and the bindings CLI",
                   "Build reproduction, policy, Docker and evidence"]) ]),
           "## Reading a signature",
           "- `&self` borrows a handle. `&mut self` can update it. A method taking `self` consumes the value. "
           "Keep the returned value when chaining builder options.\n"
           "- `Result<Option<T>>` distinguishes a missing value from a failed lookup. Check which crate defines "
           "`Result`. Expand a type alias to find its concrete error.\n"
           "- A variant with parentheses carries positional values. Braces indicate named fields. "
           "Fields and methods can share a name. Specialized receivers identify the concrete generic type.\n"
           "- A linked guide shows examples, default behavior and failure handling. The native Rust documentation "
           "also lists trait implementations and compiler-provided methods. "
           "Third-party namespaces such as `xdr` and `convee` are documented here at their Colibri import boundary."]
    summary = ["# All guides", "[SDK guide](README.md) · [API reference](reference/README.md) · "
               "[Examples](../examples/README.md)"]
    for chapter, group in CHAPTERS:
        summary.append("## " + chapter)
        items = []
        for name, title, _ in group:
            guide = BOOK / "guides" / (name + ".md")
            if guide.read_text().splitlines()[0] != "# " + title:
                raise ValueError(f"Unexpected guide title {guide}")
            items.append(f"- [{title}](guides/{name}.md)")
        summary.append("\n".join(items))
    for crate, short in CRATES.items():
        rows = []
        for key in sorted(MODULES):
            if not key.startswith(crate + "::"):
                continue
            brief = text(api[key]["docs"].split("\n\n")[0])
            guide = MODULES[key]
            rows.append((link(page, api, key, inline(key[len(crate)+2:])), brief,
                         f"[{GUIDES[guide]}](../guides/{guide}.md)"))
        out += ["## " + short.title(), f"Open the {link(page, api, crate)} crate root for direct imports.",
                table(["Module", "Purpose", "Guide"], rows)]
    aliases = [(inline(k), link(page, api, k, inline(v["canonical"]))) for k, v in sorted(api.items())
               if v["kind"] == "module" and k != v["canonical"]]
    out += ["## Module aliases", table(["Additional path", "Definition"], aliases)]
    summary += ["## API reference", "\n".join(f"- [{name}](reference/{slug}/README.md)"
                                               for name, slug in CRATES.items())]
    return {page: "\n\n".join(out) + "\n", BOOK / "SUMMARY.md": "\n\n".join(summary) + "\n"}
