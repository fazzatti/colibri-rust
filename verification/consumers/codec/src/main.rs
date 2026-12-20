use colibri::{Result, SorobanValue, Symbol};
type Quote = (Symbol, i128, Option<Vec<u32>>);
fn main() -> Result<()> {
    let text = std::env::args().nth(1).unwrap_or_else(|| "USD".to_owned());
    let data = (Symbol::new(&text)?, i128::MAX, Some(vec![0, 1, u32::MAX]));
    let encoded = data.to_base64()?;
    assert_eq!(Quote::from_base64(&encoded)?, data);
    println!("{} bytes of base64 XDR", encoded.len());
    Ok(())
}
