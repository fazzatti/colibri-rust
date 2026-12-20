use super::*;

#[test]
fn classic_name() {
    let p = ClassicTransactionPipeline::from_network(NetworkConfig::testnet()).unwrap();
    assert_eq!(p.id(), CLASSIC_TRANSACTION_PIPELINE_ID);
    assert_eq!(p.client().passphrase(), TESTNET);
    assert_eq!(p.graph().children().len(), 10);
    p.graph().validate().unwrap();
    assert_eq!(p.steps.build_transaction.id(), BUILD_TRANSACTION_STEP_ID);
}

#[test]
fn classic_loopback() {
    assert!(ClassicTransactionPipeline::from_network(network()).is_ok())
}

#[test]
fn classic_empty_passphrase() {
    let net = NetworkConfig::custom("").with_endpoints(network().endpoints().clone());
    assert!(
        ClassicTransactionPipeline::from_network(net)
            .err()
            .unwrap()
            .is(PIPE_CLTX_001)
    )
}

#[test]
fn classic_missing_rpc() {
    assert!(
        ClassicTransactionPipeline::from_network(NetworkConfig::custom("net"))
            .err()
            .unwrap()
            .is(PIPE_CLTX_002)
    )
}

#[test]
fn classic_passphrase_checked_before_rpc() {
    assert!(
        ClassicTransactionPipeline::from_network(NetworkConfig::custom(""))
            .err()
            .unwrap()
            .is(PIPE_CLTX_001)
    )
}

#[test]
fn classic_bad_url() {
    let network = network().with_endpoints(Endpoints {
        rpc_url: Some("bad".into()),
        ..Default::default()
    });
    assert!(
        ClassicTransactionPipeline::from_network(network)
            .err()
            .unwrap()
            .is(PIPE_CLTX_000)
    )
}

#[test]
fn invoke_name() {
    let p = InvokeContractPipeline::from_network(NetworkConfig::testnet()).unwrap();
    assert_eq!(p.id(), INVOKE_CONTRACT_PIPELINE_ID);
    assert_eq!(p.graph().children().len(), 19);
    p.graph().validate().unwrap();
    let ids = p.graph().children();
    assert_eq!(&*ids[6], SIGN_AUTH_ENTRIES_STEP_ID);
    assert_eq!(&*ids[10], ENFORCE_SIMULATION_STEP_ID);
    assert_eq!(&*ids[12], ASSEMBLE_TRANSACTION_STEP_ID);
    assert_eq!(&*ids[18], SEND_TRANSACTION_STEP_ID);
}

#[test]
fn invoke_loopback() {
    assert!(InvokeContractPipeline::from_network(network()).is_ok())
}

#[test]
fn invoke_empty_passphrase() {
    let net = NetworkConfig::custom("").with_endpoints(network().endpoints().clone());
    assert!(
        InvokeContractPipeline::from_network(net)
            .err()
            .unwrap()
            .is(PIPE_INVC_001)
    )
}

#[test]
fn invoke_missing_rpc() {
    assert!(
        InvokeContractPipeline::from_network(NetworkConfig::custom("net"))
            .err()
            .unwrap()
            .is(PIPE_INVC_002)
    )
}

#[test]
fn invoke_passphrase_first() {
    assert!(
        InvokeContractPipeline::from_network(NetworkConfig::custom(""))
            .err()
            .unwrap()
            .is(PIPE_INVC_001)
    )
}

#[test]
fn invoke_bad_url() {
    let net = network().with_endpoints(Endpoints {
        allow_http: Some(false),
        ..Default::default()
    });
    assert!(
        InvokeContractPipeline::from_network(net)
            .err()
            .unwrap()
            .is(PIPE_INVC_000)
    )
}

#[test]
fn read_name() {
    let p = ReadFromContractPipeline::from_network(NetworkConfig::testnet()).unwrap();
    assert_eq!(p.id(), READ_FROM_CONTRACT_PIPELINE_ID);
    assert_eq!(p.graph().children().len(), 5);
    p.graph().validate().unwrap();
    assert_eq!(
        p.steps.simulate_transaction.id(),
        SIMULATE_TRANSACTION_STEP_ID
    )
}

#[test]
fn read_loopback() {
    assert!(ReadFromContractPipeline::from_network(network()).is_ok())
}

#[test]
fn read_empty_passphrase() {
    let net = NetworkConfig::custom("").with_endpoints(network().endpoints().clone());
    assert!(
        ReadFromContractPipeline::from_network(net)
            .err()
            .unwrap()
            .is(PIPE_RFC_001)
    )
}

#[test]
fn read_missing_rpc() {
    assert!(
        ReadFromContractPipeline::from_network(NetworkConfig::custom("net"))
            .err()
            .unwrap()
            .is(PIPE_RFC_002)
    )
}

#[test]
fn read_passphrase_first() {
    assert!(
        ReadFromContractPipeline::from_network(NetworkConfig::custom(""))
            .err()
            .unwrap()
            .is(PIPE_RFC_001)
    )
}

#[test]
fn read_bad_url() {
    let net = network().with_endpoints(Endpoints {
        rpc_url: Some("bad".into()),
        ..Default::default()
    });
    assert!(
        ReadFromContractPipeline::from_network(net)
            .err()
            .unwrap()
            .is(PIPE_RFC_000)
    )
}
