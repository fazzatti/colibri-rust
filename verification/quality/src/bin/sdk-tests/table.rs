//! Format LLVM file summaries without walking sources or running tests again.
use super::Result;
use serde_json::Value;
use std::{fmt::Write, path::Path};

fn percent(metric: &Value) -> Result<Option<f64>> {
    let count = metric["count"].as_u64().ok_or("Missing LLVM counter")?;
    let hits = metric["covered"].as_u64().ok_or("Missing LLVM hits")?;
    if hits > count {
        return Err(format!("Invalid coverage: {hits} of {count}").into());
    }
    Ok((count != 0).then(|| hits as f64 * 100.0 / count as f64))
}

fn paint(text: String, value: Option<f64>, color: bool) -> String {
    if !color {
        return text;
    }
    let code = match value {
        Some(p) if p >= 80.0 => 32,
        Some(p) if p >= 50.0 => 33,
        Some(_) => 31,
        None => 90,
    };
    format!("\x1b[{code}m{text}\x1b[0m")
}

fn cell(value: Option<f64>, width: usize, color: bool) -> String {
    let text = match value {
        Some(n) if (99.95..100.0).contains(&n) => format!("{:>width$}", "<100"),
        Some(n) => format!("{n:>width$.1}"),
        None => format!("{:>width$}", "—"),
    };
    paint(text, value, color)
}

pub(super) fn render(data: &Value, root: &Path, color: bool) -> Result<String> {
    let report = &data["data"][0];
    let totals = &report["totals"];
    let files = report["files"].as_array().ok_or("Missing LLVM files")?;
    if files.is_empty() || percent(&totals["lines"])?.is_none() {
        return Err("No instrumented SDK sources in this run".into());
    }
    let (metric, title) = if percent(&totals["branches"])?.is_some() {
        ("branches", "Branch %")
    } else {
        ("regions", "Region %")
    };
    let mut rows = Vec::with_capacity(files.len() + 1);
    for file in files {
        let path = Path::new(file["filename"].as_str().ok_or("Missing LLVM filename")?);
        let name = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        rows.push((name, &file["summary"]));
    }
    rows.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    // LLVM totals are weighted by counter counts. Averaging file percentages
    // would give a two-line module the same weight as a large client.
    rows.push(("All files".into(), totals));
    let width = rows
        .iter()
        .map(|(name, _)| name.chars().count())
        .max()
        .unwrap();
    let mut table = format!(
        "| {:<width$} | {title} | Function % | Line % |\n| {} | -------- | ---------- | ------ |\n",
        "File",
        "-".repeat(width)
    );
    for (name, row) in rows {
        let lines = percent(&row["lines"])?;
        let label = paint(format!("{name:<width$}"), lines, color);
        let first = cell(percent(&row[metric])?, 8, color);
        let functions = cell(percent(&row["functions"])?, 10, color);
        writeln!(
            table,
            "| {label} | {first} | {functions} | {} |",
            cell(lines, 6, color)
        )?;
    }
    Ok(table)
}
