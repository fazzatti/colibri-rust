use colibri_examples::ExampleResult;
use stellar_colibri::{Asset, LocalSigner, StellarPrice, asset::issued_asset};

fn main() -> ExampleResult {
    // This example is offline. A public key distinguishes our sample currency from other issuers.
    let issuer = LocalSigner::generate_random();
    let demo = issued_asset("PRICE", issuer.public_key())?;
    let xlm = Asset::Native;

    // Stellar stores prices as exact ratios of signed 32-bit integers.
    let decimal = StellarPrice::from_decimal("1.25")?;
    println!("Exact ratio for 1.25 is {:?}", decimal.ratio());

    // Three units of the base asset for two XLM means a quote of 2/3 XLM per PRICE.
    let ratio = StellarPrice::from_amounts("3", "2")?;
    println!("{}", ratio.describe(&demo, &xlm));

    // Switch the quote direction by exchanging numerator and denominator.
    let inverse = ratio.invert();
    println!("Exact inverse {inverse}");
    println!("2/3 compared with 1.25 is {:?}", ratio.cmp(&decimal));
    assert_eq!(inverse.ratio(), (3, 2));
    Ok(())
}
