use super::*;
use std::fs;

/// Return the validated argument vector for the container process without shell parsing.
pub fn build_docker_command(input: &ContractBuildPlan) -> Result<Vec<String>> {
    if input.arguments.is_empty()
        || input
            .arguments
            .iter()
            .any(|s| s.is_empty() || s.contains('\0'))
    {
        return Err(BLDV_088.error("Expected a non-empty vector of build arguments"));
    }
    Ok(input.arguments.clone())
}
fn validate(input: &ContractBuildPlan) -> Result<()> {
    let image = &input.image;
    if input.source_directory.as_os_str().is_empty() || input.rustup_toolchain.is_empty() {
        return Err(BLDV_088.error("A build requires a source directory and RUSTUP_TOOLCHAIN"));
    }
    let full = format!(
        "{}/{}@{}",
        image.registry, image.repository, image.manifest_digest
    );
    if image.reference != full
        || image.requested_digest != image.manifest_digest
        || !valid_digest(&image.manifest_digest)
        || full.starts_with('-')
    {
        return Err(BLDV_088.error("The approved digest must identify the exact requested image"));
    }
    input.limits.validate().map_err(|e| BLDV_088.caused_by(e))
}
fn directory(input: &ContractBuildPlan) -> Result<(String, Option<String>)> {
    let root = &input.source_directory;
    let (path, metadata) = fs::symlink_metadata(root)
        .and_then(|m| root.canonicalize().map(|p| (p, m)))
        .map_err(|e| BLDV_098.data(json!({"path":root})).with_cause(e))?;
    let value = path
        .to_str()
        .filter(|p| !p.contains([',', '"', '\r', '\n']))
        .ok_or_else(|| BLDV_098.error("Unsupported source mount path"))?;
    if !metadata.is_dir() {
        return Err(BLDV_098.error("A regular source directory is required"));
    }
    Ok((value.to_owned(), config::owner(&metadata)))
}
/// Generate `docker create` arguments. Builder-controlled values are always
/// after the immutable image reference, never interpreted as Docker flags.
pub fn build_container_arguments(input: &ContractBuildPlan, prefix: &str) -> Result<Vec<String>> {
    validate(input)?;
    let command = build_docker_command(input)?;
    let (source, user) = directory(input)?;
    let network = if input.allow_network {
        "bridge"
    } else {
        "none"
    };
    let limits = &input.limits;
    let mut args = vec![
        "create".into(),
        format!("--name={prefix}-{:032x}", rand::random::<u128>()),
        "--label=dev.colibri.build-verification.runner=1".into(),
        "--pull=never".into(),
        "--workdir=/source".into(),
        "--attach=stdout".into(),
        "--attach=stderr".into(),
        "--read-only".into(),
        "--cap-drop=ALL".into(),
        "--security-opt=no-new-privileges".into(),
        "--log-driver=none".into(),
        format!("--network={network}"),
        format!("--memory={}", limits.memory_bytes),
        format!("--cpus={}", limits.cpus),
        format!("--pids-limit={}", limits.pids),
        format!("--mount=type=bind,source={source},target=/source"),
        "--tmpfs=/tmp:rw,nosuid,nodev,size=268435456,mode=1777".into(),
        "--tmpfs=/cargo:rw,nosuid,nodev,size=1610612736,mode=1777".into(),
        format!("--env=RUSTUP_TOOLCHAIN={}", input.rustup_toolchain),
        "--env=CARGO_HOME=/cargo".into(),
        "--env=HOME=/tmp".into(),
    ];
    args.extend(user.map(|id| format!("--user={id}")));
    if let (Some(os), Some(arch)) = (&input.image.os, &input.image.architecture) {
        args.push(format!("--platform={os}/{arch}"));
    }
    args.push(input.image.reference.clone());
    args.extend(command);
    Ok(args)
}

pub(super) async fn execute(
    client: &dyn DockerBuildClient,
    args: &[&str],
    code: ErrorCode,
) -> Result<String> {
    client
        .execute(args)
        .await
        .map_err(|e| super::runner::normalize(e, code))
}
fn validate_runtime(raw: &str, image: &ContainerImageDetails) -> Result<()> {
    let info: Value = serde_json::from_str(raw).map_err(|e| BLDV_034.caused_by(e))?;
    if info["Config"]["Entrypoint"] != json!(["stellar"])
        || info["Config"]["WorkingDir"] != "/source"
    {
        return Err(BLDV_023.data(json!({"entrypoint":info["Config"]["Entrypoint"],"workingDir":info["Config"]["WorkingDir"]})));
    }
    let suffix = format!("@{}", image.manifest_digest);
    let matches = info["RepoDigests"].as_array().is_some_and(|items| {
        items
            .iter()
            .filter_map(Value::as_str)
            .any(|r| r.ends_with(&suffix))
    });
    if !matches {
        return Err(BLDV_072.data(
            json!({"approvedDigest":image.manifest_digest,"repoDigests":info["RepoDigests"]}),
        ));
    }
    Ok(())
}
pub(super) async fn prepare(
    client: &dyn DockerBuildClient,
    image: &ContainerImageDetails,
    pull: PullPolicy,
) -> Result<()> {
    execute(
        client,
        &["version", "--format", "{{.Server.Version}}"],
        BLDV_021,
    )
    .await?;
    if pull == PullPolicy::Always {
        execute(client, &["pull", &image.reference], BLDV_022).await?;
    }
    let raw = execute(
        client,
        &[
            "image",
            "inspect",
            "--format",
            "{{json .}}",
            &image.reference,
        ],
        BLDV_034,
    )
    .await?;
    validate_runtime(&raw, image)
}
struct Cleanup {
    id: String,
    client: Arc<dyn DockerBuildClient>,
}
impl Cleanup {
    async fn remove(&self) -> Result<()> {
        execute(&*self.client, &["rm", "--force", &self.id], BLDV_041)
            .await
            .map(drop)
    }
}
pub(super) struct OwnedContainer {
    cleanup: Option<Cleanup>,
    handle: tokio::runtime::Handle,
}
impl OwnedContainer {
    /// Finish creation even if the requesting future is dropped so that only
    /// a container whose ID was returned by Docker is ever removed.
    pub async fn create(client: Arc<dyn DockerBuildClient>, args: Vec<String>) -> Result<Self> {
        await_creation(tokio::spawn(async move {
            let args = args.iter().map(String::as_str).collect::<Vec<_>>();
            let id = execute(&*client, &args, BLDV_036).await?;
            if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(BLDV_036.error("Docker did not return a container ID"));
            }
            Ok(Self {
                cleanup: Some(Cleanup { id, client }),
                handle: tokio::runtime::Handle::current(),
            })
        }))
        .await
    }
    pub fn id(&self) -> &str {
        &self.cleanup.as_ref().expect("owned container").id
    }
    pub async fn close(mut self) -> Result<()> {
        let result = self
            .cleanup
            .as_ref()
            .expect("owned container")
            .remove()
            .await;
        self.cleanup = None;
        result
    }
}
async fn await_creation(
    task: tokio::task::JoinHandle<Result<OwnedContainer>>,
) -> Result<OwnedContainer> {
    task.await
        .map_err(|e| BLDV_036.caused_by(e))
        .and_then(|r| r)
}
impl Drop for OwnedContainer {
    fn drop(&mut self) {
        if let Some(cleanup) = self.cleanup.take() {
            self.handle.spawn(async move {
                let _ = cleanup.remove().await;
            });
        }
    }
}
