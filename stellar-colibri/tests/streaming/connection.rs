use super::*;
use stellar_colibri::ErrorCode;
const URL: &str = "https://rpc.example.org";
const LOCAL: &str = "http://localhost:8000/";

#[test]
fn distinct_codes_cover_streamer_catalog() {
    let codes = [
        RPC_001, RPC_002, RPC_003, RPC_004, RPC_005, RPC_006, RPC_007, RPC_008, RPC_009, RPC_010,
        RPC_011, RPC_012, RPC_013, RPC_014, RPC_015, RPC_016, RPC_017, RPC_018, RPC_019, RPC_020,
        RPC_021, RPC_022, RPC_023, RPC_024, RPC_025, RPC_026,
    ];
    let unique = codes
        .map(|c| c.condition)
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(unique.len(), 26);
    assert_eq!(
        codes.map(|c| c.data(json!(1)).data().cloned()),
        std::array::from_fn(|_| Some(json!(1)))
    )
}

#[test]
fn code_and_message() {
    let e = RPC_001.error("interval");
    assert_eq!(e.code, "RPC_001");
    assert_eq!(e.message, "interval")
}

#[test]
fn details() {
    let e = RPC_010.data(json!({"ledger":20}));
    assert_eq!(e.data().unwrap()["ledger"], 20)
}

#[test]
fn source() {
    let e = RPC_004.caused_by(std::io::Error::other("network"));
    assert_eq!(
        std::error::Error::source(&e).unwrap().to_string(),
        "network"
    )
}

#[test]
fn complete_diagnostic() {
    let e = RPC_023
        .error("io")
        .with_data(json!({"ledgerSequence":90}))
        .with_cause(std::io::Error::other("disk"));
    assert_eq!(
        error_json(&e),
        json!({"code":"RPC_023","name":"RPCStreamerError","message":"io","details":{"ledgerSequence":90},"cause":"disk"})
    )
}

#[test]
fn wire_shape() {
    assert_eq!(
        error_json(&RPC_001.error("interval")),
        json!({"code":"RPC_001","name":"RPCStreamerError","message":"interval"})
    )
}

#[test]
fn includes_cause_message() {
    let e = RPC_025.caused_by(std::io::Error::other("rpc down"));
    assert_eq!(error_json(&e)["cause"], "rpc down")
}

#[test]
fn all_ids_registered() {
    assert!((1..=26).all(
        |i| ErrorCode::lookup(&format!("RPC_{i:03}")).unwrap().source == "@colibri/rpc-streamer"
    ))
}

#[test]
fn every_code_has_description() {
    assert!(
        ALL.iter()
            .filter(|c| c.source == "@colibri/rpc-streamer")
            .all(|c| !c.failure().message.is_empty())
    )
}

#[test]
fn simple_config() {
    let s = RpcStreamer::<u8>::new(URL).unwrap();
    assert_eq!(s.options().limit, 10);
    assert_eq!(s.options().archival_interval, Duration::from_millis(500));
    assert_eq!(s.options().wait_ledger_interval, Duration::from_secs(5));
    assert_eq!(s.options().paging_interval, Duration::from_millis(100));
    assert!(!s.options().skip_ledger_wait_if_behind)
}

#[test]
fn explicit_plaintext() {
    let s = RpcStreamer::<u8>::new(StreamConfig {
        allow_http: Some(true),
        ..LOCAL.into()
    })
    .unwrap();
    assert!(!s.is_running())
}

#[test]
fn archive_url() {
    let s = RpcStreamer::<u8>::new(StreamConfig {
        archive_rpc_url: Some(URL.into()),
        ..URL.into()
    })
    .unwrap();
    assert!(s.archive_rpc().is_some())
}

#[test]
fn custom_pacing() {
    let opts = StreamOptions {
        skip_ledger_wait_if_behind: true,
        limit: 50,
        ..fast()
    };
    let s = custom(StreamConfig::from(URL).with_options(opts));
    assert_eq!(s.options(), &opts)
}

#[test]
fn prevents_longer_page_intervals() {
    let opts = StreamOptions {
        wait_ledger_interval: Duration::ZERO,
        ..Default::default()
    };
    assert!(
        RpcStreamer::ledger(StreamConfig::from(URL).with_options(opts))
            .err()
            .unwrap()
            .is(RPC_001)
    )
}

#[test]
fn invalid_limit() {
    let opts = StreamOptions { limit: 0, ..fast() };
    assert!(opts.validate().unwrap_err().is(RPC_001))
}

#[tokio::test]
async fn live_rpc_handle() {
    let mock = Rpc::new([health()]);
    let s = standard(&mock);
    assert_eq!(s.rpc().health().await.unwrap().latest_ledger, Some(104));
    assert_eq!(mock.called(), ["getHealth"])
}

#[tokio::test]
async fn set_unconfigured_rpc() {
    let source = Rpc::new([health()]);
    let mut cfg = StreamConfig::default();
    cfg.set_rpc(source.rpc()).unwrap();
    custom(cfg).rpc().health().await.unwrap();
    assert_eq!(source.called(), ["getHealth"])
}

#[test]
fn no_rebinding() {
    let mut cfg = config(&Rpc::default());
    assert!(cfg.set_rpc(Rpc::default().rpc()).unwrap_err().is(RPC_011))
}

#[test]
fn no_archive_by_default() {
    assert!(custom(URL).archive_rpc().is_none())
}

#[tokio::test]
async fn inject_archive() {
    let src = Rpc::new([health()]);
    let mut s = custom(URL);
    s.set_archive_rpc(src.rpc()).unwrap();
    s.archive_rpc().unwrap().health().await.unwrap();
    assert_eq!(src.called(), ["getHealth"])
}

#[test]
fn forbid_accidental_archive_swap() {
    let mut s = custom(archive_config(&Rpc::default()));
    assert!(
        s.set_archive_rpc(Rpc::default().rpc())
            .unwrap_err()
            .is(RPC_012)
    )
}

#[test]
fn archive_after_construction() {
    let mut s = custom(URL);
    s.set_archive_url(URL, false).unwrap();
    assert!(s.archive_rpc().is_some())
}

#[test]
fn archive_plaintext() {
    let mut s = custom(URL);
    s.set_archive_url(LOCAL, true).unwrap();
    assert!(s.archive_rpc().is_some())
}

#[test]
fn failed_archive_change_preserves_original() {
    let mut s = custom(archive_config(&Rpc::default()));
    assert!(s.set_archive_url(LOCAL, false).unwrap_err().is(RPC_022));
    assert!(s.archive_rpc().is_some())
}

#[test]
fn no_source() {
    assert!(
        RpcStreamer::ledger(StreamConfig::default())
            .err()
            .unwrap()
            .is(RPC_019)
    )
}

#[test]
fn ambiguous_live_url() {
    let cfg = StreamConfig {
        rpc: Some(Rpc::default().rpc()),
        ..URL.into()
    };
    assert!(cfg.resolve_live().err().unwrap().is(RPC_019))
}

#[test]
fn allow_http_with_injected_rpc() {
    let cfg = StreamConfig {
        allow_http: Some(true),
        ..config(&Rpc::default())
    };
    assert!(cfg.resolve_live().err().unwrap().is(RPC_019))
}

#[test]
fn network_missing_rpc() {
    let cfg = NetworkConfig::custom("private");
    assert!(RpcStreamer::ledger(cfg).err().unwrap().is(RPC_024))
}

#[test]
fn empty_rpc_url() {
    assert!(RpcStreamer::ledger("").err().unwrap().is(RPC_024))
}

#[test]
fn insecure_endpoint() {
    let e = RpcStreamer::ledger(LOCAL).err().unwrap();
    assert!(e.is(RPC_020));
    assert!(std::error::Error::source(&e).is_some())
}

#[test]
fn malformed_endpoint() {
    assert!(RpcStreamer::ledger(":").err().unwrap().is(RPC_020))
}

#[test]
fn ambiguous_archive() {
    let cfg = StreamConfig {
        archive_rpc_url: Some(URL.into()),
        ..archive_config(&Rpc::default())
    };
    assert!(RpcStreamer::ledger(cfg).err().unwrap().is(RPC_021))
}

#[test]
fn ambiguous_archive_http() {
    let cfg = StreamConfig {
        archive_allow_http: Some(false),
        ..archive_config(&Rpc::default())
    };
    assert!(cfg.resolve_archive().err().unwrap().is(RPC_021))
}

#[test]
fn invalid_archive_url() {
    let cfg = StreamConfig {
        archive_rpc_url: Some("invalid".into()),
        ..URL.into()
    };
    assert!(cfg.resolve_archive().err().unwrap().is(RPC_022))
}

#[test]
fn inherit_insecure_opt_in() {
    let cfg = StreamConfig {
        allow_http: Some(true),
        archive_rpc_url: Some(LOCAL.into()),
        ..LOCAL.into()
    };
    assert!(custom(cfg).archive_rpc().is_some())
}

#[test]
fn empty_identity() {
    let cfg = StreamConfig {
        passphrase: Some("".into()),
        ..URL.into()
    };
    assert!(RpcStreamer::ledger(cfg).err().unwrap().is(RPC_026))
}

#[test]
fn event_url() {
    assert!(
        RpcStreamer::event(URL, vec![])
            .unwrap()
            .archive_rpc()
            .is_none()
    )
}

#[test]
fn filtered() {
    let filter = EventFilter::new().of_type(EventType::Contract);
    assert!(!RpcStreamer::event(URL, vec![filter]).unwrap().is_running())
}

#[test]
fn event_history() {
    let s = RpcStreamer::event(archive_config(&Rpc::default()), vec![]).unwrap();
    assert!(s.archive_rpc().is_some())
}

#[test]
fn event_custom() {
    let s = RpcStreamer::event(config(&Rpc::default()), vec![]).unwrap();
    assert_eq!(s.options(), &fast())
}

#[test]
fn event_network() {
    let s = RpcStreamer::event(NetworkConfig::testnet(), vec![]).unwrap();
    assert_eq!(s.next_ledger(), None)
}

#[test]
fn event_with_every_setting() {
    let s = RpcStreamer::event(archive_config(&Rpc::default()), vec![EventFilter::new()]).unwrap();
    assert_eq!(s.options(), &fast());
    assert!(s.archive_rpc().is_some())
}

#[test]
fn event_invalid_pattern() {
    let filter = EventFilter::new().topic(vec![]);
    assert!(RpcStreamer::event(URL, vec![filter]).is_err())
}

#[test]
fn ledger_url() {
    assert!(!RpcStreamer::ledger(URL).unwrap().is_running())
}

#[test]
fn ledger_history() {
    let s = RpcStreamer::ledger(archive_config(&Rpc::default())).unwrap();
    assert!(s.archive_rpc().is_some())
}

#[test]
fn ledger_pacing() {
    let s = RpcStreamer::ledger(config(&Rpc::default())).unwrap();
    assert_eq!(s.options(), &fast())
}

#[test]
fn ledger_network() {
    assert!(
        RpcStreamer::ledger(NetworkConfig::mainnet())
            .unwrap()
            .archive_rpc()
            .is_none()
    )
}

#[test]
fn ledger_full() {
    let s = RpcStreamer::ledger(archive_config(&Rpc::default())).unwrap();
    assert_eq!(s.options(), &fast());
    assert!(s.archive_rpc().is_some())
}

#[test]
fn transaction_network() {
    assert!(RpcStreamer::transaction(NetworkConfig::testnet()).is_ok())
}

#[test]
fn transaction_url() {
    assert!(RpcStreamer::transaction(URL).is_ok())
}

#[test]
fn transaction_injected() {
    assert!(RpcStreamer::transaction(Rpc::default().rpc()).is_ok())
}

#[test]
fn operation_network() {
    assert!(RpcStreamer::operation(NetworkConfig::testnet()).is_ok())
}

#[test]
fn operation_url() {
    assert!(RpcStreamer::operation(URL).is_ok())
}

#[test]
fn operation_injected() {
    assert!(RpcStreamer::operation(Rpc::default().rpc()).is_ok())
}

#[test]
fn event_stream_has_a_live_rpc_and_no_active_subscription() {
    let stream = RpcStreamer::event(NetworkConfig::testnet(), vec![]).unwrap();
    assert_eq!(stream.options(), &StreamOptions::default());
    assert!(!stream.is_running());
    assert_eq!(stream.next_ledger(), None);
}
