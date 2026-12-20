use super::*;

#[tokio::test]
async fn empty() {
    let mock = Http::default();
    let e = StellarToml::fetch("", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn user_info() {
    let mock = Http::default();
    let e = StellarToml::fetch(
        "good.example@other.example",
        &mock.http(),
        Default::default(),
    )
    .await
    .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn embedded_path() {
    let mock = Http::default();
    let e = StellarToml::fetch("example.com/path", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn query() {
    let mock = Http::default();
    let e = StellarToml::fetch("example.com?query", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn fragment() {
    let mock = Http::default();
    let e = StellarToml::fetch("example.com#here", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn scheme() {
    let mock = Http::default();
    let e = StellarToml::fetch("https://example.com", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn backslash() {
    let mock = Http::default();
    let e = StellarToml::fetch(r"example.com\path", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn encoded_slash() {
    let mock = Http::default();
    let e = StellarToml::fetch("example.com%2fpath", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn newline() {
    let mock = Http::default();
    let e = StellarToml::fetch("example.com\n", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn deceptive_local_name() {
    let mock = Http::default();
    let e = StellarToml::fetch("localhost.evil/path", &mock.http(), plain())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn deceptive_local_user() {
    let mock = Http::default();
    let e = StellarToml::fetch("localhost@evil.example", &mock.http(), plain())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn empty_label() {
    let mock = Http::default();
    let e = StellarToml::fetch("example..com", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn hyphen() {
    let mock = Http::default();
    let e = StellarToml::fetch("-bad.example", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn underscore() {
    let mock = Http::default();
    let e = StellarToml::fetch("host_name.example", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn missing_port() {
    let mock = Http::default();
    let e = StellarToml::fetch("example.com:", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn invalid_port() {
    let mock = Http::default();
    let e = StellarToml::fetch("example.com:65536", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn invalid_ipv6_bracket() {
    let mock = Http::default();
    let e = StellarToml::fetch("[::1", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn shortened_ipv4() {
    let mock = Http::default();
    let e = StellarToml::fetch("127.1", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[tokio::test]
async fn octal_ipv4() {
    let mock = Http::default();
    let e = StellarToml::fetch("0177.0.0.1", &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_002));
    assert!(mock.calls.lock().unwrap().is_empty())
}

#[test]
fn nonnumeric_port() {
    assert!(
        stellar_toml_url("example.org:abc", false)
            .unwrap_err()
            .is(SEP1_002)
    )
}

#[test]
fn junk_after_ipv6() {
    assert!(
        stellar_toml_url("[::1]evil", false)
            .unwrap_err()
            .is(SEP1_002)
    )
}

#[test]
fn broken_ipv6() {
    assert!(stellar_toml_url("[::xyz]", false).unwrap_err().is(SEP1_002))
}

#[test]
fn ipv6_default_port() {
    assert_eq!(
        stellar_toml_url("[::1]", false).unwrap().1.as_str(),
        "https://[::1]/.well-known/stellar.toml"
    )
}

#[test]
fn label_too_long() {
    let host = format!("{}.example", "x".repeat(64));
    assert!(stellar_toml_url(&host, false).unwrap_err().is(SEP1_002))
}

#[test]
fn too_many_labels() {
    let host = "a.".repeat(130);
    assert!(stellar_toml_url(&host, false).unwrap_err().is(SEP1_002))
}

#[test]
fn final_hyphen() {
    assert!(
        stellar_toml_url("bad-.example", false)
            .unwrap_err()
            .is(SEP1_002)
    )
}

#[test]
fn single_label() {
    assert!(
        stellar_toml_url("intranet", false)
            .unwrap_err()
            .is(SEP1_002)
    )
}

#[test]
fn absolute_domain() {
    assert_eq!(
        stellar_toml_url("example.com.", false).unwrap().0,
        "example.com."
    )
}

#[tokio::test]
async fn slashes() {
    let mock = server();
    let d = StellarToml::fetch("example.com///", &mock.http(), Default::default())
        .await
        .unwrap();
    assert_eq!(d.domain(), Some("example.com"));
    assert_eq!(
        mock.request(0).url.as_str(),
        "https://example.com/.well-known/stellar.toml"
    )
}

#[tokio::test]
async fn local() {
    let mock = server();
    StellarToml::fetch("localhost:8000", &mock.http(), plain())
        .await
        .unwrap();
    assert_eq!(
        mock.request(0).url.as_str(),
        "http://localhost:8000/.well-known/stellar.toml"
    )
}

#[tokio::test]
async fn ipv6() {
    let mock = server();
    StellarToml::fetch("[::1]:8000", &mock.http(), plain())
        .await
        .unwrap();
    assert_eq!(
        mock.request(0).url.as_str(),
        "http://[::1]:8000/.well-known/stellar.toml"
    )
}

#[tokio::test]
async fn ipv4() {
    let mock = server();
    StellarToml::fetch("127.0.0.1:8000", &mock.http(), plain())
        .await
        .unwrap();
    assert_eq!(
        mock.request(0).url.as_str(),
        "http://127.0.0.1:8000/.well-known/stellar.toml"
    )
}

#[tokio::test]
async fn idna() {
    let mock = server();
    StellarToml::fetch("bücher.example", &mock.http(), Default::default())
        .await
        .unwrap();
    assert_eq!(
        mock.request(0).url.as_str(),
        "https://xn--bcher-kva.example/.well-known/stellar.toml"
    )
}

#[tokio::test]
async fn port() {
    let mock = server();
    StellarToml::fetch("example.com:8443", &mock.http(), Default::default())
        .await
        .unwrap();
    assert_eq!(
        mock.request(0).url.as_str(),
        "https://example.com:8443/.well-known/stellar.toml"
    )
}

#[tokio::test]
async fn default_client_validates_before_network() {
    assert!(
        StellarToml::from_domain("host name")
            .await
            .unwrap_err()
            .is(SEP1_002)
    )
}
