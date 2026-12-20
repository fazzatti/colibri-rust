use super::*;
use std::io::{Error, ErrorKind};
fn v4() -> IpAddr {
    "8.8.8.8".parse().unwrap()
}
fn v6() -> IpAddr {
    "2606:4700:4700::1111".parse().unwrap()
}

#[test]
fn preserves_lookup_order_and_deduplicates_successes() {
    let rows =
        collect_source_dns_addresses("example.org", [Ok(vec![v4(), v4()]), Ok(vec![v6(), v4()])])
            .unwrap();
    assert_eq!(rows, [v4(), v6()]);
}

#[test]
fn retains_success_when_peer_fails() {
    let rows = collect_source_dns_addresses(
        "example.org",
        [Err(Error::other("unavailable")), Ok(vec![v6()])],
    )
    .unwrap();
    assert_eq!(rows, [v6()]);
}

#[test]
fn retains_success_when_peer_empty() {
    let rows = collect_source_dns_addresses("example.org", [Ok(vec![v4()]), Ok(vec![])]).unwrap();
    assert_eq!(rows, [v4()]);
}

#[test]
fn records_both_failures() {
    let error = collect_source_dns_addresses(
        "example.org",
        [Err(Error::other("v4")), Err(Error::other("v6"))],
    )
    .unwrap_err();
    assert!(error.is(BLDV_057));
    assert_eq!(error.data().unwrap()["causes"], json!(["v4", "v6"]));
}

#[test]
fn empty_answer_does_not_mask_failed_family() {
    let error = collect_source_dns_addresses(
        "example.org",
        [
            Ok(vec![]),
            Err(Error::new(ErrorKind::PermissionDenied, "no dns")),
        ],
    )
    .unwrap_err();
    assert!(error.is(BLDV_057));
    assert_eq!(error.data().unwrap()["causes"], json!(["no dns"]));
}

#[test]
fn empty_results_use_a_different_error() {
    let error = collect_source_dns_addresses("example.org", [Ok(vec![]), Ok(vec![])]).unwrap_err();
    assert!(error.is(BLDV_138));
}

#[tokio::test]
async fn native_lookup_failure_retains_the_os_cause() {
    let error = SystemSourceAddressResolver
        .resolve("invalid\0hostname")
        .await
        .unwrap_err();
    assert!(error.is(BLDV_057));
    assert!(error.data().unwrap()["causes"][0].is_string());
}

#[tokio::test]
async fn resolves_ipv6_literal_without_dns() {
    let rows = SystemSourceAddressResolver
        .resolve("[2606:4700:4700::1111]")
        .await
        .unwrap();
    assert_eq!(rows, [v6()]);
}

#[tokio::test]
async fn resolves_ipv4_literal_without_dns() {
    assert_eq!(
        SystemSourceAddressResolver
            .resolve("8.8.8.8")
            .await
            .unwrap(),
        [v4()]
    );
}

#[tokio::test]
async fn system_resolver_handles_localhost() {
    assert!(
        SystemSourceAddressResolver
            .resolve("localhost")
            .await
            .unwrap()
            .iter()
            .any(IpAddr::is_loopback)
    );
}
