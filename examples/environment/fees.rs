//! Override the inclusion floor and CPU price, then check atomic rejection of a bad schedule.
use colibri_examples::ExampleResult;
use stellar_colibri_testkit::env::StellarEnv;

fn main() -> ExampleResult {
    let env = StellarEnv::new();
    let original = env.fees();
    env.set_base_fee(250);
    let mut rates = env.fees();
    assert_eq!(rates.base, 250);
    assert_eq!(rates.instructions, original.instructions);

    rates.instructions *= 2;
    env.set_fees(&rates)?;
    assert_eq!(env.fees(), rates);
    let mut bad = rates.clone();
    bad.base = 300;
    bad.read_entry = -1;
    assert!(env.set_fees(&bad).is_err());
    assert_eq!(env.fees(), rates);
    assert_eq!(env.header().base_fee, 250);
    println!(
        "The base fee is 250 stroops. The CPU price is {} stroops per 10,000 instructions.",
        rates.instructions
    );
    env.set_fees(&original)?;
    assert_eq!(env.fees(), original);
    Ok(())
}
