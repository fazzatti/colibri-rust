use serde_json::json;
use stellar_colibri::{NetworkConfig as Net, NetworkType::*, network::*};

#[test]
fn testnet_defaults() {
    let n = Net::testnet();
    assert_eq!(n.passphrase(), TESTNET);
    assert_eq!(n.rpc_url(), Some("https://soroban-testnet.stellar.org:443"));
    assert_eq!(n.horizon_url(), Some("https://horizon-testnet.stellar.org"));
    assert_eq!(n.friendbot_url(), Some("https://friendbot.stellar.org"));
    assert_eq!(n.archive_rpc_url(), None);
    assert!(!n.allow_http());
}

#[test]
fn futurenet_defaults() {
    let n = Net::futurenet();
    assert_eq!(n.passphrase(), FUTURENET);
    assert_eq!(n.rpc_url(), Some("https://rpc-futurenet.stellar.org:443"));
    assert_eq!(
        n.horizon_url(),
        Some("https://horizon-futurenet.stellar.org")
    );
    assert_eq!(
        n.friendbot_url(),
        Some("https://friendbot-futurenet.stellar.org")
    );
    assert!(!n.allow_http());
}

#[test]
fn mainnet_defaults() {
    let n = Net::mainnet();
    assert_eq!(n.passphrase(), MAINNET);
    assert_eq!(n.rpc_url(), Some("https://mainnet.sorobanrpc.com"));
    assert_eq!(n.horizon_url(), Some("https://horizon.stellar.org"));
    assert_eq!(n.friendbot_url(), None);
    assert!(!n.allow_http());
    assert_eq!(
        hex::encode(n.network_id()),
        "7ac33997544e3175d266bd022439b22cdb16508c01163f26e5cb2a3e1045a979"
    );
}
fn endpoints() -> Endpoints {
    Endpoints {
        rpc_url: Some("http://localhost/rpc".into()),
        archive_rpc_url: Some("http://localhost/archive".into()),
        horizon_url: Some("http://localhost".into()),
        friendbot_url: Some("http://localhost/friendbot".into()),
        allow_http: Some(true),
    }
}

#[test]
fn custom_configuration_roundtrip() {
    let n = Net::from_parts(Custom, "sandbox", endpoints());
    let raw = json!(n);
    assert_eq!(raw["archiveRpcUrl"], "http://localhost/archive");
    assert_eq!(raw["networkPassphrase"], "sandbox");
    assert_eq!(Net::from_json(raw).unwrap(), n);
}

#[test]
fn minimal_network_omits_unset_fields() {
    let n = Net::custom("test");
    assert_eq!(
        json!(n),
        json!({"type":"custom","networkPassphrase":"test"})
    );
    assert!(!n.allow_http());
    assert_eq!(n.require_rpc_url().unwrap_err().code, "NET_001");
}

#[test]
fn custom_configuration_accepts_network_type() {
    assert!(Net::from_parts(Testnet, TESTNET, endpoints()).is_testnet());
}

#[test]
fn network_type_spellings() {
    assert_eq!(
        json!([Testnet, Futurenet, Mainnet, Custom]),
        json!(["testnet", "futurenet", "mainnet", "custom"])
    );
}

#[test]
fn rejects_unknown_network_type() {
    assert!(Net::from_json(json!({"type":"anything","networkPassphrase":"test"})).is_err());
    assert!(Net::from_json(json!({"type":"mainnet","networkPassphrase":false})).is_err());
    assert!(Net::from_json(json!(Net::testnet())).is_ok());
}

#[test]
fn identifies_testnet() {
    assert!(Net::testnet().is_testnet());
    assert!(!Net::testnet().is_custom());
}

#[test]
fn identifies_futurenet() {
    assert!(Net::futurenet().is_futurenet());
    assert!(!Net::futurenet().is_custom());
}

#[test]
fn identifies_mainnet() {
    assert!(Net::mainnet().is_mainnet());
    assert!(!Net::mainnet().is_custom());
}

#[test]
fn identifies_custom() {
    assert!(Net::custom(TESTNET).is_custom());
}

#[test]
fn mismatched_passphrase_falls_back_to_custom() {
    assert!(Net::from_parts(Mainnet, TESTNET, endpoints()).is_custom());
    assert!(Net::from_parts(Futurenet, MAINNET, endpoints()).is_custom());
    assert!(Net::from_parts(Testnet, FUTURENET, endpoints()).is_custom());
}

#[test]
fn overrides_testnet_endpoints() {
    assert!(Net::testnet().with_endpoints(endpoints()).endpoints() == &endpoints());
}

#[test]
fn overrides_futurenet_endpoints() {
    assert!(Net::futurenet().with_endpoints(endpoints()).endpoints() == &endpoints());
}

#[test]
fn overrides_mainnet_rpc_without_losing_horizon() {
    let n = Net::mainnet().with_endpoints(Endpoints {
        rpc_url: Some("https://provider.example/private".into()),
        ..Default::default()
    });
    assert_eq!(n.require_rpc_url().unwrap().path(), "/private");
    assert_eq!(n.horizon_url(), Net::mainnet().horizon_url());
    assert!(!format!("{n:?}").contains("private"));
}

#[test]
fn custom_endpoints_use_http_opt_in() {
    let n = Net::custom("test").with_endpoints(endpoints());
    assert!(n.allow_http());
    assert_eq!(n.require_rpc_url().unwrap().scheme(), "http");
}

#[test]
fn network_type_set_at_construction() {
    assert_eq!(Net::custom("sandbox").kind(), Custom);
}

#[test]
fn user_supplied_passphrase() {
    assert_eq!(Net::custom("sandbox").passphrase(), "sandbox");
}

#[test]
fn set_custom_rpc() {
    let mut n = Net::custom("sandbox");
    n.set_rpc_url("https://rpc").unwrap();
    assert_eq!(n.rpc_url(), Some("https://rpc"));
}

#[test]
fn rpc_is_write_once() {
    let mut n = Net::custom("x");
    n.set_rpc_url("original").unwrap();
    assert_eq!(n.set_rpc_url("other").unwrap_err().code, "NET_002");
    assert_eq!(n.rpc_url(), Some("original"));
}

#[test]
fn set_archive() {
    let mut n = Net::custom("x");
    n.set_archive_rpc_url("backup").unwrap();
    assert_eq!(n.archive_rpc_url(), Some("backup"));
}

#[test]
fn archive_is_write_once() {
    let mut n = Net::custom("x");
    n.set_archive_rpc_url("backup").unwrap();
    assert_eq!(n.set_archive_rpc_url("other").unwrap_err().code, "NET_002");
}

#[test]
fn set_horizon() {
    let mut n = Net::custom("x");
    n.set_horizon_url("history").unwrap();
    assert_eq!(n.horizon_url(), Some("history"));
}

#[test]
fn horizon_is_write_once() {
    let mut n = Net::testnet();
    assert_eq!(n.set_horizon_url("other").unwrap_err().code, "NET_002");
}

#[test]
fn set_friendbot() {
    let mut n = Net::custom("x");
    n.set_friendbot_url("fund").unwrap();
    assert_eq!(n.friendbot_url(), Some("fund"));
}

#[test]
fn friendbot_is_write_once() {
    let mut n = Net::testnet();
    assert_eq!(n.set_friendbot_url("other").unwrap_err().code, "NET_002");
}

#[test]
fn set_allow_http() {
    let mut n = Net::custom("x");
    n.set_allow_http(true).unwrap();
    assert!(n.allow_http());
}

#[test]
fn false_is_already_configured() {
    let mut n = Net::mainnet();
    assert_eq!(n.set_allow_http(true).unwrap_err().code, "NET_002");
    assert!(!n.allow_http());
}

#[test]
fn decode_without_type() {
    let e = Net::from_json(json!({"networkPassphrase":"x"})).unwrap_err();
    assert_eq!(e.data().unwrap()["property"], "type");
}

#[test]
fn decode_without_passphrase() {
    let e = Net::from_json(json!({"type":"custom"})).unwrap_err();
    assert_eq!(e.data().unwrap()["property"], "networkPassphrase");
}

#[test]
fn rejects_unapproved_cleartext_and_unknown_schemes() {
    let n = Net::testnet();
    assert!(n.validate_endpoint("http://localhost").is_err());
    assert!(n.validate_endpoint("file:///tmp/test").is_err());
    assert!(n.validate_endpoint("%%%").is_err());
}
