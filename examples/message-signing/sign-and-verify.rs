use colibri_examples::ExampleResult;
use stellar_colibri::{LocalSigner, signer::verify_message};

fn main() -> ExampleResult {
    // A SEP-53 message signature is independent of a Stellar network and has no transaction fee.
    let signer = LocalSigner::generate_random();
    let message = "Colibri example: I approve document revision 42.";
    let signature = signer.sign_message(message)?;

    // A verifier only needs the public key, original bytes and signature.
    let account = signer.public_key();
    let original = verify_message(&account, message.as_bytes(), &signature);
    println!("Public key {account}");
    println!("Original message verifies {original}");

    // Even a small edit changes the digest.
    let changed = format!("{message} changed");
    let edited = verify_message(&account, changed.as_bytes(), &signature);
    println!("Changed message verifies {edited}");
    assert!(original);
    assert!(!edited);
    Ok(())
}
