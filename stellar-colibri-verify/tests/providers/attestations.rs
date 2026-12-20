use super::{image::*, *};
const ATTEST: &str = "application/vnd.in-toto+json";
fn descriptor(response: &SourceHttpResponse) -> Value {
    json!({"mediaType":MEDIA,"digest":digest(&response.bytes)})
}
fn layer(response: &SourceHttpResponse) -> Value {
    json!({"mediaType":ATTEST,"digest":digest(&response.bytes)})
}
fn index(response: &SourceHttpResponse) -> SourceHttpResponse {
    json_response(json!({"manifests":[descriptor(response)]}))
}
fn layers(items: Vec<Value>) -> SourceHttpResponse {
    json_response(json!({"layers":items}))
}
fn attached(raw: &[u8]) -> SourceHttpResponse {
    layers(vec![layer(&ok(raw))])
}

#[tokio::test]
async fn parses_provenance_and_bill_of_materials_without_claiming_verification() {
    let proof = json_response(json!({
        "predicateType":"https://slsa.dev/provenance/v1",
        "subject":[null,{},{"digest":{"sha256":sha256_hex(&manifest().bytes)}}],
        "predicate":{"urls":["https://github.com/stellar/stellar-cli-docker",{"value":"https://github.com/stellar/stellar-cli-docker"},"ignored",9]}
    }));
    let sbom = json_response(json!({"predicateType":"https://spdx.dev/Document"}));
    let other = json_response(json!({"predicateType":"other"}));
    let doc = layers(vec![
        layer(&proof),
        layer(&sbom),
        layer(&other),
        json!({"mediaType":"ignored"}),
    ]);
    let queue = Queue::new([manifest(), config(), index(&doc), doc, proof, sbom, other]);
    let result = resolver(&queue).resolve(&image()).await.unwrap();
    assert_eq!(result.referrers.len(), 1);
    assert!(result.provenance.present);
    assert!(result.provenance.parsed);
    assert_eq!(
        result.provenance.predicate_types,
        ["https://slsa.dev/provenance/v1"]
    );
    assert_eq!(
        result.provenance.subject_digests,
        [sha256_hex(&manifest().bytes)]
    );
    assert_eq!(
        result.provenance.source_repositories,
        ["https://github.com/stellar/stellar-cli-docker"]
    );
    assert!(result.sbom.present);
    assert_eq!(result.sbom.formats, ["spdx"]);
    assert!(!result.provenance.signature_verified);
    assert_eq!(queue.len(), 7);
}

#[tokio::test]
async fn uses_referrer_annotation_for_provenance_when_statement_omits_type() {
    let proof = json_response(json!({"predicate":{}}));
    let doc = layers(vec![json!({"digest":digest(&proof.bytes)})]);
    let mut item = descriptor(&doc);
    item["annotations"] = json!({"in-toto.io/predicate-type":"SLSA"});
    item["artifactType"] = json!("build");
    let refs = json_response(json!({"manifests":[item]}));
    let queue = Queue::new([manifest(), config(), refs, doc, proof]);
    let result = resolver(&queue).resolve(&image()).await.unwrap();
    assert_eq!(result.referrers[0].artifact_type.as_deref(), Some("build"));
    assert_eq!(result.provenance.predicate_types, ["SLSA"]);
    assert!(result.provenance.subject_digests.is_empty());
}

#[tokio::test]
async fn layer_hint_detects_cyclonedx_without_in_toto_media_type() {
    let doc = layers(vec![
        json!({"digest":digest(b"{}"),"annotations":{"in-toto.io/predicate-type":"CycloneDX"}}),
    ]);
    let queue = Queue::new([manifest(), config(), index(&doc), doc, ok(b"{}")]);
    let result = resolver(&queue).resolve(&image()).await.unwrap();
    assert_eq!(result.sbom.formats, ["cyclonedx"]);
}

#[tokio::test]
async fn empty_referrers_index_yields_absent_evidence() {
    let result = resolver(&Queue::new([manifest(), config(), ok(b"{}")]))
        .resolve(&image())
        .await
        .unwrap();
    assert!(result.referrers.is_empty());
    assert!(!result.provenance.present);
}

#[tokio::test]
async fn skips_incomplete_descriptors() {
    let refs = json_response(json!({"manifests":[{},{"digest":"empty"}]}));
    let result = resolver(&Queue::new([manifest(), config(), refs]))
        .resolve(&image())
        .await
        .unwrap();
    assert!(result.referrers.is_empty());
}

#[tokio::test]
async fn empty_referrer_manifest_records_only_descriptor() {
    let doc = ok(b"{}");
    let result = resolver(&Queue::new([manifest(), config(), index(&doc), doc]))
        .resolve(&image())
        .await
        .unwrap();
    assert_eq!(result.referrers.len(), 1);
    assert!(!result.provenance.parsed);
    assert!(!result.sbom.present);
}

#[tokio::test]
async fn exhausted_referrers_transport_reports_index_failure() {
    let queue = Queue::new([manifest(), config()]);
    queue.fail(BLDV_009.failure());
    queue.fail(BLDV_009.failure());
    queue.fail(BLDV_009.failure());
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_069));
}

#[tokio::test]
async fn invalid_referrers_http_status() {
    let err = resolver(&Queue::new([manifest(), config(), response(500, &[], b"")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_069));
}

#[tokio::test]
async fn malformed_referrers_index() {
    let err = resolver(&Queue::new([manifest(), config(), ok(b"!")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_069));
}

#[tokio::test]
async fn too_many_referrers() {
    let queue = Queue::new([manifest(), config(), index(&ok(b"{}"))]);
    let mut r = resolver(&queue);
    r.max_referrers = 0;
    let err = r.resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_069));
    assert_eq!(queue.len(), 3);
}

#[tokio::test]
async fn counts_attestation_layers_independently_from_manifests() {
    let doc = layers(vec![layer(&ok(b"{}")), layer(&ok(b"{}"))]);
    let queue = Queue::new([manifest(), config(), index(&doc), doc, ok(b"{}")]);
    let mut r = resolver(&queue);
    r.max_referrers = 1;
    assert!(r.resolve(&image()).await.unwrap_err().is(BLDV_069));
    assert_eq!(queue.len(), 5);
}

#[tokio::test]
async fn invalid_referrer_digest_is_never_used_as_path() {
    let refs = json_response(json!({"manifests":[{"mediaType":MEDIA,"digest":"invalid"}]}));
    let err = resolver(&Queue::new([manifest(), config(), refs]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_069));
}

#[tokio::test]
async fn failed_referrer_manifest_status() {
    let queue = Queue::new([
        manifest(),
        config(),
        index(&ok(b"{}")),
        response(400, &[], b""),
    ]);
    assert!(
        resolver(&queue)
            .resolve(&image())
            .await
            .unwrap_err()
            .is(BLDV_069)
    );
}

#[tokio::test]
async fn failed_referrer_manifest_request() {
    let queue = Queue::new([
        manifest(),
        config(),
        index(&ok(b"{}")),
        redirect("http://127.0.0.1/"),
    ]);
    assert!(
        resolver(&queue)
            .resolve(&image())
            .await
            .unwrap_err()
            .is(BLDV_105)
    );
}

#[tokio::test]
async fn detects_referrer_digest_change() {
    let queue = Queue::new([manifest(), config(), index(&ok(b"{}")), ok(b"changed")]);
    assert!(
        resolver(&queue)
            .resolve(&image())
            .await
            .unwrap_err()
            .is(BLDV_091)
    );
}

#[tokio::test]
async fn malformed_referrer_manifest() {
    let doc = ok(b"invalid");
    let queue = Queue::new([manifest(), config(), index(&doc), doc]);
    assert!(
        resolver(&queue)
            .resolve(&image())
            .await
            .unwrap_err()
            .is(BLDV_070)
    );
}

#[tokio::test]
async fn layer_requires_valid_digest() {
    let doc = layers(vec![json!({"mediaType":ATTEST})]);
    let queue = Queue::new([manifest(), config(), index(&doc), doc]);
    assert!(
        resolver(&queue)
            .resolve(&image())
            .await
            .unwrap_err()
            .is(BLDV_069)
    );
}

#[tokio::test]
async fn layer_http_failure() {
    let doc = attached(b"{}");
    let queue = Queue::new([manifest(), config(), index(&doc), doc, no_refs()]);
    assert!(
        resolver(&queue)
            .resolve(&image())
            .await
            .unwrap_err()
            .is(BLDV_069)
    );
}

#[tokio::test]
async fn layer_digest_mismatch() {
    let doc = attached(b"{}");
    let queue = Queue::new([manifest(), config(), index(&doc), doc, ok(b"changed")]);
    assert!(
        resolver(&queue)
            .resolve(&image())
            .await
            .unwrap_err()
            .is(BLDV_091)
    );
}

#[tokio::test]
async fn layer_with_malformed_statement() {
    let doc = attached(b"missing");
    let queue = Queue::new([manifest(), config(), index(&doc), doc, ok(b"missing")]);
    assert!(
        resolver(&queue)
            .resolve(&image())
            .await
            .unwrap_err()
            .is(BLDV_070)
    );
}
