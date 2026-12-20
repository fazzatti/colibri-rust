use super::*;
/// Normalized build command and source requirements for policy evaluation.
#[skip_serializing_none]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContractBuildRecipe {
    /// Fully qualified digest-pinned build image.
    pub image: String,
    /// Ordered command arguments.
    pub arguments: Vec<String>,
    /// Ordered complete build options.
    pub options: Vec<String>,
    /// Metadata to pass back to the builder.
    pub metadata: Vec<ContractMetadataEntry>,
    /// Source location from the target metadata when available.
    pub source_uri: Option<String>,
    /// Required digest of the original archive, optional for caller-supplied recipes.
    pub source_sha256: Option<String>,
}

/// Caller-supplied build instructions independent of the embedded contract metadata.
#[skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OutOfBandBuildRecipe {
    /// Fully qualified image pinned by SHA-256.
    pub image: String,
    /// Optional replacement for the default contract build command.
    pub arguments: Option<Vec<String>>,
    /// Complete long-form CLI flags in order.
    pub options: Option<Vec<String>>,
    /// Additional metadata to pass to the build.
    pub metadata: Option<Vec<ContractMetadataEntry>>,
    /// Optional digest to check against the source bytes.
    pub source_sha256: Option<String>,
}

/// Producer-controlled values are individual argv elements. No shell
/// interpolation, tokenization or sorting is performed.
pub fn create_contract_build_arguments(recipe: &ContractBuildRecipe) -> Vec<String> {
    let mut args: Vec<_> = recipe
        .arguments
        .iter()
        .chain(&recipe.options)
        .cloned()
        .collect();
    for entry in &recipe.metadata {
        args.push("--meta".to_owned());
        args.push(format!("{}={}", entry.key, entry.value));
    }
    args
}

/// Whether any build-related metadata key exists. A partial recipe still requires
/// validation.
pub fn has_sep58_metadata(entries: &[ContractMetadataEntry]) -> bool {
    entries.iter().any(|e| is_recipe(&e.key))
}
fn is_recipe(key: &str) -> bool {
    matches!(
        key,
        "bldimg" | "source_uri" | "source_sha256" | "bldarg" | "bldopt"
    )
}
fn regenerated(key: &str) -> bool {
    matches!(key, "cliver" | "rsver" | "rssdkver")
}
fn invalid(key: &str, reason: &str) -> ColibriError {
    BLDV_006
        .error(format!("Invalid {key}"))
        .with_details(reason)
        .with_data(json!({"key":key}))
}
fn singleton<'a>(entries: &'a [ContractMetadataEntry], key: &str) -> Result<Option<&'a str>> {
    let mut values = entries.iter().filter(|e| e.key == key);
    let value = values.next().map(|e| e.value.as_str());
    if values.next().is_some() {
        return Err(BLDV_005.data(json!({"key":key})));
    }
    Ok(value)
}
fn repeated(entries: &[ContractMetadataEntry], key: &str) -> Vec<String> {
    entries
        .iter()
        .filter(|e| e.key == key)
        .map(|e| e.value.clone())
        .collect()
}
fn argument(value: &str) -> bool {
    !value.is_empty() && !value.contains(['\n', '\r', '\0'])
}
fn option(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("--") else {
        return false;
    };
    let name = match rest.split_once('=') {
        Some((_, value)) if !argument(value) => return false,
        Some((name, _)) => name,
        None => rest,
    };
    name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}
fn uri(value: &str) -> bool {
    let Some((scheme, rest)) = value.split_once(':') else {
        return false;
    };
    scheme
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphabetic)
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
        && !rest.is_empty()
        && !rest.contains(char::is_whitespace)
}
fn default_command() -> Vec<String> {
    vec!["contract".into(), "build".into()]
}
fn validate_scalars(entries: &[ContractMetadataEntry]) -> Result<(&str, Option<&str>, &str)> {
    let image = singleton(entries, "bldimg")?;
    let source = singleton(entries, "source_uri")?;
    let digest = singleton(entries, "source_sha256")?;
    let image = image
        .filter(|s| parse_container_image_reference(s).is_ok())
        .ok_or_else(|| {
            invalid(
                "bldimg",
                "Expected one fully qualified image with a SHA-256 digest",
            )
        })?;
    let digest = digest
        .filter(|s| valid_sha256(s))
        .ok_or_else(|| invalid("source_sha256", "Expected a lowercase SHA-256 digest"))?;
    if source.is_some_and(|s| !uri(s)) {
        return Err(invalid(
            "source_uri",
            "Expected an absolute URI without whitespace",
        ));
    }
    Ok((image, source, digest))
}
/// A contract with no recipe fields is inapplicable. A partial recipe is
/// invalid. Only version metadata regenerated by the toolchain is dropped.
pub fn parse_sep58_recipe(
    entries: &[ContractMetadataEntry],
) -> Result<Option<ContractBuildRecipe>> {
    if !has_sep58_metadata(entries) {
        return Ok(None);
    }
    for e in entries {
        if (is_recipe(&e.key) || regenerated(&e.key)) && !e.value.is_ascii() {
            return Err(invalid(&e.key, "SEP-58 fields must be ASCII"));
        }
    }
    let (image, source, sha) = validate_scalars(entries)?;
    let mut arguments = repeated(entries, "bldarg");
    if arguments.is_empty() {
        arguments = default_command();
    }
    if !arguments.iter().all(|v| argument(v)) {
        return Err(invalid(
            "bldarg",
            "Expected non-empty single-line arguments",
        ));
    }
    let options = repeated(entries, "bldopt");
    if !options.iter().all(|v| option(v)) {
        return Err(invalid(
            "bldopt",
            "Expected one complete long-form flag per entry",
        ));
    }
    Ok(Some(ContractBuildRecipe {
        image: image.into(),
        source_uri: source.map(String::from),
        source_sha256: Some(sha.into()),
        arguments,
        options,
        metadata: entries
            .iter()
            .filter(|e| !regenerated(&e.key))
            .cloned()
            .collect(),
    }))
}

/// Normalize a caller-supplied image, command, flags, metadata and optional source hash.
pub fn parse_out_of_band_recipe(recipe: &OutOfBandBuildRecipe) -> Result<ContractBuildRecipe> {
    if parse_container_image_reference(&recipe.image).is_err() {
        return Err(invalid(
            "image",
            "Expected a fully qualified image with a SHA-256 digest",
        ));
    }
    let arguments = recipe.arguments.clone().unwrap_or_else(default_command);
    if arguments.is_empty() || !arguments.iter().all(|s| argument(s)) {
        return Err(invalid("arguments", "Expected non-empty argument values"));
    }
    let options = recipe.options.clone().unwrap_or_default();
    if !options.iter().all(|s| s.starts_with("--")) {
        return Err(invalid("options", "Use complete long-form flags"));
    }
    if recipe
        .source_sha256
        .as_deref()
        .is_some_and(|v| !valid_sha256(v))
    {
        return Err(invalid(
            "sourceSha256",
            "Expected a lowercase SHA-256 digest",
        ));
    }
    Ok(ContractBuildRecipe {
        image: recipe.image.clone(),
        arguments,
        options,
        source_uri: None,
        metadata: recipe.metadata.clone().unwrap_or_default(),
        source_sha256: recipe.source_sha256.clone(),
    })
}
