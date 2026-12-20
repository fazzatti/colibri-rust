use super::*;
use std::collections::BTreeSet;
/// Identifier recorded by the default build command checker.
pub const DEFAULT_BUILD_COMMAND_POLICY_ID: &str = "colibri.stellar-contract-build-command";
/// Identifier recorded by the default build option checker.
pub const DEFAULT_BUILD_OPTION_POLICY_ID: &str = "colibri.stellar-contract-build-options";
const FLAGS: &[&str] = &[
    "--all-features",
    "--ignore-checks",
    "--locked",
    "--no-default-features",
    "--offline",
    "--optimize",
    "--release",
    "--wasm32v1-none",
];
const VALUES: &[&str] = &["--features", "--manifest-path", "--package", "--profile"];
/// Evaluate the ordered command arguments before running a build.
#[async_trait]
pub trait BuildCommandPolicy: Send + Sync {
    /// Return a structured acceptance decision for the proposed command.
    async fn evaluate(&self, arguments: &[String]) -> Result<PolicyDecision>;
}
/// Validate individual flags in the context of an already selected command.
#[async_trait]
pub trait BuildOptionPolicy: Send + Sync {
    /// Inspect ordered options and command arguments without shell expansion.
    async fn evaluate(&self, options: &[String], arguments: &[String]) -> Result<PolicyDecision>;
}

/// Accept exactly the two arguments `contract` and `build` in that order.
#[derive(Default, Clone, Copy)]
pub struct DefaultBuildCommandPolicy;
#[async_trait]
impl BuildCommandPolicy for DefaultBuildCommandPolicy {
    async fn evaluate(&self, arguments: &[String]) -> Result<PolicyDecision> {
        let check = PolicyCheck::new("exact-command", arguments == ["contract", "build"])
            .observed(json!(arguments));
        Ok(PolicyDecision::new(
            DEFAULT_BUILD_COMMAND_POLICY_ID,
            vec![check],
            "The default executor accepts only contract build in that order.",
        ))
    }
}
fn safe_relative_path(path: &str) -> bool {
    !path.starts_with('/')
        && !path.contains(['\0', '\\', ':'])
        && !path.split('/').any(|p| p == "..")
        && path.split('/').any(|s| s != "." && !s.is_empty())
}
fn evaluate_option(raw: &str) -> PolicyCheck {
    let (name, value) = raw.split_once('=').unwrap_or((raw, ""));
    let valid = FLAGS.contains(&raw)
        || (VALUES.contains(&name)
            && !value.is_empty()
            && (name != "--manifest-path" || safe_relative_path(value)));
    let label = if name.is_empty() { "unknown" } else { name };
    PolicyCheck::new(format!("option:{label}"), valid).observed(json!(raw))
}
/// Check supported flags, singleton options and relative manifest paths.
#[derive(Default, Clone, Copy)]
pub struct DefaultBuildOptionPolicy;
#[async_trait]
impl BuildOptionPolicy for DefaultBuildOptionPolicy {
    async fn evaluate(&self, options: &[String], arguments: &[String]) -> Result<PolicyDecision> {
        let mut seen = BTreeSet::new();
        let singletons = options
            .iter()
            .map(|s| s.split('=').next().unwrap())
            .filter(|n| VALUES.contains(n))
            .all(|name| seen.insert(name));
        let mut checks = vec![
            PolicyCheck::new("command-context", arguments == ["contract", "build"])
                .observed(json!(arguments)),
        ];
        checks.extend(options.iter().map(|s| evaluate_option(s)));
        checks.push(PolicyCheck::new("singleton-options", singletons));
        Ok(PolicyDecision::new(
            DEFAULT_BUILD_OPTION_POLICY_ID,
            checks,
            "A build option is unsupported, incomplete, duplicated or escapes the source root.",
        ))
    }
}
