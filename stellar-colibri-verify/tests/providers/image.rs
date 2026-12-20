use super::*;
pub(super) const MEDIA: &str = "application/vnd.oci.image.manifest.v1+json";
pub(super) const INDEX: &str = "application/vnd.oci.image.index.v1+json";
const AUTH: &str = r#"Bearer realm="https://auth.example.org/token",service="registry.example.org",scope="repository:org/image:pull""#;
pub(super) fn digest(bytes: &[u8]) -> String {
    format!("sha256:{}", sha256_hex(bytes))
}
pub(super) fn reference(bytes: &[u8]) -> String {
    format!("docker.io/org/image@{}", digest(bytes))
}
pub(super) fn config() -> SourceHttpResponse {
    json_response(json!({
        "architecture":"amd64","os":"linux","config":{
            "Entrypoint":["stellar"],"WorkingDir":"/source","Env":["X=private","RUSTUP_TOOLCHAIN=1.95.0"],"User":"123:456"
        }
    }))
}
pub(super) fn manifest() -> SourceHttpResponse {
    json_response(
        json!({"mediaType":MEDIA,"config":{"digest":digest(&config().bytes),"mediaType":"application/vnd.oci.image.config.v1+json"}}),
    )
}
pub(super) fn image() -> String {
    reference(&manifest().bytes)
}
pub(super) fn resolver(queue: &Arc<Queue>) -> OciContainerImageResolver {
    OciContainerImageResolver {
        client: queue.client(),
        ..Default::default()
    }
}
pub(super) fn no_refs() -> SourceHttpResponse {
    response(404, &[], b"")
}
fn challenge(header: &str) -> SourceHttpResponse {
    response(401, &[("www-authenticate", header)], b"")
}
fn failure() -> ColibriError {
    BLDV_009.error("connection failed")
}

#[tokio::test]
async fn captures_exact_manifest_config_and_missing_referrers() {
    let queue = Queue::new([manifest(), config(), no_refs()]);
    let details = resolve_container_image(&image(), &resolver(&queue))
        .await
        .unwrap();
    assert_eq!(details.reference, image());
    assert_eq!(details.manifest_digest, digest(&manifest().bytes));
    assert_eq!(details.manifest_media_type, MEDIA);
    assert_eq!(details.config_digest, Some(digest(&config().bytes)));
    assert!(!details.resolved_through_index);
    assert_eq!(details.architecture.as_deref(), Some("amd64"));
    assert_eq!(details.os.as_deref(), Some("linux"));
    assert_eq!(
        details.entrypoint.as_deref(),
        Some(["stellar".to_owned()].as_slice())
    );
    assert_eq!(details.working_directory.as_deref(), Some("/source"));
    assert_eq!(details.user.as_deref(), Some("123:456"));
    assert_eq!(details.rustup_toolchain.as_deref(), Some("1.95.0"));
    assert_eq!(details.environment[0], "X=private");
    assert!(!format!("{details:?}").contains("private"));
    assert!(!details.provenance.present);
    assert!(!details.provenance.signature_verified);
    assert!(!details.sbom.present);
    assert_eq!(queue.call(0).url.host_str(), Some("registry-1.docker.io"));
    assert_eq!(
        queue.call(1).headers["accept"],
        "application/vnd.oci.image.config.v1+json"
    );
}

#[tokio::test]
async fn registry_localhost_uses_explicit_http_and_manifest_header() {
    let m = json_response(json!({"config":{"digest":digest(b"{}")}}));
    let id = reference(&m.bytes).replace("docker.io", "localhost:5500");
    let queue = Queue::new([
        response(
            200,
            &[(
                "content-type",
                "application/vnd.oci.image.manifest.v1+json; charset=utf-8",
            )],
            &m.bytes,
        ),
        ok(b"{}"),
        no_refs(),
    ]);
    let mut r = resolver(&queue);
    r.client.policy = Arc::new(DefaultSourceRetrievalPolicy {
        allow_http: true,
        ..Default::default()
    });
    let details = r.resolve(&id).await.unwrap();
    assert_eq!(
        queue.call(0).url.origin().ascii_serialization(),
        "http://localhost:5500"
    );
    assert_eq!(details.manifest_media_type, MEDIA);
    assert!(details.environment.is_empty());
    assert!(details.entrypoint.is_none());
    assert_eq!(queue.call(1).headers["accept"], "application/octet-stream");
}

#[tokio::test]
async fn remote_registries_use_https_without_media_type() {
    let m = json_response(json!({"config":{"digest":digest(b"{}")}}));
    let id = reference(&m.bytes).replace("docker.io", "registry.example.org:8443");
    let queue = Queue::new([m, ok(b"{}"), no_refs()]);
    let result = resolver(&queue).resolve(&id).await.unwrap();
    assert!(result.manifest_media_type.is_empty());
    assert_eq!(
        queue.call(0).url.origin().ascii_serialization(),
        "https://registry.example.org:8443"
    );
}

#[tokio::test]
async fn authenticates_once_reuses_bearer_and_supplies_scope() {
    let queue = Queue::new([
        challenge(AUTH),
        json_response(json!({"token":"fixture"})),
        manifest(),
        config(),
        no_refs(),
    ]);
    let result = resolver(&queue).resolve(&image()).await.unwrap();
    assert_eq!(result.manifest_media_type, MEDIA);
    assert_eq!(queue.len(), 5);
    assert_eq!(
        queue.call(1).url.as_str(),
        "https://auth.example.org/token?service=registry.example.org&scope=repository%3Aorg%2Fimage%3Apull"
    );
    assert_eq!(queue.call(1).max_bytes, 1024 * 1024);
    assert!(!queue.call(1).headers.contains_key("authorization"));
    assert_eq!(queue.call(2).headers["authorization"], "Bearer fixture");
    assert_eq!(queue.call(3).headers["authorization"], "Bearer fixture");
    assert_eq!(queue.call(4).headers["authorization"], "Bearer fixture");
}

#[tokio::test]
async fn accepts_access_token_response_and_preserves_other_query_fields() {
    let auth =
        r#"Bearer realm="https://auth.example.org/token?other=1&scope=ignored", scope="one,two""#;
    let queue = Queue::new([
        challenge(auth),
        json_response(json!({"access_token":"fixture"})),
        manifest(),
        config(),
        no_refs(),
    ]);
    resolver(&queue).resolve(&image()).await.unwrap();
    assert_eq!(queue.call(1).url.query(), Some("other=1&scope=one%2Ctwo"));
    assert_eq!(queue.call(2).headers["authorization"], "Bearer fixture");
}

#[tokio::test]
async fn does_not_exchange_token_twice_for_same_resolution() {
    let queue = Queue::new([
        challenge(AUTH),
        json_response(json!({"token":"fixture"})),
        manifest(),
        challenge(AUTH),
    ]);
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_068));
    assert_eq!(queue.len(), 4);
}

#[tokio::test]
async fn retries_transient_transport_errors_then_recovers() {
    let queue = Queue::new([]);
    queue.fail(failure());
    queue.fail(failure());
    queue
        .responses
        .lock()
        .unwrap()
        .extend([Ok(manifest()), Ok(config()), Ok(no_refs())]);
    let image = resolver(&queue).resolve(&image()).await.unwrap();
    assert_eq!(image.manifest_media_type, MEDIA);
    assert_eq!(queue.len(), 5);
    assert_eq!(queue.call(0).url, queue.call(2).url);
}

#[tokio::test]
async fn stops_after_three_transport_failures() {
    let queue = Queue::new([]);
    queue.fail(failure());
    queue.fail(failure());
    queue.fail(failure());
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_018));
    assert_eq!(queue.len(), 3);
}

#[tokio::test]
async fn invalid_reference_fails_before_network() {
    let queue = Queue::new([]);
    let err = resolver(&queue)
        .resolve("docker.io/stellar/stellar-cli:latest")
        .await
        .unwrap_err();
    assert!(err.is(BLDV_016));
    assert_eq!(queue.len(), 0);
}

#[tokio::test]
async fn manifest_http_status_preserved() {
    let queue = Queue::new([response(503, &[], b"")]);
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_018));
    assert_eq!(err.data().unwrap()["status"], 503);
}

#[tokio::test]
async fn malformed_manifest_fails_decoding_first() {
    let queue = Queue::new([ok(b"!")]);
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_018));
}

#[tokio::test]
async fn other_manifest_digest_is_not_the_requested_build() {
    let queue = Queue::new([ok(b"{}")]);
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_089));
    assert_eq!(err.data().unwrap()["actual"], digest(b"{}"));
}

#[tokio::test]
async fn rejects_multi_arch_index() {
    let index = json_response(json!({"mediaType":INDEX,"manifests":[]}));
    let id = reference(&index.bytes);
    let err = resolver(&Queue::new([index]))
        .resolve(&id)
        .await
        .unwrap_err();
    assert!(err.is(BLDV_019));
}

#[tokio::test]
async fn rejects_docker_manifest_list() {
    let index = json_response(
        json!({"mediaType":"application/vnd.docker.distribution.manifest.list.v2+json"}),
    );
    let id = reference(&index.bytes);
    assert!(
        resolver(&Queue::new([index]))
            .resolve(&id)
            .await
            .unwrap_err()
            .is(BLDV_019)
    );
}

#[tokio::test]
async fn caps_manifest_before_parsing() {
    let queue = Queue::new([manifest(), manifest(), manifest()]);
    let mut r = resolver(&queue);
    r.max_metadata_bytes = 1;
    let err = r.resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_018));
    assert_eq!(queue.len(), 3);
}

#[tokio::test]
async fn requires_config_descriptor() {
    let queue = Queue::new([ok(b"{}")]);
    let err = resolver(&queue)
        .resolve(&reference(b"{}"))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_068));
}

#[tokio::test]
async fn requires_valid_config_digest() {
    let m = json_response(json!({"config":{"digest":"sha256:1"}}));
    let id = reference(&m.bytes);
    let err = resolver(&Queue::new([m])).resolve(&id).await.unwrap_err();
    assert!(err.is(BLDV_068));
}

#[tokio::test]
async fn config_transport_error_is_scoped_to_config() {
    let queue = Queue::new([manifest()]);
    queue.fail(failure());
    queue.fail(failure());
    queue.fail(failure());
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_068));
    assert_eq!(queue.len(), 4);
}

#[tokio::test]
async fn missing_config_does_not_report_a_manifest_failure() {
    let err = resolver(&Queue::new([manifest(), response(404, &[], b"")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_068));
}

#[tokio::test]
async fn detects_config_digest_mismatch() {
    let err = resolver(&Queue::new([manifest(), ok(b"{}")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_090));
}

#[tokio::test]
async fn malformed_matching_config() {
    let m = json_response(json!({"config":{"digest":digest(b"[")}}));
    let id = reference(&m.bytes);
    let err = resolver(&Queue::new([m, ok(b"[")]))
        .resolve(&id)
        .await
        .unwrap_err();
    assert!(err.is(BLDV_068));
}

#[tokio::test]
async fn missing_challenge() {
    let err = resolver(&Queue::new([response(401, &[], b"")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_104));
}

#[tokio::test]
async fn unsupported_challenge_scheme() {
    let err = resolver(&Queue::new([challenge("Basic")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_104));
}

#[tokio::test]
async fn missing_realm() {
    let err = resolver(&Queue::new([challenge(r#"Bearer scope="x""#)]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_104));
}

#[tokio::test]
async fn invalid_realm_url() {
    let err = resolver(&Queue::new([challenge(r#"Bearer realm="invalid""#)]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_104));
}

#[tokio::test]
async fn empty_parameters() {
    let err = resolver(&Queue::new([challenge("Bearer ")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_104));
}

#[tokio::test]
async fn rejects_unquoted_challenge_field() {
    let err = resolver(&Queue::new([challenge("Bearer realm=value")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_104));
}

#[tokio::test]
async fn rejects_unterminated_field() {
    let err = resolver(&Queue::new([challenge("Bearer realm=\"a")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_104));
}

#[tokio::test]
async fn rejects_duplicate_challenge_fields() {
    let err = resolver(&Queue::new([challenge(r#"Bearer realm="a",realm="b""#)]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_104));
}

#[tokio::test]
async fn rejects_field_without_separator() {
    let err = resolver(&Queue::new([challenge(r#"Bearer realm="a"scope="b""#)]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_104));
}

#[tokio::test]
async fn failed_authentication_http_status() {
    let err = resolver(&Queue::new([challenge(AUTH), response(403, &[], b"")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_018));
    assert_eq!(err.data().unwrap()["status"], 403);
}

#[tokio::test]
async fn malformed_token_response() {
    let err = resolver(&Queue::new([challenge(AUTH), ok(b"malformed")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_018));
}

#[tokio::test]
async fn missing_token_in_exchange() {
    let err = resolver(&Queue::new([challenge(AUTH), ok(b"{}")]))
        .resolve(&image())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_018));
}

#[tokio::test]
async fn no_further_exchange_after_invalid_bearer() {
    let queue = Queue::new([
        challenge(AUTH),
        json_response(json!({"token":"invalid"})),
        challenge(AUTH),
    ]);
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_018));
    assert_eq!(queue.len(), 3);
}

#[tokio::test]
async fn registry_redirect_must_pass_policy() {
    let queue = Queue::new([redirect("http://127.0.0.1/")]);
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_105));
    assert_eq!(queue.len(), 1);
}

#[tokio::test]
async fn registry_token_origin_requires_approval() {
    let queue = Queue::new([challenge(r#"Bearer realm="http://127.0.0.1/token""#)]);
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_105));
    assert_eq!(queue.len(), 1);
}

#[tokio::test]
async fn registry_config_redirect_must_pass_policy() {
    let queue = Queue::new([manifest(), redirect("http://127.0.0.1/")]);
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_105));
    assert_eq!(queue.len(), 2);
}

#[tokio::test]
async fn registry_referrer_redirect_must_pass_policy() {
    let queue = Queue::new([manifest(), config(), redirect("http://127.0.0.1/")]);
    let err = resolver(&queue).resolve(&image()).await.unwrap_err();
    assert!(err.is(BLDV_105));
    assert_eq!(queue.len(), 3);
}

#[tokio::test]
async fn localhost_without_port_uses_explicit_http() {
    let queue = Queue::new([manifest(), config(), no_refs()]);
    let mut r = resolver(&queue);
    r.client.policy = Arc::new(DefaultSourceRetrievalPolicy {
        allow_http: true,
        ..Default::default()
    });
    r.resolve(&image().replace("docker.io", "localhost"))
        .await
        .unwrap();
    assert_eq!(
        queue.call(0).url.origin().ascii_serialization(),
        "http://localhost"
    );
}
