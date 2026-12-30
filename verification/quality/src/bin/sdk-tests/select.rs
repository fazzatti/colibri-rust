use super::{KIT, Result, SDK, VERIFY};
use std::path::Path;

#[derive(Debug)]
pub struct Selection {
    pub package: String,
    pub target: String,
    pub filter: String,
}

impl Selection {
    pub fn from_path(input: &str, filter: &str) -> Result<Self> {
        if input.is_empty() {
            return Err("Pass FILE=stellar-colibri/tests/contracts/calls.rs and optionally FILTER=test_name".into());
        }
        let file = Path::new(input)
            .canonicalize()
            .map_err(|e| format!("{input}: {e}"))?;
        let path = file.strip_prefix(std::env::current_dir()?.canonicalize()?)?;
        if !file.is_file() || file.extension().and_then(|s| s.to_str()) != Some("rs") {
            return Err("FILE must be a Rust test file".into());
        }
        Self::parse(path, filter)
    }

    pub(super) fn parse(path: &Path, filter: &str) -> Result<Self> {
        let stem = path.with_extension("");
        let parts: Vec<_> = stem
            .iter()
            .map(|p| p.to_str().unwrap_or_default())
            .collect();
        let [package, "tests", suite, modules @ ..] = parts.as_slice() else {
            return Err("Expected a path under a workspace crate's tests directory".into());
        };
        if !matches!(*package, SDK | KIT | VERIFY | "stellar-colibri-bindgen")
            || matches!(*suite, "support" | "testnet")
        {
            return Err(
                "Select an SDK test target. Public Testnet deployment is deliberately excluded."
                    .into(),
            );
        }
        let mut target = *suite;
        let mut prefix = modules.to_vec();
        if target == "unit" {
            target = "lib";
            match (*package, modules) {
                (VERIFY, ["blocking"]) => prefix = vec!["tests"],
                (KIT, ["snapshot"]) => prefix.push("tests"),
                (KIT, ["enforcing"]) => {
                    prefix = vec!["soroban", "invoke", "vm", "tests"];
                }
                (KIT, ["mod"]) => prefix = vec!["tests"],
                (KIT, _) => prefix.insert(0, "tests"),
                _ => prefix.push("tests"),
            }
            if *package == KIT {
                prefix.insert(0, "env");
            }
        } else if prefix.last() == Some(&"main") || prefix.last() == Some(&"mod") {
            prefix.pop();
        }
        if filter.starts_with('-') || filter.contains(char::is_whitespace) {
            return Err(
                "FILTER must be a test name or module path, not test harness arguments".into(),
            );
        }
        let mut name = prefix.join("::");
        if !name.is_empty() {
            name.push_str("::");
        }
        name.push_str(filter);
        Ok(Self {
            package: package.to_string(),
            target: target.into(),
            filter: name,
        })
    }
}
