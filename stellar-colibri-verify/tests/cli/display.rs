use super::*;
fn target(bytes: &[u8]) -> VerificationTargetEvidence {
    ResolvedVerificationTarget::from_wasm(bytes, None, "now".into())
        .evidence()
        .clone()
}

#[test]
fn verified_prefers_rebuilt_digest() {
    let mut e = evidence();
    e.facts.target = Some(target(b"1"));
    e.facts.artifact = Some(BuildArtifactCandidate::new("target", b"2".as_slice()).evidence());
    let r = Report::Verified {
        evidence: Box::new(e),
    };
    assert_eq!(
        format_build_verification_result_summary(&r),
        format!("VERIFIED {}", sha256_hex(b"2"))
    );
}

#[test]
fn verified_target_digest_fallback() {
    let mut e = evidence();
    e.facts.target = Some(target(EMPTY));
    let r = Report::Verified {
        evidence: Box::new(e),
    };
    assert_eq!(
        format_build_verification_result_summary(&r),
        format!("VERIFIED {}", sha256_hex(EMPTY))
    );
}

#[test]
fn verified_without_hash() {
    assert_eq!(
        format_build_verification_result_summary(&success()),
        "VERIFIED"
    );
}

#[test]
fn mismatch_includes_both_hashes() {
    let mut e = evidence();
    e.facts.target = Some(target(b"one"));
    e.facts.artifact = Some(BuildArtifactCandidate::new("other", b"two".as_slice()).evidence());
    let r = Report::Mismatch {
        evidence: Box::new(e),
    };
    assert_eq!(
        format_build_verification_result_summary(&r),
        format!(
            "MISMATCH target={} rebuilt={}",
            sha256_hex(b"one"),
            sha256_hex(b"two")
        )
    );
}

#[test]
fn mismatch_without_evidence() {
    assert_eq!(
        format_build_verification_result_summary(&mismatch()),
        "MISMATCH target=unknown rebuilt=unknown"
    );
}

#[test]
fn stellar_asset_has_no_wasm() {
    assert_eq!(
        format_build_verification_result_summary(&na()),
        "NOT_APPLICABLE target is a Stellar Asset Contract"
    );
}

#[test]
fn absent_metadata_with_hash() {
    let r = Report::NotApplicable {
        reason: NotApplicableReason::MissingSep58Metadata,
        target_wasm_hash: Some("digest".into()),
        evidence: Box::new(evidence()),
    };
    assert_eq!(
        format_build_verification_result_summary(&r),
        "NOT_APPLICABLE SEP-58 metadata was not found target=digest"
    );
}

#[test]
fn errors_are_collapsed_to_one_line() {
    let e = BLDV_016
        .error("Bad\nreference  ")
        .with_details("  Missing   \tdigest ");
    assert_eq!(
        format_build_verification_error_summary(&e),
        "ERROR BLDV_016 Bad reference: Missing digest"
    );
}

#[test]
fn no_empty_error_suffix() {
    let e = BLDV_016.error("Bad reference").with_details("  ");
    assert_eq!(
        format_build_verification_error_summary(&e),
        "ERROR BLDV_016 Bad reference"
    );
}

#[test]
fn progress_includes_stage_and_level() {
    let mut e = event(Stage::ResolveSourceArchive);
    e.level = Level::Warning;
    e.message = "  many\nlines".into();
    assert_eq!(
        format_build_verification_progress(&e),
        "WARNING resolve-source-archive WORK many lines"
    );
}

#[test]
fn target_status() {
    assert_eq!(
        format_build_verification_spinner_status(&event(Stage::ResolveVerificationTarget)),
        "Verifying contract build · Resolving verification target…"
    );
}

#[test]
fn metadata_status() {
    assert_eq!(
        format_build_verification_spinner_status(&event(Stage::ParseContractMetadata)),
        "Verifying contract build · Parsing contract metadata…"
    );
}

#[test]
fn recipe_status() {
    assert_eq!(
        format_build_verification_spinner_status(&event(Stage::ValidateBuildRecipe)),
        "Verifying contract build · Validating build recipe…"
    );
}

#[test]
fn archive_status() {
    assert_eq!(
        format_build_verification_spinner_status(&event(Stage::ResolveSourceArchive)),
        "Verifying contract build · Resolving source archive…"
    );
}

#[test]
fn image_status() {
    assert_eq!(
        format_build_verification_spinner_status(&event(Stage::ResolveBuildImage)),
        "Verifying contract build · Resolving build image…"
    );
}

#[test]
fn execution_status() {
    assert_eq!(
        format_build_verification_spinner_status(&event(Stage::ExecuteContractBuild)),
        "Verifying contract build · Rebuilding contract…"
    );
}

#[test]
fn artifact_status() {
    assert_eq!(
        format_build_verification_spinner_status(&event(Stage::SelectBuildArtifact)),
        "Verifying contract build · Selecting build artifact…"
    );
}

#[test]
fn comparison_status() {
    assert_eq!(
        format_build_verification_spinner_status(&event(Stage::CompareContractWasm)),
        "Verifying contract build · Comparing contract Wasm…"
    );
}
