use super::*;

#[test]
fn no_network() {
    assert!(
        verification_network_from_flags(&flags(&[]))
            .unwrap()
            .is_none()
    );
}

#[test]
fn mainnet_preset() {
    let Some(VerificationNetwork::NetworkConfig(network)) =
        verification_network_from_flags(&flags(&["--network", "mainnet"])).unwrap()
    else {
        panic!()
    };
    assert_eq!(network.passphrase(), NetworkConfig::mainnet().passphrase());
}

#[test]
fn testnet_preset() {
    let Some(VerificationNetwork::NetworkConfig(network)) =
        verification_network_from_flags(&flags(&["--network", "testnet"])).unwrap()
    else {
        panic!()
    };
    assert_eq!(network.passphrase(), NetworkConfig::testnet().passphrase());
}

#[test]
fn futurenet_preset() {
    let Some(VerificationNetwork::NetworkConfig(network)) =
        verification_network_from_flags(&flags(&["--network", "futurenet"])).unwrap()
    else {
        panic!()
    };
    assert_eq!(
        network.passphrase(),
        NetworkConfig::futurenet().passphrase()
    );
}

#[test]
fn explicit_rpc() {
    let flags = flags(&[
        "--rpc-url",
        "http://localhost/rpc",
        "--network-passphrase",
        "Standalone",
        "--allow-http",
    ]);
    let Some(VerificationNetwork::RpcUrl {
        rpc_url,
        network_passphrase,
        allow_http,
    }) = verification_network_from_flags(&flags).unwrap()
    else {
        panic!()
    };
    assert_eq!(rpc_url, "http://localhost/rpc");
    assert_eq!(network_passphrase, "Standalone");
    assert!(allow_http);
}

#[test]
fn unknown_network_preset() {
    assert!(
        verification_network_from_flags(&flags(&["--network", "unknown"]))
            .err()
            .unwrap()
            .is(BLDV_116)
    );
}

#[test]
fn preset_conflicts_with_custom_rpc() {
    let f = flags(&["--network", "testnet", "--rpc-url", "http://test.local"]);
    assert!(
        verification_network_from_flags(&f)
            .err()
            .unwrap()
            .is(BLDV_115)
    );
}

#[test]
fn preset_conflicts_with_passphrase() {
    let f = flags(&["--network", "mainnet", "--network-passphrase", "another"]);
    assert!(
        verification_network_from_flags(&f)
            .err()
            .unwrap()
            .is(BLDV_115)
    );
}

#[test]
fn missing_rpc() {
    assert!(
        verification_network_from_flags(&flags(&["--network-passphrase", "test"]))
            .err()
            .unwrap()
            .is(BLDV_117)
    );
}

#[test]
fn missing_passphrase() {
    assert!(
        verification_network_from_flags(&flags(&["--rpc-url", "https://remote.test"]))
            .err()
            .unwrap()
            .is(BLDV_117)
    );
}

#[test]
fn allow_http_without_custom_network() {
    assert!(
        verification_network_from_flags(&flags(&["--allow-http"]))
            .err()
            .unwrap()
            .is(BLDV_118)
    );
}
