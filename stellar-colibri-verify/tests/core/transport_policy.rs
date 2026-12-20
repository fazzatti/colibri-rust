use super::*;
type Policy = DefaultSourceRetrievalPolicy;
fn facts(host: &str) -> SourceRetrievalFacts {
    SourceRetrievalFacts {
        url: "https://example.org/source.tgz".into(),
        redirect: 0,
        resolved_addresses: args(&[host]),
    }
}

#[tokio::test]
async fn secure_public_source() {
    let d = Policy::default()
        .evaluate(&facts("93.184.216.34"))
        .await
        .unwrap();
    assert!(d.accepted);
    assert_eq!(d.policy, DEFAULT_SOURCE_RETRIEVAL_POLICY_ID);
    assert!(d.warnings.is_empty());
}

#[tokio::test]
async fn invalid_locator() {
    let mut f = facts("93.184.216.34");
    f.url = "bad url".into();
    let d = Policy::default().evaluate(&f).await.unwrap();
    assert!(!d.accepted);
    assert!(!d.checks[0].passed);
}

#[tokio::test]
async fn insecure_public_source() {
    let mut f = facts("93.184.216.34");
    f.url = "http://example.org".into();
    let d = Policy::default().evaluate(&f).await.unwrap();
    assert!(!d.accepted);
}

#[tokio::test]
async fn credentials_denied() {
    let mut f = facts("93.184.216.34");
    f.url = "https://user:secret@example.org".into();
    let d = Policy::default().evaluate(&f).await.unwrap();
    assert!(!d.accepted);
    assert!(!format!("{d:?}").contains("secret"));
}

#[tokio::test]
async fn password_alone_denied() {
    let mut f = facts("93.184.216.34");
    f.url = "https://:secret@example.org".into();
    assert!(!Policy::default().evaluate(&f).await.unwrap().accepted);
}

#[tokio::test]
async fn missing_dns_answers() {
    let mut f = facts("93.184.216.34");
    f.resolved_addresses.clear();
    assert!(!Policy::default().evaluate(&f).await.unwrap().accepted);
}

#[tokio::test]
async fn mixed_dns_answers() {
    let mut f = facts("93.184.216.34");
    f.resolved_addresses.push("127.0.0.1".into());
    assert!(!Policy::default().evaluate(&f).await.unwrap().accepted);
}

#[tokio::test]
async fn configured_private_network_and_redirect_warning() {
    let mut f = facts("127.0.0.1");
    f.url = "http://127.0.0.1/source.tar".into();
    f.redirect = 2;
    let p = Policy {
        allow_http: true,
        allow_private_network: true,
        ..Default::default()
    };
    let d = p.evaluate(&f).await.unwrap();
    assert!(d.accepted);
    assert_eq!(d.warnings, ["Source retrieval followed redirect 2."]);
}

#[tokio::test]
async fn explicit_host() {
    let p = Policy {
        allowed_hosts: args(&["EXAMPLE.org"]),
        ..Default::default()
    };
    assert!(p.evaluate(&facts("127.0.0.1")).await.unwrap().accepted);
}

#[tokio::test]
async fn allowed_host_does_not_include_subdomains() {
    let p = Policy {
        allowed_hosts: args(&["example.org"]),
        ..Default::default()
    };
    let mut f = facts("127.0.0.1");
    f.url = "https://sub.example.org/".into();
    assert!(!p.evaluate(&f).await.unwrap().accepted);
}

#[tokio::test]
async fn mapped_ipv6_private() {
    assert!(
        !Policy::default()
            .evaluate(&facts("::ffff:10.0.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn mapped_ipv6_hex_is_private() {
    assert!(
        !Policy::default()
            .evaluate(&facts("::ffff:7f00:1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn invalid_literal() {
    assert!(
        !Policy::default()
            .evaluate(&facts("invalid"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn abbreviated_address() {
    assert!(
        !Policy::default()
            .evaluate(&facts("1.2.3"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn malformed_octet() {
    assert!(
        !Policy::default()
            .evaluate(&facts("1.2.3.999"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv4_this_host() {
    assert!(
        !Policy::default()
            .evaluate(&facts("0.0.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv4_class_a_private() {
    assert!(
        !Policy::default()
            .evaluate(&facts("10.0.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv4_shared_network() {
    assert!(
        !Policy::default()
            .evaluate(&facts("100.64.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv4_link_local() {
    assert!(
        !Policy::default()
            .evaluate(&facts("169.254.1.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv4_class_b_private() {
    assert!(
        !Policy::default()
            .evaluate(&facts("172.16.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv4_reserved() {
    assert!(
        !Policy::default()
            .evaluate(&facts("192.0.2.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv4_class_c_private() {
    assert!(
        !Policy::default()
            .evaluate(&facts("192.168.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv4_benchmark() {
    assert!(
        !Policy::default()
            .evaluate(&facts("198.18.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv4_multicast() {
    assert!(
        !Policy::default()
            .evaluate(&facts("224.0.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv6_unspecified() {
    assert!(
        !Policy::default()
            .evaluate(&facts("::"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv6_loopback() {
    assert!(
        !Policy::default()
            .evaluate(&facts("::1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv6_unique_local() {
    assert!(
        !Policy::default()
            .evaluate(&facts("fc00::1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv6_unique_local_assigned() {
    assert!(
        !Policy::default()
            .evaluate(&facts("fd00::1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv6_link_local_8() {
    assert!(
        !Policy::default()
            .evaluate(&facts("fe80::1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv6_link_local_9() {
    assert!(
        !Policy::default()
            .evaluate(&facts("fe90::1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv6_link_local_a() {
    assert!(
        !Policy::default()
            .evaluate(&facts("fea0::1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv6_link_local_b() {
    assert!(
        !Policy::default()
            .evaluate(&facts("feb0::1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv6_multicast() {
    assert!(
        !Policy::default()
            .evaluate(&facts("ff00::1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ipv6_documentation() {
    assert!(
        !Policy::default()
            .evaluate(&facts("2001:db8::1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ordinary_public_ipv4() {
    assert!(
        Policy::default()
            .evaluate(&facts("1.2.3.4"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn before_shared_network() {
    assert!(
        Policy::default()
            .evaluate(&facts("100.63.255.255"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn after_shared_network() {
    assert!(
        Policy::default()
            .evaluate(&facts("100.128.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn before_ipv4_link_local() {
    assert!(
        Policy::default()
            .evaluate(&facts("169.253.255.255"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn after_ipv4_link_local() {
    assert!(
        Policy::default()
            .evaluate(&facts("169.255.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn before_class_b_private() {
    assert!(
        Policy::default()
            .evaluate(&facts("172.15.255.255"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn after_class_b_private() {
    assert!(
        Policy::default()
            .evaluate(&facts("172.32.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn before_special_purpose() {
    assert!(
        Policy::default()
            .evaluate(&facts("191.255.255.255"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn after_special_purpose() {
    assert!(
        Policy::default()
            .evaluate(&facts("192.1.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn before_benchmark() {
    assert!(
        Policy::default()
            .evaluate(&facts("198.17.255.255"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn after_benchmark() {
    assert!(
        Policy::default()
            .evaluate(&facts("198.20.0.1"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn before_multicast() {
    assert!(
        Policy::default()
            .evaluate(&facts("223.255.255.255"))
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn ordinary_public_ipv6() {
    assert!(
        Policy::default()
            .evaluate(&facts("2606:4700:4700::1111"))
            .await
            .unwrap()
            .accepted
    );
}
#[tokio::test]
async fn ftp_rejected_even_with_insecure_http() {
    let mut f = facts("93.184.216.34");
    f.url = "ftp://example.com/".into();
    assert!(
        !Policy {
            allow_http: true,
            ..Default::default()
        }
        .evaluate(&f)
        .await
        .unwrap()
        .accepted
    );
}
