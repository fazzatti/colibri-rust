use super::*;
const SOURCE: &str = "https://example.org/start.tar";
fn request() -> PinnedHttpRequest<'static> {
    PinnedHttpRequest::new(SOURCE, &LIMITS)
}
fn credentials() -> SourceHeaders {
    SourceHeaders::from([
        ("authorization".into(), "Bearer test".into()),
        ("Cookie".into(), "cookie".into()),
        ("x-api-key".into(), "test".into()),
        ("accept".into(), "application/x-tar".into()),
        ("x-trace".into(), "trace".into()),
    ])
}
fn public_headers() -> SourceHeaders {
    SourceHeaders::from([
        ("accept".into(), "application/x-tar".into()),
        ("x-trace".into(), "trace".into()),
    ])
}

#[test]
fn removes_userinfo_query_tokens_and_fragment_secrets() {
    assert_eq!(
        redact_source_url(
            "https://user:password@example.com/a?token=visible&sig=secret&jwt=secret&page=1#access_token=fragment-secret&section=docs"
        ),
        "https://example.com/a?token=%3Credacted%3E&sig=%3Credacted%3E&jwt=%3Credacted%3E&page=1#access_token=%3Credacted%3E&section=docs"
    );
}

#[test]
fn invalid_locator_never_reflected() {
    assert_eq!(redact_source_url("bad url"), "<invalid-url>");
}

#[test]
fn normalizes_header_names_and_combines_multiple_values() {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.append("X-List", "one".parse().unwrap());
    headers.append("x-list", "two".parse().unwrap());
    headers.append("x-value", "three".parse().unwrap());
    let normalized = normalize_source_response_headers(&headers);
    assert_eq!(normalized["x-list"], "one, two");
    assert_eq!(normalized["x-value"], "three");
}

#[tokio::test]
async fn rechecks_policy_and_pins_each_redirect() {
    let queue = Queue::new([
        redirect("/final.tar"),
        response(200, &[("content-type", "application/x-tar")], b"export"),
    ]);
    queue.addresses.lock().unwrap().extend([
        Ok(vec!["8.8.8.8".parse().unwrap()]),
        Ok(vec!["1.1.1.1".parse().unwrap()]),
    ]);
    let mut input = request();
    input.headers_for_url =
        Some(&|url| SourceHeaders::from([("x-path".into(), url.path().to_owned())]));
    let result = retrieve_pinned_http_resource(&queue.client(), input)
        .await
        .unwrap();
    assert_eq!(
        *queue.lookups.lock().unwrap(),
        ["example.org", "example.org"]
    );
    assert_eq!(
        queue.call(0).approved_addresses,
        ["8.8.8.8".parse::<IpAddr>().unwrap()]
    );
    assert_eq!(
        queue.call(1).approved_addresses,
        ["1.1.1.1".parse::<IpAddr>().unwrap()]
    );
    assert_eq!(queue.call(0).headers["x-path"], "/start.tar");
    assert_eq!(queue.call(1).headers["x-path"], "/final.tar");
    assert_eq!(result.final_url, "https://example.org/final.tar");
    assert_eq!(result.requested_url, SOURCE);
    assert!(result.policy.accepted);
    assert_eq!(result.policy.warnings.len(), 1);
    assert_eq!(result.bytes, b"export");
}

#[tokio::test]
async fn blocks_redirect_to_newly_private_address_before_transport() {
    let queue = Queue::new([redirect("/same-origin")]);
    queue.addresses.lock().unwrap().extend([
        Ok(vec!["8.8.8.8".parse().unwrap()]),
        Ok(vec!["127.0.0.1".parse().unwrap()]),
    ]);
    let err = queue.client().retrieve(request()).await.unwrap_err();
    assert!(err.is(BLDV_055));
    assert_eq!(queue.len(), 1);
}

#[tokio::test]
async fn cross_origin_permanently_drops_static_credentials() {
    let queue = Queue::new([
        redirect("/same-origin"),
        redirect("https://cdn.example.org/relay"),
        redirect("https://example.org/final.tar"),
        ok(b"hi"),
    ]);
    let mut input = request();
    input.headers = credentials();
    queue.client().retrieve(input).await.unwrap();
    assert_eq!(queue.call(0).headers, credentials());
    assert_eq!(queue.call(1).headers, credentials());
    assert_eq!(queue.call(2).headers, public_headers());
    assert_eq!(queue.call(3).headers, public_headers());
}

#[tokio::test]
async fn plain_http_never_carries_static_credentials() {
    let queue = Queue::new([ok(b"file")]);
    let mut client = queue.client();
    client.policy = Arc::new(DefaultSourceRetrievalPolicy {
        allow_http: true,
        ..Default::default()
    });
    let mut input = PinnedHttpRequest::new("http://example.org/source.tar", &LIMITS);
    input.headers = credentials();
    client.retrieve(input).await.unwrap();
    assert_eq!(queue.call(0).headers, public_headers());
}

#[tokio::test]
async fn absent_headers_remain_empty() {
    let queue = Queue::new([redirect("https://other.example.org/asset"), ok(b"file")]);
    queue.client().retrieve(request()).await.unwrap();
    assert!(queue.call(1).headers.is_empty());
}

#[tokio::test]
async fn invalid_url_fails_with_redacted_diagnostic() {
    let err = Queue::new([])
        .client()
        .retrieve(PinnedHttpRequest::new("invalid private locator", &LIMITS))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_009));
    assert_eq!(err.data().unwrap()["url"], "<invalid-url>");
}

#[tokio::test]
async fn missing_authority_fails_before_dns() {
    let queue = Queue::new([]);
    let err = queue
        .client()
        .retrieve(PinnedHttpRequest::new("file:///tmp/file", &LIMITS))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_009));
    assert!(queue.lookups.lock().unwrap().is_empty());
}

#[tokio::test]
async fn insecure_request_is_rejected_by_default() {
    let err = Queue::new([])
        .client()
        .retrieve(PinnedHttpRequest::new(
            "http://example.org/source.tar",
            &LIMITS,
        ))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_055));
}

#[tokio::test]
async fn non_provider_failure_is_wrapped_once() {
    let queue = Queue::new([]);
    queue.fail(ColibriError::unexpected());
    let err = queue.client().retrieve(request()).await.unwrap_err();
    assert!(err.is(BLDV_009));
}

#[tokio::test]
async fn preserves_specific_transport_failures() {
    let queue = Queue::new([]);
    queue.fail(BLDV_058.failure());
    let err = queue.client().retrieve(request()).await.unwrap_err();
    assert!(err.is(BLDV_058));
}

#[tokio::test]
async fn missing_location_has_dedicated_error() {
    let err = Queue::new([response(302, &[], b"")])
        .client()
        .retrieve(request())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_092));
}

#[tokio::test]
async fn malformed_location_is_a_download_error() {
    let err = Queue::new([redirect("https://[bad")])
        .client()
        .retrieve(request())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_009));
}

#[tokio::test]
async fn follows_no_redirects_after_budget_exhaustion() {
    let limits = BuildVerificationLimits {
        max_redirects: 0,
        ..LIMITS
    };
    let err = Queue::new([redirect("/again")])
        .client()
        .retrieve(PinnedHttpRequest::new(SOURCE, &limits))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_056));
}

#[tokio::test]
async fn records_unsuccessful_http_status() {
    let err = Queue::new([response(404, &[], b"private")])
        .client()
        .retrieve(request())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_009));
    assert_eq!(err.data().unwrap()["status"], 404);
    assert!(!err.to_json().to_string().contains("private"));
}

#[tokio::test]
async fn accepts_explicitly_requested_status() {
    let mut req = request();
    req.accept_status = |status| status == 401;
    let result = Queue::new([response(401, &[], b"challenge")])
        .client()
        .retrieve(req)
        .await
        .unwrap();
    assert_eq!(result.status, 401);
    assert_eq!(result.bytes, b"challenge");
}

#[tokio::test]
async fn resolver_failure_remains_typed() {
    let queue = Queue::new([]);
    queue
        .addresses
        .lock()
        .unwrap()
        .push_back(Err(BLDV_057.failure()));
    assert!(
        queue
            .client()
            .retrieve(request())
            .await
            .unwrap_err()
            .is(BLDV_057)
    );
}
struct BadPolicy;
#[async_trait]
impl SourceRetrievalPolicy for BadPolicy {
    async fn evaluate(&self, _: &SourceRetrievalFacts) -> Result<PolicyDecision> {
        Err(BLDV_055.error("custom decision unavailable"))
    }
}

#[tokio::test]
async fn honors_failed_custom_policy() {
    let queue = Queue::new([]);
    let mut client = queue.client();
    client.policy = Arc::new(BadPolicy);
    let err = client.retrieve(request()).await.unwrap_err();
    assert!(err.is(BLDV_055));
    assert_eq!(err.message, "custom decision unavailable");
}
struct Pending;
#[async_trait]
impl SourceAddressResolver for Pending {
    async fn resolve(&self, _: &str) -> Result<Vec<IpAddr>> {
        std::future::pending().await
    }
}
#[tokio::test(start_paused = true)]
async fn bound_includes_time_spent_waiting_for_dns() {
    let mut client = Queue::new([]).client();
    client.address_resolver = Arc::new(Pending);
    let err = client.retrieve(request()).await.unwrap_err();
    assert!(err.is(BLDV_058));
    assert_eq!(err.data().unwrap()["timeoutMs"], LIMITS.download_timeout_ms);
}

#[tokio::test]
async fn caps_body_returned_even_by_injected_transport() {
    let mut req = request();
    req.max_bytes = 1;
    let err = Queue::new([ok(&[1, 2])])
        .client()
        .retrieve(req)
        .await
        .unwrap_err();
    assert!(err.is(BLDV_014));
}

#[tokio::test]
async fn successful_download_records_exact_archive_and_final_policy() {
    let queue = Queue::new([response(
        200,
        &[("content-type", "application/x-tar")],
        b"abc",
    )]);
    let result = queue
        .provider()
        .resolve(input(&VerificationSource::url(SOURCE)))
        .await
        .unwrap();
    let info = result.evidence;
    assert_eq!(info.kind, SourceKind::Url);
    assert_eq!(info.sha256, Some(sha256_hex(b"abc")));
    assert_eq!(info.content_type.as_deref(), Some("application/x-tar"));
    assert_eq!(info.size, Some(3));
    assert!(info.policy.unwrap().accepted);
    assert!(
        matches!(result.content,ResolvedSourceContent::Archive{bytes,name,..} if &*bytes==b"abc"&&name=="/start.tar")
    );
}

#[tokio::test]
async fn metadata_urls_do_not_receive_operator_credentials() {
    let queue = Queue::new([ok(b"abc")]);
    let mut provider = queue.provider();
    provider.url_headers = credentials();
    let source = VerificationSource::url(SOURCE);
    let result = provider
        .resolve(VerificationSourceProviderInput {
            metadata_url: true,
            ..input(&source)
        })
        .await
        .unwrap();
    assert_eq!(result.evidence.kind, SourceKind::MetadataUrl);
    assert_eq!(queue.call(0).headers, public_headers());
}

#[tokio::test]
async fn rejects_non_url_inputs() {
    let err = HttpVerificationSourceProvider::default()
        .resolve(input(&VerificationSource::path("path")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_102));
}

#[tokio::test]
async fn missing_archive_format_has_typed_error() {
    let queue = Queue::new([ok(b"abc")]);
    let err = queue
        .provider()
        .resolve(input(&VerificationSource::url(
            "https://example.org/blob?token=private",
        )))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_085));
    assert!(!err.to_json().to_string().contains("private"));
}

#[tokio::test]
async fn http_provider_propagates_download_failure() {
    let queue = Queue::new([response(403, &[], b"")]);
    assert!(
        queue
            .provider()
            .resolve(input(&VerificationSource::url(SOURCE)))
            .await
            .unwrap_err()
            .is(BLDV_009)
    );
}

#[tokio::test]
async fn redirects_fall_back_to_requested_path_extension() {
    let queue = Queue::new([
        redirect("https://cdn.example.org/blob?signature=opaque"),
        ok(b"abc"),
    ]);
    let result = queue
        .provider()
        .resolve(input(&VerificationSource::url(SOURCE)))
        .await
        .unwrap();
    assert_eq!(result.evidence.format, Some(VerificationArchiveFormat::Tar));
    assert!(!result.evidence.resolved_locator.unwrap().contains("opaque"));
}

#[tokio::test]
async fn final_path_has_priority_over_original_extension() {
    let queue = Queue::new([redirect("/source.zip"), ok(b"abc")]);
    let result = queue
        .provider()
        .resolve(input(&VerificationSource::url(SOURCE)))
        .await
        .unwrap();
    assert_eq!(result.evidence.format, Some(VerificationArchiveFormat::Zip));
}

#[tokio::test]
async fn debug_output_omits_bodies_and_response_headers() {
    let queue = Queue::new([response(
        200,
        &[("set-cookie", "private-cookie")],
        b"private-body",
    )]);
    let result = queue.client().retrieve(request()).await.unwrap();
    let text = format!("{result:?}");
    assert!(text.contains("example.org"));
    assert!(!text.contains("private"));
}
