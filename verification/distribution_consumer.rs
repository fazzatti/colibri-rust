use colibri::{Amount, Result, Spec};
use stellar_colibri_bindgen::generate_bindings;
use stellar_colibri_testkit::{ExecutionRecorder, QuickstartOptions, StellarQuickstart};
use stellar_colibri_verify::compare_wasm_bytes;

fn main() -> Result<()> {
    let env = stellar_colibri_testkit::env::StellarEnv::new();
    let id = colibri::LocalSigner::from_seed([4; 32]).public_key();
    let account = env.fund(&id).expect("fund local account");
    assert_eq!(env.fork().balance(&id), Some(account.balance));

    let recorder = ExecutionRecorder::default();
    let observer = recorder.observer("consumer.rs");
    let amount = observer.capture_sync("payment", || "1.25".parse::<Amount>())?;
    assert_eq!(amount.stroops(), 12_500_000);
    assert_eq!(recorder.report().records.len(), 1);

    // No Docker access or shared network is required to use the recorder.
    let _new_network = StellarQuickstart::with_options;
    assert!(!QuickstartOptions::default().container_name.is_empty());
    let wasm = include_bytes!("counter.wasm");
    let spec = Spec::from_wasm(wasm)?;
    let generated = generate_bindings(&spec, &Default::default())?;
    assert!(!generated.files.is_empty());
    assert!(compare_wasm_bytes(wasm, wasm));
    assert!(!compare_wasm_bytes(wasm, &wasm[1..]));
    println!("Used all four distributions through their public APIs.");
    Ok(())
}
