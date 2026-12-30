//! Create a minimal account fixture and inspect its stored XDR.
use colibri_examples::ExampleResult;
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{
    StellarEnv,
    xdr::{LedgerEntryData, LedgerKey, LedgerKeyAccount},
};

fn main() -> ExampleResult {
    let env = StellarEnv::new();
    let id = LocalSigner::from_seed([4; 32]).public_key();
    let minimum = 2 * i64::from(env.header().base_reserve);
    assert_eq!(env.balance(&id), None);
    assert!(env.create_account(&id, minimum - 1).is_err());

    let account = env.create_account(&id, minimum)?;
    assert!(env.create_account(&id, minimum).is_err());
    // Friendbot-style setup is idempotent. It never tops up this fixture.
    assert_eq!(env.fund(&id)?.balance, minimum);
    let key = LedgerKey::Account(LedgerKeyAccount { account_id: id });
    let stored = env.entry(&key).ok_or("Missing account entry")?;
    assert_eq!(stored.data, LedgerEntryData::Account(account));
    assert_eq!(stored.last_modified_ledger_seq, env.header().ledger_seq);
    println!("The empty account has a reserve of {minimum} stroops");
    Ok(())
}
