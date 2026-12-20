//! Negative cases. Compile with check.py, which checks the exact
//! compiler diagnostic for every marked expression independently.
#![allow(unused)]
use stellar_colibri::plugins::ChannelLimits;
use stellar_colibri::{
    processes::{self, Simulation},
    signer::*,
    steps::*,
    xdr::{Operation, TransactionEnvelope},
    *,
};

fn contract_id_requires_async_factory(client: Client, id: &str) {
    StellarAssetContract::new(client, id); // expect E0061
}
fn asset_code_requires_issuer(client: Client) {
    StellarAssetContract::new(client, "USD"); // expect E0061
}
fn threshold_discriminants_are_constants() {
    let _: auth::OperationThreshold = || panic!("getter"); // expect E0308
}
fn ledger_constructors_exclusive(n: &NetworkConfig, rpc: RpcClient) {
    LedgerEntries::new(n, rpc); // expect E0061
}
fn classic_requires_client() {
    ClassicTransactionPipeline::new(); // expect E0061
}
fn invocation_requires_client() {
    InvokeContractPipeline::new(); // expect E0061
}
fn read_requires_client() {
    ReadFromContractPipeline::new(); // expect E0061
}
fn missing_enforcement_transaction(authorized_operation: Operation, settings: Assembly) {
    AssembleForEnforcementInput {
        // expect E0063
        authorized_operation,
        settings,
    };
}
fn missing_authorized_operation(transaction: TransactionEnvelope, settings: Assembly) {
    AssembleForEnforcementInput { transaction, settings }; // expect E0063
}
fn missing_recording_settings(transaction: TransactionEnvelope, authorized_operation: Operation) {
    AssembleForEnforcementInput {
        // expect E0063
        transaction,
        authorized_operation,
    };
}
fn null_enforcement_assembly() {
    let _: AssembleForEnforcementInput = None; // expect E0308
}
fn null_assembly() {
    let _: AssembleTransactionInput = None; // expect E0308
}
fn missing_assembly_base(settings: Assembly) {
    AssembleTransactionInput { settings }; // expect E0063
}
fn null_transaction_builder() {
    let _: BuildTransactionInput = None; // expect E0308
}
fn missing_enforcement_base(recording: Simulation, rpc: RpcClient) {
    EnforceSimulationInput { recording, rpc }; // expect E0063
}
fn missing_recording(transaction: TransactionEnvelope, rpc: RpcClient) {
    EnforceSimulationInput { transaction, rpc }; // expect E0063
}
fn missing_enforcement_rpc(transaction: TransactionEnvelope, recording: Simulation) {
    EnforceSimulationInput { transaction, recording }; // expect E0063
}
fn null_enforcement() {
    let _: EnforceSimulationInput = None; // expect E0308
}
fn null_signing_requirements() {
    processes::envelope_signing_requirements(None); // expect E0308
}
fn fake_fee_source(tx: &mut xdr::FeeBumpTransaction) {
    tx.fee_source = "FAULTY"; // expect E0308
}
fn fake_source(tx: &mut xdr::Transaction) {
    tx.source_account = "FAULTY"; // expect E0308
}
fn missing_send_tx(client: Client, options: SendOptions) {
    SendTransactionInput { client, options }; // expect E0063
}
fn missing_auth(rpc: &RpcClient) {
    processes::sign_auth_entries(None, rpc, &Signers::default(), "net", Default::default()); // expect E0308
}
fn missing_auth_rpc(signers: &Signers) {
    processes::sign_auth_entries(&[], None, signers, "net", Default::default()); // expect E0308
}
fn missing_auth_signers(rpc: &RpcClient) {
    processes::sign_auth_entries(&[], rpc, None, "net", Default::default()); // expect E0308
}
fn missing_passphrase(rpc: &RpcClient, signers: &Signers) {
    processes::sign_auth_entries(&[], rpc, signers, None, Default::default()); // expect E0308
}
fn null_signing_input() {
    let _: SignEnvelopeInput = None; // expect E0308
}
fn null_bump_input() {
    let _: WrapFeeBumpInput = None; // expect E0308
}
fn null_inner_transaction(source: AccountId) {
    stellar_colibri::wrap_fee_bump(None, source, 100); // expect E0308
}
fn missing_bump_source(transaction: TransactionEnvelope, base_fee: u64) {
    WrapFeeBumpInput { transaction, base_fee }; // expect E0063
}
fn missing_bump_fee(transaction: TransactionEnvelope, fee_source: MuxedAccount) {
    WrapFeeBumpInput {
        // expect E0063
        transaction,
        fee_source,
    };
}
fn preimage_requires_bytes() {
    HashXSigner::from_preimage(123_u64); // expect E0277
}
fn released_channel_cannot_be_released_again(lease: plugins::ChannelLease) {
    drop(lease);
    drop(lease); // expect E0382
}
fn signing_capabilities_are_required() {
    let _: &dyn MessageSigner = &(); // expect E0277
}
fn hash_requires_bytes() {
    PreAuthorizedTransactionSigner::from_hash(123_u64); // expect E0277
}
fn transaction_digest_has_fixed_width(tx: &impl SignableTransaction) {
    let _: Result<[u8; 31]> = tx.digest("network"); // expect E0308
}
fn payload_requires_bytes(signer: LocalSigner) {
    Ed25519SignedPayloadSigner::from_payload(signer, 123_u64); // expect E0277
}
fn restrict_container_identifier() {
    let mut opts = stellar_colibri_testkit::QuickstartOptions::default();
    opts.container_name = 77; // expect E0308
}
fn contract_credential_requires_authorizer() {
    webauth::Sep45Credentials::new(); // expect E0061
}
fn contract_auth_does_not_accept_unsigned_submission(client: Sep45Client, challenge: webauth::Sep45Challenge) {
    client.submit_challenge(&challenge); // expect E0308
}
fn method_cannot_use_classic_account(id: AccountId) {
    webauth::Sep45Request::new(id); // expect E0308
}
fn passphrase_is_a_string(verification: &mut webauth::Sep45Verification) {
    verification.server.network_passphrase = 7; // expect E0308
}
fn domain_credential_must_be_an_auth_entry_signer(opts: webauth::Sep45Credentials) {
    opts.with_domain_signer(&7u8); // expect E0277
}
#[path = "../generated/demo/mod.rs"]
mod demo;
#[path = "../generated/mixed/mod.rs"]
mod mixed;
#[path = "../generated/constructor/src/lib.rs"]
mod constructor;

fn wrong_counter_input(c: &demo::Counter) {
    c.increment(false); // expect E0308
}
fn missing_counter_input(c: &demo::Counter) {
    c.increment(); // expect E0061
}
fn unexpected_counter_input(c: &demo::Counter) {
    c.summary(3); // expect E0061
}
async fn wrong_summary_output(c: &demo::Counter) {
    let _: Result<u32> = c.summary().read().await; // expect E0308
}
fn wrong_named_field() {
    let _ = demo::methods::IncrementArgs { value: 7 }; // expect E0560
}
fn wrong_event_topic() {
    let _ = demo::events::CountChangedTopics { action: Some(3_u32) }; // expect E0308
}
fn wrong_event_field(e: demo::events::CountChanged) {
    let _: String = e.action; // expect E0308
}
fn wrong_optional_input(c: &mixed::LocalSigner) {
    c.composed(Some((vec![7], Some(false)))); // expect E0308
}
fn constructor_is_not_a_method(c: &constructor::ObjectClient) {
    c.constructor(4); // expect E0599
}
fn no_constructor_convenience() {
    let _ = constructor::colibri::LocalSigner::generate_random(); // expect E0433
}
use stellar_colibri_verify::{BuildVerificationPipelineDependencies, ContractBuildVerifierOptions};
fn required_target(mut dependencies: BuildVerificationPipelineDependencies) {
    dependencies.target_resolver = None; // expect E0308
}
fn required_source(mut dependencies: BuildVerificationPipelineDependencies) {
    dependencies.source_provider = None; // expect E0308
}
fn required_image(mut dependencies: BuildVerificationPipelineDependencies) {
    dependencies.image_resolver = None; // expect E0308
}
fn required_image_policy(mut dependencies: BuildVerificationPipelineDependencies) {
    dependencies.policy.image = None; // expect E0308
}
fn required_command_policy(mut dependencies: BuildVerificationPipelineDependencies) {
    dependencies.policy.command = None; // expect E0308
}
fn required_option_policy(mut dependencies: BuildVerificationPipelineDependencies) {
    dependencies.policy.options = None; // expect E0308
}
fn required_extractor(mut dependencies: BuildVerificationPipelineDependencies) {
    dependencies.archive_extractor = None; // expect E0308
}
fn required_runner(mut dependencies: BuildVerificationPipelineDependencies) {
    dependencies.runner = None; // expect E0308
}
fn required_collector(mut dependencies: BuildVerificationPipelineDependencies) {
    dependencies.artifact_collector = None; // expect E0308
}
fn required_network_flag(mut dependencies: BuildVerificationPipelineDependencies) {
    dependencies.allow_build_network = None; // expect E0308
}
fn required_limits(mut dependencies: BuildVerificationPipelineDependencies) {
    dependencies.runtime.limits = None; // expect E0308
}
fn boolean_network_flag(mut options: ContractBuildVerifierOptions) {
    options.allow_build_network = "yes"; // expect E0308
}
fn boolean_logger_flag(mut options: ContractBuildVerifierOptions) {
    options.strict_logger = 1; // expect E0308
}
fn negative_concurrency(mut limits: ChannelLimits) {
    limits.concurrency = Some(-1); // expect E0600
}
fn fractional_concurrency(mut limits: ChannelLimits) {
    limits.concurrency = Some(1.5); // expect E0308
}
fn nan_concurrency(mut limits: ChannelLimits) {
    limits.concurrency = Some(f64::NAN); // expect E0308
}
fn infinite_concurrency(mut limits: ChannelLimits) {
    limits.concurrency = Some(f64::INFINITY); // expect E0308
}
fn negative_max_pending(mut limits: ChannelLimits) {
    limits.max_pending = Some(-1); // expect E0600
}
fn fractional_max_pending(mut limits: ChannelLimits) {
    limits.max_pending = Some(1.5); // expect E0308
}
fn nan_max_pending(mut limits: ChannelLimits) {
    limits.max_pending = Some(f64::NAN); // expect E0308
}
fn infinite_max_pending(mut limits: ChannelLimits) {
    limits.max_pending = Some(f64::INFINITY); // expect E0308
}
