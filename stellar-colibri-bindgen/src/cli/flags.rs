use super::*;

const SWITCHES: &[&str] = &[
    "help",
    "force",
    "non-interactive",
    "allow-http",
    "include-provenance",
    "no-colibri",
];
const FIELDS: &[&str] = &[
    "wasm",
    "contract-id",
    "wasm-hash",
    "network",
    "rpc-url",
    "network-passphrase",
    "output",
    "target",
    "package-name",
    "client-name",
    "out",
];
/// Parsed generator arguments before defaults, prompts and semantic validation.
#[derive(Clone, Default)]
pub struct CliFlags {
    pub(super) values: BTreeMap<String, String>,
    switches: BTreeSet<String>,
}
impl CliFlags {
    /// Read a value by its canonical option name.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }
    /// Check whether a boolean switch was supplied.
    pub fn enabled(&self, key: &str) -> bool {
        self.switches.contains(key)
    }
    fn add(&mut self, flag: &str, iter: &mut std::slice::Iter<'_, String>) -> Result<()> {
        let name = flag.strip_prefix("--").ok_or_else(|| {
            CBG_001.error(format!(
                "Expected an option beginning with --, received {flag:?}"
            ))
        })?;
        let (key, inline) = name
            .split_once('=')
            .map_or((name, None), |(k, v)| (k, Some(v)));
        let key = if key == "class-name" {
            "client-name"
        } else {
            key
        };
        if self.get(key).is_some() || self.enabled(key) {
            return Err(CBG_001.error(format!("Duplicate --{key}")));
        }
        if SWITCHES.contains(&key) {
            if inline.is_some() {
                return Err(CBG_001.error(format!("--{key} takes no value")));
            }
            self.switches.insert(key.to_owned());
        } else if FIELDS.contains(&key) {
            let val = inline
                .or_else(|| iter.next().map(String::as_str))
                .filter(|v| !v.is_empty() && !v.starts_with("--"))
                .ok_or_else(|| CBG_001.error(format!("Missing value for --{key}")))?;
            self.values.insert(key.to_owned(), val.to_owned());
        } else {
            return Err(CBG_001.error(format!("Unknown --{key}")));
        }
        Ok(())
    }
    pub(super) fn sources(&self) -> impl Iterator<Item = &'static str> + '_ {
        options::SOURCES
            .iter()
            .map(|&(s, _)| s)
            .filter(|s| self.get(s).is_some())
    }
}
/// Parse long arguments in either `--name value` or `--name=value` form.
pub fn parse_cli_args(args: &[String]) -> Result<CliFlags> {
    let mut flags = CliFlags::default();
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        flags.add(flag, &mut iter)?;
    }
    if flags.sources().count() > 1 {
        return Err(CBG_001.error("Choose only one of --wasm, --wasm-hash or --contract-id"));
    }
    Ok(flags)
}
