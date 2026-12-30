use super::*;
const MIB: usize = 1024 * 1024;
/// Byte, entry and runtime budgets. Applied both before and during streaming.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct BuildVerificationLimits {
    /// Maximum input archive size before decompression.
    pub max_archive_bytes: usize,
    /// Maximum cumulative size of expanded source files.
    pub max_extracted_bytes: usize,
    /// Maximum allowed size of any individual source file.
    pub max_file_bytes: usize,
    /// Maximum Wasm candidate size in bytes.
    pub max_artifact_bytes: usize,
    /// Maximum number of entries in a source tree or archive.
    pub max_files: usize,
    /// Maximum accepted relative path length.
    pub max_path_length: usize,
    /// Upper bound on captured process log bytes.
    pub max_log_bytes: usize,
    /// Maximum retained structured verification log events.
    pub max_log_events: usize,
    /// Maximum number of redirects followed per download.
    pub max_redirects: usize,
    /// Download deadline in milliseconds.
    pub download_timeout_ms: u64,
    /// Build execution deadline in milliseconds.
    pub timeout_ms: u64,
    /// Memory allowance for the build container.
    pub memory_bytes: u64,
    /// CPU quota requested from the runner.
    pub cpus: u32,
    /// Process limit requested from the runner.
    pub pids: u32,
}
/// Standard source, artifact, process and logging limits used for verification.
pub const DEFAULT_BUILD_VERIFICATION_LIMITS: BuildVerificationLimits = BuildVerificationLimits {
    max_archive_bytes: 50 * MIB,
    max_extracted_bytes: 512 * MIB,
    max_file_bytes: 128 * MIB,
    max_artifact_bytes: 64 * MIB,
    max_files: 20_000,
    max_path_length: 512,
    max_log_bytes: MIB,
    max_log_events: 256,
    max_redirects: 5,
    download_timeout_ms: 30_000,
    timeout_ms: 600_000,
    memory_bytes: 4 * 1024 * 1024 * 1024,
    cpus: 2,
    pids: 512,
};
impl Default for BuildVerificationLimits {
    fn default() -> Self {
        DEFAULT_BUILD_VERIFICATION_LIMITS
    }
}
impl BuildVerificationLimits {
    /// Check the source, artifact and execution resource limits. Zero values
    /// would allow an unbounded request to reach a container runtime.
    /// This lower-level check leaves the redirect and log budgets to the caller.
    /// [crate::ContractBuildVerifier] requires those fields to be positive too.
    /// Use [crate::normalize_build_verification_limits] to check the full policy.
    ///
    /// ```rust
    /// use stellar_colibri_verify::{BuildVerificationLimits, normalize_build_verification_limits};
    ///
    /// let budget = BuildVerificationLimits { max_redirects: 0, ..Default::default() };
    /// assert!(budget.validate().is_ok());
    /// assert!(normalize_build_verification_limits(budget).is_err());
    /// ```
    pub fn validate(&self) -> Result<()> {
        let required = [
            self.max_archive_bytes,
            self.max_extracted_bytes,
            self.max_file_bytes,
            self.max_artifact_bytes,
            self.max_files,
            self.max_path_length,
        ];
        let runtime = [
            self.memory_bytes,
            self.timeout_ms,
            self.download_timeout_ms,
            self.cpus.into(),
            self.pids.into(),
        ];
        if required.contains(&0) || runtime.contains(&0) {
            return Err(BLDV_000.error("Source, build and execution limits must be positive"));
        }
        Ok(())
    }
}
