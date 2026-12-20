use super::*;
use ParsedBuildVerificationFlags as Flags;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use stellar_colibri::{NetworkConfig, ledger::keys, xdr::Hash};
fn external(flags: &Flags) -> Result<VerificationTarget> {
    let owner = flags.value("external-ref-owner");
    let tag = flags.value("external-ref-tag");
    let base64 = flags.value("external-ref-tag-base64");
    let (id, bytes) = match (owner, tag, base64) {
        (Some(id), Some(text), None) => (id, text.as_bytes().to_vec()),
        (Some(id), None, Some(raw)) => (
            id,
            STANDARD.decode(raw).map_err(|e| {
                BLDV_135
                    .error("Expected a Base64 executable tag")
                    .with_cause(e)
            })?,
        ),
        _ => return Err(BLDV_134.error("Provide --external-ref-owner and one text or Base64 tag")),
    };
    keys::external_reference(id, &bytes)
        .map(VerificationTarget::external)
        .map_err(|e| {
            BLDV_134
                .error("Invalid executable owner or tag")
                .with_cause(e)
        })
}
/// Resolve a single CLI target and read local Wasm bytes through the supplied I/O
/// adapter.
pub async fn verification_target_from_flags(
    flags: &Flags,
    io: &dyn BuildVerificationCliIo,
) -> Result<VerificationTarget> {
    let linked = [
        "external-ref-owner",
        "external-ref-tag",
        "external-ref-tag-base64",
    ]
    .iter()
    .any(|f| flags.has(f));
    match (
        flags.value("contract-id"),
        flags.value("wasm-hash"),
        flags.value("wasm"),
        linked,
    ) {
        (Some(id), None, None, false) => id
            .parse()
            .map(VerificationTarget::contract)
            .map_err(|e| BLDV_113.error("Expected a valid contract ID").with_cause(e)),
        (None, Some(hash), None, false) => {
            let mut digest = [0; 32];
            hex::decode_to_slice(hash, &mut digest).map_err(|e| {
                BLDV_113
                    .error("Expected a 64-digit hexadecimal Wasm hash")
                    .with_cause(e)
            })?;
            Ok(VerificationTarget::hash(Hash(digest)))
        }
        (None, None, Some(path), false) => io
            .read(Path::new(path))
            .await
            .map(|wasm| VerificationTarget::Wasm {
                wasm,
                label: Some(path.into()),
            })
            .map_err(|e| {
                BLDV_114
                    .error(format!("Cannot read target Wasm at {path}"))
                    .with_cause(e)
            }),
        (None, None, None, true) => external(flags),
        _ => Err(BLDV_113.error("Select exactly one verification target")),
    }
}
/// Select a named network or custom RPC configuration if provided.
pub fn verification_network_from_flags(flags: &Flags) -> Result<Option<VerificationNetwork>> {
    match (
        flags.value("network"),
        flags.value("rpc-url"),
        flags.value("network-passphrase"),
    ) {
        (Some(preset), None, None) => preset_network(preset).map(|v| Some(v.into())),
        (Some(_), _, _) => {
            Err(BLDV_115.error("Choose either a preset or a custom RPC and passphrase"))
        }
        (None, Some(url), Some(phrase)) => Ok(Some(VerificationNetwork::RpcUrl {
            rpc_url: url.into(),
            network_passphrase: phrase.into(),
            allow_http: flags.has("allow-http"),
        })),
        (None, None, None) if flags.has("allow-http") => {
            Err(BLDV_118.error("--allow-http requires a custom RPC"))
        }
        (None, None, None) => Ok(None),
        _ => Err(BLDV_117.error("Provide --rpc-url and --network-passphrase together")),
    }
}
fn preset_network(value: &str) -> Result<NetworkConfig> {
    match value {
        "mainnet" => Ok(NetworkConfig::mainnet()),
        "testnet" => Ok(NetworkConfig::testnet()),
        "futurenet" => Ok(NetworkConfig::futurenet()),
        _ => Err(BLDV_116.error("Choose mainnet, testnet or futurenet")),
    }
}
const GITHUB: &[&str] = &[
    "github-owner",
    "github-repository",
    "github-revision",
    "github-release-tag",
    "github-release-asset",
    "github-format",
];
fn github_source(flags: &Flags) -> Result<VerificationSource> {
    let (Some(owner), Some(repo)) = (
        flags.value("github-owner"),
        flags.value("github-repository"),
    ) else {
        return Err(BLDV_120.error("Supply both GitHub owner and repository"));
    };
    match (
        flags.value("github-revision"),
        flags.value("github-release-tag"),
        flags.value("github-release-asset"),
        flags.value("github-format"),
    ) {
        (Some(revision), None, None, format) => {
            let kind = match format {
                None | Some("tar.gz") => GitHubArchiveFormat::TarGzip,
                Some("zip") => GitHubArchiveFormat::Zip,
                _ => return Err(BLDV_122.error("GitHub archive format must be tar.gz or zip")),
            };
            Ok(VerificationSource::GithubArchive {
                owner: owner.into(),
                repository: repo.into(),
                revision: revision.into(),
                format: Some(kind),
            })
        }
        (Some(_), _, _, _) => Err(BLDV_121.error("Choose a Git revision or release asset")),
        (None, Some(tag), Some(asset), None) => Ok(VerificationSource::GithubReleaseAsset {
            owner: owner.into(),
            repository: repo.into(),
            tag: tag.into(),
            asset: asset.into(),
        }),
        _ => Err(BLDV_123.error("Supply a release tag and asset together without --github-format")),
    }
}
/// Resolve at most one local, HTTP or GitHub source.
pub fn verification_source_from_flags(flags: &Flags) -> Result<Option<VerificationSource>> {
    let github = GITHUB.iter().any(|f| flags.has(f));
    match (flags.value("source"), flags.value("source-url"), github) {
        (None, None, false) => Ok(None),
        (Some(path), None, false) => Ok(Some(VerificationSource::path(path))),
        (None, Some(url), false) => Ok(Some(VerificationSource::url(url))),
        (None, None, true) => github_source(flags).map(Some),
        _ => Err(BLDV_119.error("Choose at most one source path, URL or GitHub source")),
    }
}
/// Read the named GitHub credential only for an explicit GitHub source.
pub fn verification_github_token_from_flags(
    flags: &Flags,
    io: &dyn BuildVerificationCliIo,
) -> Result<Option<Zeroizing<String>>> {
    let Some(name) = flags.value("github-token-env") else {
        return Ok(None);
    };
    if ![
        "github-revision",
        "github-release-tag",
        "github-release-asset",
    ]
    .iter()
    .any(|f| flags.has(f))
    {
        return Err(BLDV_129.error("Provide a GitHub source to use --github-token-env"));
    }
    let value = io.env(name).map_err(|e| {
        BLDV_127
            .error(format!("Unable to read environment variable {name}"))
            .with_cause(e)
    })?;
    value
        .map(Zeroizing::new)
        .filter(|t| !t.trim().is_empty())
        .map(Some)
        .ok_or_else(|| BLDV_128.error(format!("Environment variable {name} is missing or empty")))
}
/// Assemble a strict SEP-58 input or parse an explicit recipe paired with its source.
pub async fn verification_input_from_flags(
    flags: &Flags,
    io: &dyn BuildVerificationCliIo,
) -> Result<ContractBuildVerificationInput> {
    let target = verification_target_from_flags(flags, io).await?;
    let source = verification_source_from_flags(flags)?;
    let Some(path) = flags.value("recipe") else {
        return Ok(ContractBuildVerificationInput::StrictSep58 { target, source });
    };
    let source =
        source.ok_or_else(|| BLDV_124.error("Using --recipe requires an explicit source"))?;
    let data = io.read(Path::new(path)).await.map_err(|e| {
        BLDV_125
            .error(format!("Unable to read recipe at {path}"))
            .with_cause(e)
    })?;
    serde_json::from_slice(&data)
        .map(|recipe| ContractBuildVerificationInput::out_of_band(target, source, recipe))
        .map_err(|e| {
            BLDV_126
                .error(format!("Invalid JSON build recipe at {path}"))
                .with_cause(e)
        })
}
