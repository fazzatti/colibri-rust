"""Read Default impls from the same public rustdoc graph as the declarations."""
import re

# Explain constants and internal implementation expressions in public terms.
EXPRESSIONS = {
    "genesis_time()": "Current Unix time on native hosts or 1_800_000_000 in raw Wasm",
    "CONTAINER.into()": '"colibri-stellar-quickstart"',
    "IMAGE.into()": '"stellar/quickstart"',
    "image_tags::LATEST.into()": '"latest"',
    "DEFAULT_ENABLED_SERVICES.to_vec()": "[Core, Horizon, Rpc]",
    "LOCAL.into()": '"127.0.0.1"',
    "limits.download_timeout_ms": "30_000",
    "limits.max_redirects": "5",
    "crate::LogLevel::Info": "LogLevel::Info",
}


def derived(index, item):
    if "enum" in item["inner"]:
        choices = [index[str(key)] for key in item["inner"]["enum"]["variants"]]
        default, = [v["name"] for v in choices if {"other": "#[default]"} in v["attrs"]]
        return f"Self::{default}"
    return "derived"


def describe(index, item, source):
    data = next(iter(item["inner"].values()))
    for key in data.get("impls", []):
        entry = index[str(key)]
        impl = entry["inner"]["impl"]
        if (impl.get("trait") or {}).get("path") != "Default" or impl["blanket_impl"]:
            continue
        span = entry["span"]
        if "automatically_derived" in entry["attrs"]:
            value = derived(index, item)
        elif "graph!" in source(entry):
            value = "the standard steps and connectors for this pipeline"
        else:
            body = source(entry).split("fn default() -> Self {", 1)[1].rsplit("}", 2)[0].strip()
            value = " ".join(body.split())
            if "Self {" in body and item["name"] != "Terminal":
                fields = body.split("Self {", 1)[1].rsplit("}", 1)[0].strip().splitlines()
                value = {}
                for field in fields:
                    name, expr = field.strip().rstrip(",").split(": ", 1)
                    value[name] = EXPRESSIONS.get(expr, expr.removesuffix(".into()"))
            if item["name"] == "Terminal":
                value = "interactive when both stdin and stdout are terminals"
            if item["name"] == "ExecutionRecorder":
                value = "Self::new(RecorderOptions::default())"
        return {"location": f'{span["filename"]}:{span["begin"][0]}', "value": value}
    return None


def field_value(default, declaration):
    key, sep, field_type = declaration.partition(": ")
    if not sep or not default:
        return None
    if isinstance(default, dict):
        return default[key]
    if default != "derived":
        return None
    root = field_type.split("<", 1)[0]
    if root == "Option":
        return "None"
    if root == "bool":
        return "false"
    if re.fullmatch("[iuf](8|16|32|64|128|size)", root):
        return "0"
    if root == "String":
        return '""'
    if root in {"Vec", "BTreeMap", "BTreeSet", "HashMap", "HashSet"}:
        return root + "::new()"
    return root + "::default()"
