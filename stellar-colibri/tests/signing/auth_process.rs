use super::support::Rpc;
use super::*;
use serde_json::{Value, json};
use stellar_colibri::{
    RpcClient,
    processes::{AuthOptions, LedgerValidity, sign_auth_entries},
};

fn until(sequence: u32) -> AuthOptions {
    AuthOptions {
        validity: LedgerValidity::Until(sequence),
        remove_unsigned: false,
    }
}
fn unavailable() -> RpcClient {
    Rpc::default().rpc()
}
fn latest(sequence: u32) -> RpcClient {
    Rpc::new([json!({"sequence":sequence})]).rpc()
}
fn target(address: ScAddress) -> SorobanAuthorizationEntry {
    let mut e = entry();
    let SorobanCredentials::Address(c) = &mut e.credentials else {
        panic!()
    };
    c.address = address;
    e
}
enum Custom {
    TargetError,
    Strip,
    WrongNonce,
    WrongAddress,
    WrongInvocation,
    WrongExpiration,
    Accept,
}
impl Targeted for Custom {
    fn signs_for(&self, _: &ScAddress) -> bool {
        true
    }
    fn try_signs_for(&self, _: &ScAddress) -> Result<bool> {
        if matches!(self, Self::TargetError) {
            Err(GEN_000.failure())
        } else {
            Ok(true)
        }
    }
}
#[async_trait]
impl AuthEntrySigner for Custom {
    async fn sign_auth_entry(
        &self,
        input: &SorobanAuthorizationEntry,
        until: u32,
        _: &str,
        _: Option<&ScAddress>,
    ) -> Result<SorobanAuthorizationEntry> {
        let mut e = auth::with_signature(input, until, None, ScVal::U32(44))?;
        match self {
            Self::Strip => e.credentials = SorobanCredentials::SourceAccount,
            Self::WrongAddress => {
                let SorobanCredentials::Address(c) = &mut e.credentials else {
                    panic!()
                };
                c.address = ScAddress::Contract(ContractId(Hash([55; 32])));
            }
            Self::WrongInvocation => {
                e.root_invocation.sub_invocations =
                    vec![input.root_invocation.clone()].try_into().unwrap();
            }
            Self::WrongExpiration => {
                let SorobanCredentials::Address(c) = &mut e.credentials else {
                    panic!()
                };
                c.signature_expiration_ledger = until + 1;
            }
            Self::WrongNonce => {
                let SorobanCredentials::Address(c) = &mut e.credentials else {
                    panic!()
                };
                c.nonce += 1;
            }
            _ => {}
        }
        Ok(e)
    }
}

#[tokio::test]
async fn absolute_sequence_positive() {
    let e = LedgerValidity::Until(0)
        .resolve(&unavailable())
        .await
        .unwrap_err();
    assert!(e.is(SAE_002));
}

#[tokio::test]
async fn relative_ledgers_positive() {
    let e = LedgerValidity::Ledgers(0)
        .resolve(&unavailable())
        .await
        .unwrap_err();
    assert!(e.is(SAE_003));
}

#[tokio::test]
async fn seconds_above_five() {
    let e = LedgerValidity::Seconds(5)
        .resolve(&unavailable())
        .await
        .unwrap_err();
    assert!(e.is(SAE_004));
}

#[tokio::test]
async fn wraps_latest_ledger_failures() {
    let rpc = Rpc::new([Value::Null]);
    let err = sign_auth_entries(
        &[entry()],
        &rpc.rpc(),
        &local().into(),
        TESTNET,
        Default::default(),
    )
    .await
    .unwrap_err();
    assert!(err.is(SAE_005));
}

#[tokio::test]
async fn missing_signer() {
    let err = sign_auth_entries(
        &[entry()],
        &unavailable(),
        &Signers::default(),
        TESTNET,
        until(55),
    )
    .await
    .unwrap_err();
    assert!(err.is(SAE_006));
}

#[tokio::test]
async fn wraps_signer_error() {
    let key = local();
    key.destroy();
    let err = sign_auth_entries(&[entry()], &unavailable(), &key.into(), TESTNET, until(55))
        .await
        .unwrap_err();
    assert!(err.is(SAE_007));
}

#[tokio::test]
async fn reports_target_check_failure() {
    let err = sign_auth_entries(
        &[entry()],
        &unavailable(),
        &Signers::default().with_auth(Custom::TargetError),
        TESTNET,
        until(55),
    )
    .await
    .unwrap_err();
    assert!(err.is(SAE_000));
}

#[tokio::test]
async fn signs_address_for_default_120_ledgers() {
    let signed = sign_auth_entries(
        &[entry()],
        &latest(3),
        &local().into(),
        TESTNET,
        Default::default(),
    )
    .await
    .unwrap();
    assert_eq!(wire::base64(&signed[0]).unwrap(), oracle("legacy"));
}

#[tokio::test]
async fn signs_v2_account() {
    let signed = sign_auth_entries(
        &[v2()],
        &latest(3),
        &local().into(),
        TESTNET,
        Default::default(),
    )
    .await
    .unwrap();
    assert_eq!(wire::base64(&signed[0]).unwrap(), oracle("v2"));
}

#[tokio::test]
async fn empty_input() {
    let signed = sign_auth_entries(
        &[],
        &latest(3),
        &Signers::default(),
        TESTNET,
        Default::default(),
    )
    .await
    .unwrap();
    assert!(signed.is_empty());
}

#[tokio::test]
async fn signs_multiple_with_matching_only() {
    let second = LocalSigner::from_seed([2; 32]);
    let extra = LocalSigner::from_seed([6; 32]);
    extra.destroy();
    let signers = Signers::default()
        .with_keypair(extra)
        .with_keypair(second.clone())
        .with_keypair(local());
    let signed = sign_auth_entries(
        &[entry(), target(second.address())],
        &latest(3),
        &signers,
        TESTNET,
        Default::default(),
    )
    .await
    .unwrap();
    assert_eq!(signed.len(), 2);
    assert!(auth::inspect(&signed[0]).signed);
    assert_eq!(
        auth::inspect(&signed[1]).signers[0]
            .signatures
            .as_ref()
            .unwrap()[0]
            .public_key,
        second.public_key()
    );
}

#[tokio::test]
async fn fixed_validity_skips_rpc() {
    let signed = sign_auth_entries(
        &[entry()],
        &unavailable(),
        &local().into(),
        TESTNET,
        until(140),
    )
    .await
    .unwrap();
    assert_eq!(
        auth::inspect(&signed[0]).signature_expiration_ledger,
        Some(140)
    );
}

#[tokio::test]
async fn relative_ledger_validity() {
    assert_eq!(
        LedgerValidity::Ledgers(42)
            .resolve(&latest(80))
            .await
            .unwrap(),
        122
    );
}

#[tokio::test]
async fn rounded_second_validity() {
    assert_eq!(
        LedgerValidity::Seconds(6)
            .resolve(&latest(80))
            .await
            .unwrap(),
        82
    );
}

#[tokio::test]
async fn source_credential_first() {
    let signed = sign_auth_entries(
        &[entry(), Default::default()],
        &unavailable(),
        &local().into(),
        TESTNET,
        until(66),
    )
    .await
    .unwrap();
    assert_eq!(signed.len(), 2);
    assert_eq!(signed[0], Default::default());
}

#[tokio::test]
async fn omit_sources() {
    let mut options = until(6);
    options.remove_unsigned = true;
    let signed = sign_auth_entries(
        &[Default::default()],
        &unavailable(),
        &Signers::default(),
        TESTNET,
        options,
    )
    .await
    .unwrap();
    assert!(signed.is_empty());
}

#[tokio::test]
async fn retain_muxed_address() {
    let e = target(ScAddress::MuxedAccount(Default::default()));
    let result = sign_auth_entries(
        std::slice::from_ref(&e),
        &unavailable(),
        &Signers::default(),
        TESTNET,
        until(32),
    )
    .await
    .unwrap();
    assert_eq!(result, [e]);
}

#[tokio::test]
async fn retain_special_addresses() {
    let entries = vec![
        target(ScAddress::ClaimableBalance(Default::default())),
        target(ScAddress::LiquidityPool(Default::default())),
    ];
    let signed = sign_auth_entries(
        &entries,
        &unavailable(),
        &Signers::default(),
        TESTNET,
        until(3),
    )
    .await
    .unwrap();
    assert_eq!(signed, entries);
}

#[tokio::test]
async fn remove_special_addresses() {
    let entries = vec![
        target(ScAddress::ClaimableBalance(Default::default())),
        target(ScAddress::LiquidityPool(Default::default())),
    ];
    let signed = sign_auth_entries(
        &entries,
        &unavailable(),
        &Signers::default(),
        TESTNET,
        AuthOptions {
            remove_unsigned: true,
            ..until(3)
        },
    )
    .await
    .unwrap();
    assert!(signed.is_empty());
}

#[tokio::test]
async fn signs_contract_with_custom_provider() {
    let signers = Signers::default().with_auth(Custom::Accept);
    let entries = sign_auth_entries(
        &[target(contract())],
        &unavailable(),
        &signers,
        TESTNET,
        until(90),
    )
    .await
    .unwrap();
    assert_eq!(auth::signatures(&entries[0]), vec![&ScVal::U32(44)]);
}

#[tokio::test]
async fn prior_signatures_precede_new_authorizations() {
    let prior: SorobanAuthorizationEntry = wire::from_base64(oracle("tree")).unwrap();
    let entries = sign_auth_entries(
        &[v2(), prior.clone()],
        &unavailable(),
        &local().into(),
        TESTNET,
        until(130),
    )
    .await
    .unwrap();
    assert_eq!(entries[0], prior);
    assert!(auth::inspect(&entries[1]).signed);
}

#[tokio::test]
async fn auth_only_provider() {
    let signers = Signers::default().with_auth(tree());
    let signed = sign_auth_entries(&[entry()], &unavailable(), &signers, TESTNET, until(123))
        .await
        .unwrap();
    assert_eq!(wire::base64(&signed[0]).unwrap(), oracle("tree"));
    assert!(signers.envelopes.is_empty());
}

#[tokio::test]
async fn rejects_changed_nonce() {
    let signers = Signers::default().with_auth(Custom::WrongNonce);
    let err = sign_auth_entries(&[entry()], &unavailable(), &signers, TESTNET, until(123))
        .await
        .unwrap_err();
    assert!(err.is(SAE_007));
}

#[tokio::test]
async fn rejects_removed_credentials() {
    let signers = Signers::default().with_auth(Custom::Strip);
    let err = sign_auth_entries(&[entry()], &unavailable(), &signers, TESTNET, until(123))
        .await
        .unwrap_err();
    assert!(err.is(SAE_007));
}

#[tokio::test]
async fn rejects_ledger_overflow() {
    assert!(
        LedgerValidity::Ledgers(1)
            .resolve(&latest(u32::MAX))
            .await
            .unwrap_err()
            .is(SAE_002)
    );
}

#[tokio::test]
async fn rejects_signer_address_substitution() {
    let signers = Signers::default().with_auth(Custom::WrongAddress);
    let err = sign_auth_entries(&[entry()], &unavailable(), &signers, TESTNET, until(123))
        .await
        .unwrap_err();
    assert!(err.is(SAE_007));
}

#[tokio::test]
async fn rejects_an_added_sub_invocation() {
    let signers = Signers::default().with_auth(Custom::WrongInvocation);
    let err = sign_auth_entries(&[entry()], &unavailable(), &signers, TESTNET, until(123))
        .await
        .unwrap_err();
    assert!(err.is(SAE_007));
}

#[tokio::test]
async fn rejects_a_signer_extending_the_ledger_window() {
    let signers = Signers::default().with_auth(Custom::WrongExpiration);
    let err = sign_auth_entries(&[entry()], &unavailable(), &signers, TESTNET, until(123))
        .await
        .unwrap_err();
    assert!(err.is(SAE_007));
}
