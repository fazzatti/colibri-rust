use super::*;
use std::collections::BTreeMap;
const VALUE_FLAGS: &[&str] = &[
    "contract-id",
    "wasm-hash",
    "wasm",
    "external-ref-owner",
    "external-ref-tag",
    "external-ref-tag-base64",
    "network",
    "rpc-url",
    "network-passphrase",
    "source",
    "source-url",
    "github-owner",
    "github-repository",
    "github-revision",
    "github-format",
    "github-release-tag",
    "github-release-asset",
    "github-token-env",
    "recipe",
    "container-name-prefix",
    "evidence",
    "logs",
    "log-format",
];
const SWITCHES: &[&str] = &["allow-http", "allow-build-network", "json", "quiet", "help"];
/// Validated switches and optional values keyed by name without leading dashes.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct ParsedBuildVerificationFlags(BTreeMap<String, Option<String>>);
impl ParsedBuildVerificationFlags {
    /// Return whether the caller supplied the option, including a valueless switch.
    pub fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }
    /// Borrow the argument paired with a value-taking flag.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.0.get(name).and_then(Option::as_deref)
    }
    /// Check for a standalone help request and reject extra options alongside it.
    pub fn help(&self) -> Result<bool> {
        if self.has("help") && self.0.len() != 1 {
            return Err(BLDV_110.error("Run --help on its own"));
        }
        Ok(self.has("help"))
    }
    fn insert(&mut self, arg: &str, iter: &mut std::slice::Iter<'_, String>) -> Result<()> {
        let name = flag_name(arg)?;
        if self.has(name) {
            return Err(BLDV_108.error(format!("Supply {arg} only once")));
        }
        let value = if SWITCHES.contains(&name) {
            None
        } else {
            Some(next_value(name, iter.next())?)
        };
        self.0.insert(name.to_owned(), value);
        Ok(())
    }
}
fn invalid_flag(arg: &str) -> ColibriError {
    if arg.starts_with('-') {
        BLDV_107.error("Unknown flag. Run --help to see the supported options")
    } else {
        BLDV_106.error("Provide a flag for each argument")
    }
}
fn flag_name(arg: &str) -> Result<&str> {
    if arg == "-h" {
        return Ok("help");
    }
    arg.strip_prefix("--")
        .filter(|name| SWITCHES.contains(name) || VALUE_FLAGS.contains(name))
        .ok_or_else(|| invalid_flag(arg))
}
fn next_value(name: &str, value: Option<&String>) -> Result<String> {
    value
        .filter(|v| !v.is_empty() && v.as_str() != "-h" && !v.starts_with("--"))
        .cloned()
        .ok_or_else(|| BLDV_109.error(format!("Provide a value for --{name}")))
}
/// Parse arguments after the executable name, rejecting duplicates and unknown flags.
pub fn parse_build_verification_flags(args: &[String]) -> Result<ParsedBuildVerificationFlags> {
    let mut flags = ParsedBuildVerificationFlags::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        flags.insert(arg, &mut iter)?;
    }
    Ok(flags)
}
/// Borrow a string option using its long name without the dashes.
pub fn get_build_verification_string_flag<'a>(
    flags: &'a ParsedBuildVerificationFlags,
    name: &str,
) -> Option<&'a str> {
    flags.value(name)
}
