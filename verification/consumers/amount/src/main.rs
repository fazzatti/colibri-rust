use colibri::{Amount, Result};

fn main() -> Result<()> {
    let text = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "123.4567890".to_owned());
    let amount: Amount = text.parse()?;
    assert_eq!(Amount::from_stroops(amount.stroops())?, amount);
    println!("{} stroops", amount.stroops());
    Ok(())
}
