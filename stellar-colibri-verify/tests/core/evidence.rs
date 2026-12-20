use super::*;
fn event() -> VerificationLogEvent {
    VerificationLogEvent {
        timestamp: "2026-01-01T00:00:00Z".into(),
        stage: BuildVerificationStage::ResolveVerificationTarget,
        level: Level::Info,
        code: "BLDV_TARGET_RESOLVED".into(),
        message: "Resolved".into(),
        data: None,
    }
}

#[test]
fn immutable_seed() {
    let seed = evidence();
    let patch = VerificationEvidencePatch {
        recipe_provenance: Some(RecipeProvenance::OnChainSep58Metadata),
        ..Default::default()
    };
    let updated = accumulate_verification_evidence(&seed, patch);
    assert!(seed.recipe_provenance.is_none());
    assert_eq!(
        updated.recipe_provenance,
        Some(RecipeProvenance::OnChainSep58Metadata)
    );
    assert_eq!(seed.package, updated.package);
}

#[test]
fn additional_patches_preserve_prior_facts() {
    let first = accumulate_verification_evidence(
        &evidence(),
        VerificationEvidencePatch {
            comparison: Some(WasmComparison {
                equal: true,
                target_length: 3,
                rebuilt_length: 3,
            }),
            ..Default::default()
        },
    );
    let second = accumulate_verification_evidence(
        &first,
        VerificationEvidencePatch {
            artifact: Some(VerificationArtifactEvidence {
                path: "a.wasm".into(),
                size: 3,
                sha256: sha256_hex(b"abc"),
            }),
            ..Default::default()
        },
    );
    assert_eq!(second.comparison, first.comparison);
    assert!(first.artifact.is_none());
    assert_eq!(second.artifact.as_ref().unwrap().size, 3);
}

#[test]
fn finalize_exact_logs() {
    let seed = evidence();
    let next = finalize_verification_evidence(&seed, &[event()]);
    assert_eq!(next.logs, [event()]);
    assert!(seed.logs.is_empty());
    assert_eq!(
        json!(next)["logs"][0]["stage"],
        "resolve-verification-target"
    );
}

#[test]
fn retained_environment_names() {
    let mut details = official();
    details.environment = args(&["RUSTUP_TOOLCHAIN=1.95.0", "=hidden", "KEY=token", "NAME"]);
    let evidence = image_details_for_evidence(&details);
    assert_eq!(
        evidence.environment_variable_names,
        ["RUSTUP_TOOLCHAIN", "<unnamed>", "KEY", "NAME"]
    );
    assert!(evidence.image.environment.is_empty());
    assert!(json!(evidence).get("environment").is_none());
    assert!(!format!("{details:?}").contains("hidden"));
}

#[test]
fn active_state() {
    let state = VerificationState::Active {
        value: (),
        evidence: Box::new(evidence()),
    };
    assert!(!is_complete_verification_state(&state));
    assert_eq!(state.evidence(), &evidence());
}

#[test]
fn inapplicable_state() {
    let result = ContractBuildVerificationResult::NotApplicable {
        reason: NotApplicableReason::MissingSep58Metadata,
        target_wasm_hash: Some(sha256_hex(WASM)),
        evidence: Box::new(evidence()),
    };
    assert_eq!(result.status(), VerificationStatus::NotApplicable);
    let state: VerificationState<()> = VerificationState::Complete(result);
    assert!(is_complete_verification_state(&state));
    assert_eq!(state.evidence(), &evidence());
}

#[test]
fn successful_outcome() {
    let result = ContractBuildVerificationResult::Verified {
        evidence: Box::new(evidence()),
    };
    assert_eq!(result.status(), VerificationStatus::Verified);
    assert_eq!(result.evidence(), &evidence());
}

#[test]
fn mismatch_outcome() {
    let result = ContractBuildVerificationResult::Mismatch {
        evidence: Box::new(evidence()),
    };
    assert_eq!(result.status(), VerificationStatus::Mismatch);
    assert_eq!(result.evidence(), &evidence());
}

#[test]
fn manifest_version() {
    assert_eq!(evidence().package.name, "stellar-colibri-verify");
    assert_eq!(evidence().package.version, env!("CARGO_PKG_VERSION"));
}

#[test]
fn deterministic_core_without_io_adapters() {
    let mut pending = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/core")];
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            pending.extend(std::fs::read_dir(path).unwrap().map(|e| e.unwrap().path()));
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for forbidden in [
            "std::fs",
            "std::process",
            "tokio::",
            "reqwest::",
            "crate::providers",
            "crate::runners",
            "crate::cli",
            "crate::verifier",
            "stellar_colibri::rpc",
            "convee::",
        ] {
            assert!(
                !text.contains(forbidden),
                "{} imports {forbidden}",
                path.display()
            );
        }
    }
}

#[test]
fn default_error_source() {
    assert_eq!(BLDV_000.failure().source, "@colibri/build-verification");
    assert_eq!(BLDV_000.failure().domain, "verifiers");
}

#[test]
fn complete_error_catalog() {
    let errors = verification_error_codes().collect::<Vec<_>>();
    assert_eq!(errors.len(), 138);
    let ids: std::collections::BTreeSet<_> = errors.iter().map(|code| code.code).collect();
    assert_eq!(ids.len(), errors.len());
    assert_eq!(ErrorCode::lookup("BLDV_138"), Some(BLDV_138));
}

#[test]
fn preserves_data_and_cause() {
    use std::error::Error;
    let base = BLDV_078
        .data(json!({"field":"custom"}))
        .with_cause(std::io::Error::other("parser"));
    let enriched = attach_build_verification_error_context(
        base,
        Some(&input()),
        Some(&evidence()),
        Some(&[event()]),
    );
    assert_eq!(enriched.source().unwrap().to_string(), "parser");
    let data = enriched.data().unwrap();
    assert_eq!(data["field"], "custom");
    assert_eq!(data["logs"], json!([event()]));
    assert_eq!(data["evidence"], json!(evidence()));
    assert_eq!(data["input"], input().redacted());
}

#[test]
fn optional_context() {
    let e = attach_build_verification_error_context(BLDV_016.failure(), None, None, None);
    assert_eq!(e.data(), Some(&json!({})));
}

#[test]
fn positive_defaults() {
    let limits = BuildVerificationLimits::default();
    limits.validate().unwrap();
    assert_eq!(limits.memory_bytes, 4 * 1024 * 1024 * 1024);
}

#[test]
fn reject_unbounded_sources() {
    let limits = BuildVerificationLimits {
        max_files: 0,
        ..Default::default()
    };
    assert!(limits.validate().unwrap_err().is(BLDV_000));
}

#[test]
fn reject_unbounded_container() {
    let limits = BuildVerificationLimits {
        memory_bytes: 0,
        ..Default::default()
    };
    assert!(limits.validate().unwrap_err().is(BLDV_000));
}
