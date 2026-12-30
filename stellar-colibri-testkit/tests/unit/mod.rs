use super::*;
use OperationBody as Op;
use OperationResultTr as R;
use TransactionResultResult as Tr;
use stellar_colibri::LocalSigner;

mod core_v30;
mod frozen;
mod profiles;
mod queue;
mod settings;
mod surge;

pub(super) fn env() -> StellarEnv {
    with(EnvConfig::default())
}
fn with(mut cfg: EnvConfig) -> StellarEnv {
    cfg.timestamp = 1_700_000_000;
    let e = StellarEnv::with_config(cfg).unwrap();
    for n in 1..=4 {
        e.fund(&id(n)).unwrap();
    }
    e
}
fn key(n: u8) -> LocalSigner {
    LocalSigner::from_seed([n; 32])
}
fn id(n: u8) -> AccountId {
    key(n).public_key()
}
fn pk(n: u8) -> Uint256 {
    let PublicKey::PublicKeyTypeEd25519(pk) = id(n).0;
    pk
}
fn account(e: &StellarEnv, n: u8) -> AccountEntry {
    e.state().book.account(&id(n)).unwrap()
}
fn seq(e: &StellarEnv, n: u8) -> i64 {
    account(e, n).seq_num.0
}
fn op(body: Op) -> Operation {
    Operation {
        body,
        source_account: None,
    }
}
fn from(n: u8, body: Op) -> Operation {
    Operation {
        body,
        source_account: Some(id(n).into()),
    }
}
fn pay(to: u8, asset: Asset, amount: i64) -> Op {
    Op::Payment(PaymentOp {
        destination: id(to).into(),
        asset,
        amount,
    })
}
pub(super) fn xlm(to: u8, amount: i64) -> Op {
    pay(to, Asset::Native, amount)
}
fn build(e: &StellarEnv, n: u8, ops: Vec<Operation>) -> Transaction {
    Transaction {
        source_account: id(n).into(),
        seq_num: SequenceNumber(seq(e, n) + 1),
        fee: e.config().base_fee * ops.len() as u32,
        operations: ops.try_into().unwrap(),
        ..Default::default()
    }
}
fn unsigned(tx: Transaction) -> TransactionEnvelope {
    TransactionEnvelope::Tx(TransactionV1Envelope {
        tx,
        ..Default::default()
    })
}
fn sign(e: &StellarEnv, mut t: TransactionEnvelope, signers: &[u8]) -> TransactionEnvelope {
    for &n in signers {
        t = key(n).sign_envelope(&t, &e.config().passphrase).unwrap();
    }
    t
}
fn signed(e: &StellarEnv, n: u8, b: Op) -> TransactionEnvelope {
    sign(e, unsigned(build(e, n, vec![op(b)])), &[n])
}
fn run(e: &StellarEnv, n: u8, body: Op) -> Receipt {
    e.execute(signed(e, n, body)).unwrap()
}
fn multi(e: &StellarEnv, ns: &[u8], ops: Vec<Operation>) -> Receipt {
    e.execute(sign(e, unsigned(build(e, ns[0], ops)), ns))
        .unwrap()
}
pub(super) fn ok(e: &StellarEnv, n: u8, body: Op) -> Receipt {
    let r = run(e, n, body);
    assert!(r.is_success(), "{:?}", r.result);
    r
}
fn failed(e: &StellarEnv, n: u8, body: Op) -> R {
    let r = run(e, n, body);
    let Tr::TxFailed(ops) = r.result.result else {
        panic!("expected op failure, got {:?}", r.result)
    };
    let OperationResult::OpInner(f) = &ops[0] else {
        panic!("unexpected result {ops:?}")
    };
    f.clone()
}
fn rejected(e: &StellarEnv, t: TransactionEnvelope, code: Tr) {
    let a = e.submit(t).unwrap();
    let Admission::Error(_, result) = a else {
        panic!("{a:?}")
    };
    assert_eq!(result.result, code)
}
fn fixture(data: LedgerEntryData) -> LedgerEntry {
    LedgerEntry {
        data,
        ..Default::default()
    }
}
pub(super) fn contract_data(durability: ContractDataDurability) -> LedgerEntry {
    fixture(LedgerEntryData::ContractData(ContractDataEntry {
        contract: ScAddress::Contract(ContractId(Hash([1; 32]))),
        key: ScVal::U32(1),
        val: ScVal::I32(42),
        durability,
        ..Default::default()
    }))
}
fn setting(e: &StellarEnv, id: ConfigSettingId) -> ConfigSettingEntry {
    e.state().book.setting(id).unwrap().clone()
}
mod accounts;
mod authorization;
fn create(n: u8, balance: i64) -> Op {
    Op::CreateAccount(CreateAccountOp {
        destination: id(n),
        starting_balance: balance,
    })
}
fn data(value: Option<u8>) -> Op {
    Op::ManageData(ManageDataOp {
        data_name: String64("role".try_into().unwrap()),
        data_value: value.map(|x| DataValue(vec![x].try_into().unwrap())),
    })
}
fn data_key(n: u8) -> LedgerKey {
    LedgerKeyData {
        account_id: id(n),
        data_name: String64("role".try_into().unwrap()),
    }
    .into()
}
fn set_flags(bits: u32) -> Op {
    Op::SetOptions(SetOptionsOp {
        set_flags: Some(bits),
        ..Default::default()
    })
}
fn signer(key: SignerKey, weight: u32) -> Op {
    Op::SetOptions(SetOptionsOp {
        signer: Some(Signer { key, weight }),
        ..Default::default()
    })
}
fn begin(n: u8) -> Op {
    Op::BeginSponsoringFutureReserves(BeginSponsoringFutureReservesOp {
        sponsored_id: id(n),
    })
}
fn revoke(k: LedgerKey) -> Op {
    Op::RevokeSponsorship(RevokeSponsorshipOp::LedgerEntry(k))
}
fn first(r: &Receipt) -> R {
    let Tr::TxSuccess(ops) = &r.result.result else {
        panic!("{:?}", r.result)
    };
    let OperationResult::OpInner(op) = &ops[0] else {
        panic!()
    };
    op.clone()
}
fn execution(e: &StellarEnv) -> tx::Execution {
    tx::Execution {
        book: e.state().book.clone(),
        sponsors: Default::default(),
        tx: Transaction::default(),
        index: 0,
        network: [2; 32],
        seed: [4; 32],
        events: vec![],
        diagnostics: vec![],
        value: None,
        costs: Default::default(),
    }
}
mod assets;
mod claims;
fn usd() -> Asset {
    Asset::CreditAlphanum4(AlphaNum4 {
        asset_code: AssetCode4(*b"USD\0"),
        issuer: id(1),
    })
}
fn eur() -> Asset {
    Asset::CreditAlphanum12(AlphaNum12 {
        asset_code: AssetCode12(*b"EUROTOKEN\0\0\0"),
        issuer: id(1),
    })
}
fn line(asset: Asset) -> TrustLineAsset {
    match asset {
        Asset::Native => TrustLineAsset::Native,
        Asset::CreditAlphanum4(c) => TrustLineAsset::CreditAlphanum4(c),
        Asset::CreditAlphanum12(c) => TrustLineAsset::CreditAlphanum12(c),
    }
}
fn change(asset: Asset, limit: i64) -> Op {
    let line = match asset {
        Asset::Native => ChangeTrustAsset::Native,
        Asset::CreditAlphanum4(c) => ChangeTrustAsset::CreditAlphanum4(c),
        Asset::CreditAlphanum12(c) => ChangeTrustAsset::CreditAlphanum12(c),
    };
    Op::ChangeTrust(ChangeTrustOp { line, limit })
}
fn key_line(n: u8, asset: TrustLineAsset) -> LedgerKey {
    LedgerKeyTrustLine {
        account_id: id(n),
        asset,
    }
    .into()
}
fn trustline(e: &StellarEnv, n: u8, asset: TrustLineAsset) -> TrustLineEntry {
    let LedgerEntryData::Trustline(t) = e.entry(&key_line(n, asset)).unwrap().data else {
        panic!()
    };
    t
}
fn credit(e: &StellarEnv, n: u8, a: Asset) -> i64 {
    trustline(e, n, line(a)).balance
}
fn allow(n: u8, asset: Asset, authorize: u32) -> Op {
    let asset = match asset {
        Asset::CreditAlphanum4(a) => AssetCode::CreditAlphanum4(a.asset_code),
        Asset::CreditAlphanum12(a) => AssetCode::CreditAlphanum12(a.asset_code),
        _ => panic!(),
    };
    Op::AllowTrust(AllowTrustOp {
        asset,
        trustor: id(n),
        authorize,
    })
}
fn flags(n: u8, clear_flags: u32, set_flags: u32) -> Op {
    Op::SetTrustLineFlags(SetTrustLineFlagsOp {
        trustor: id(n),
        asset: usd(),
        clear_flags,
        set_flags,
    })
}
fn issue(e: &StellarEnv, n: u8, asset: Asset, amount: i64) {
    ok(e, n, change(asset.clone(), 1_000_000_000));
    ok(e, 1, pay(n, asset, amount));
}
mod limits;
mod markets;
fn install(e: &StellarEnv, a: AccountEntry) {
    e.put_entry(fixture(LedgerEntryData::Account(a)), None)
        .unwrap()
}
fn replace_ext(e: &StellarEnv, n: u8, ext: AccountEntryExtensionV2) {
    let mut a = account(e, n);
    tx::extension(&mut a, ext);
    install(e, a)
}
mod contracts;
mod transport;
mod web_api;
mod wire;
