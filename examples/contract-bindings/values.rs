use colibri_examples::ExampleResult;
use example_counter::{
    colibri::{SorobanValue, wire},
    types::{CounterStatus, CounterSummary},
};

fn main() -> ExampleResult {
    // Each contract type is a native Rust value. The compiler checks the field types.
    let summary = CounterSummary {
        count: 7,
        status: CounterStatus::Counting,
    };
    println!("Plain value {summary:?}");

    // The generated codec encodes struct fields in contract order and preserves exact XDR widths.
    let encoded = summary.to_scval()?;
    println!("ScVal in base64 {}", wire::base64(&encoded)?);
    let decoded = CounterSummary::from_scval(&encoded)?;
    println!(
        "Decoded count {} with status {:?}",
        decoded.count, decoded.status
    );
    assert_eq!(decoded, summary);

    // Type validity is distinct from contract policy. The errors lesson asks the guest to increment by zero.
    let zero = 0_u32.to_scval()?;
    println!("Valid u32, invalid increment {zero:?}");
    Ok(())
}
