use super::*;
const PREDICATE: &str = "in-toto.io/predicate-type";
#[derive(Default)]
pub(super) struct Attached {
    pub referrers: Vec<ContainerImageReferrer>,
    pub provenance: ContainerImageProvenance,
    pub sbom: ContainerImageSbom,
}
fn insert(values: &mut Vec<String>, value: &str) {
    if !values.iter().any(|v| v == value) {
        values.push(value.into());
    }
}
fn github_sources(value: &Value, sources: &mut Vec<String>) {
    match value {
        Value::String(url) if url.to_ascii_lowercase().starts_with("https://github.com/") => {
            insert(sources, url)
        }
        Value::Array(items) => items.iter().for_each(|v| github_sources(v, sources)),
        Value::Object(map) => map.values().for_each(|v| github_sources(v, sources)),
        _ => (),
    }
}
fn record(statement: Value, hint: &str, state: &mut Attached) {
    let kind = statement["predicateType"].as_str().unwrap_or(hint);
    let lower = kind.to_ascii_lowercase();
    if lower.contains("spdx") || lower.contains("cyclonedx") {
        state.sbom.present = true;
        let format = if lower.contains("spdx") {
            "spdx"
        } else {
            "cyclonedx"
        };
        insert(&mut state.sbom.formats, format);
    } else if lower.contains("provenance") || lower.contains("slsa") {
        let p = &mut state.provenance;
        p.present = true;
        p.parsed = true;
        insert(&mut p.predicate_types, kind);
        if let Some(subjects) = statement["subject"].as_array() {
            for digest in subjects
                .iter()
                .filter_map(|s| s["digest"]["sha256"].as_str())
            {
                insert(&mut p.subject_digests, digest);
            }
        }
        github_sources(&statement["predicate"], &mut p.source_repositories);
    }
}
#[derive(Deserialize)]
struct Index {
    #[serde(default)]
    manifests: Vec<Descriptor>,
}
#[derive(Deserialize)]
struct Layers {
    #[serde(default)]
    layers: Vec<Descriptor>,
}
async fn attestations(
    registry: &mut Registry<'_>,
    state: &mut Attached,
    descriptor: Descriptor,
    remaining: &mut usize,
) -> Result<()> {
    let (Some(digest), Some(media)) = (&descriptor.digest, &descriptor.media_type) else {
        return Ok(());
    };
    if !valid_digest(digest) {
        return Err(BLDV_069.error("Invalid referrer manifest digest"));
    }
    let response = registry
        .request(&format!("manifests/{digest}"), MANIFEST_ACCEPT)
        .await?;
    ensure_status(&response, BLDV_069)?;
    check_digest(&response.bytes, digest, BLDV_091)?;
    let manifest: Layers = decode(&response.bytes, BLDV_070)?;
    for layer in manifest.layers {
        let hint = layer
            .annotations
            .get(PREDICATE)
            .or_else(|| descriptor.annotations.get(PREDICATE))
            .map(String::as_str)
            .unwrap_or_default();
        if hint.is_empty()
            && !layer
                .media_type
                .as_ref()
                .is_some_and(|s| s.contains("in-toto"))
        {
            continue;
        }
        *remaining = remaining
            .checked_sub(1)
            .ok_or_else(|| BLDV_069.error("Too many OCI attestation layers"))?;
        let bytes = blob(registry, &layer, BLDV_069, BLDV_091).await?;
        record(decode(&bytes, BLDV_070)?, hint, state);
    }
    state.referrers.push(ContainerImageReferrer {
        digest: digest.clone(),
        media_type: media.clone(),
        artifact_type: descriptor.artifact_type,
        annotations: descriptor.annotations,
    });
    Ok(())
}
pub(super) async fn resolve(
    registry: &mut Registry<'_>,
    digest: &str,
    max: usize,
) -> Result<Attached> {
    let mut state = Attached::default();
    let response = registry
        .request(&format!("referrers/{digest}"), INDEX_MEDIA_TYPE)
        .await
        .map_err(|e| {
            if e.is(BLDV_105) {
                e
            } else {
                BLDV_069.caused_by(e)
            }
        })?;
    if response.status == 404 {
        return Ok(state);
    }
    ensure_status(&response, BLDV_069)?;
    let index: Index = decode(&response.bytes, BLDV_069)?;
    if index.manifests.len() > max {
        return Err(BLDV_069.error("Too many OCI referrers"));
    }
    let mut remaining = max;
    for descriptor in index.manifests {
        attestations(registry, &mut state, descriptor, &mut remaining).await?;
    }
    Ok(state)
}
