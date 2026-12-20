use colibri::{LocalSigner, Result};
fn main() -> Result<()> {
    let message = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "Signed with Colibri".to_owned());
    let signer = LocalSigner::generate_random();
    let signature = signer.sign_message(&message)?;
    assert!(signer.verify_message(&message, signature));
    println!("Signature verified for {}", signer.public_key());
    Ok(())
}
