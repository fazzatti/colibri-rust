//! Decide which code should observe your test's writes.
use colibri_examples::ExampleResult;
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::StellarEnv;

fn main() -> ExampleResult {
    let original = StellarEnv::new();
    let owner = LocalSigner::from_seed([1; 32]).public_key();
    let newcomer = LocalSigner::from_seed([2; 32]).public_key();
    let initial = original.fund(&owner)?.balance;

    let observer = original.clone();
    let branch = original.fork();
    assert_eq!(branch.balance(&owner), Some(initial));

    branch.create_account(&newcomer, 30_000_000)?;
    assert_eq!(branch.balance(&newcomer), Some(30_000_000));
    assert_eq!(original.balance(&newcomer), None);

    // The observer writes through to the original. The fork keeps its own entry.
    observer.create_account(&newcomer, 50_000_000)?;
    assert_eq!(original.balance(&newcomer), Some(50_000_000));
    assert_eq!(branch.balance(&newcomer), Some(30_000_000));
    println!("The original holds 5 XLM for the newcomer. The fork holds 3 XLM.");
    Ok(())
}
