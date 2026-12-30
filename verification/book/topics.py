"""Editorial links between task guides and the API families they demonstrate."""
from extract import CRATES

# Guide slug, title, modules. Empty suffix selects the crate root.
CHAPTERS = [
    ("Build your first client", [
        ("start", "Install the SDK and run a local program", "runtime"),
        ("networks", "Connect a client and fund a test account", "runtime.client runtime.network runtime.friendbot"),
        ("transport", "Use RPC directly or inject a transport", "runtime.rpc runtime.http"),
        ("errors", "Diagnose failures and decide when to retry", "runtime.error runtime.error.codes"),
    ]),
    ("Represent Stellar data", [
        ("accounts", "Accounts, addresses and muxed recipients", "runtime.account runtime.strkey runtime.helpers"),
        ("amounts", "Amounts, precision and rounding", "runtime.amount"),
        ("encoding", "XDR, validation and diagnostic data", "runtime.wire runtime.wire.diagnostics runtime.validation"),
        ("values", "Typed values, dynamic maps and specifications", "runtime.values runtime.spec"),
        ("cache", "Control metadata caching", "runtime.memoize"),
    ]),
    ("Move assets", [
        ("payments", "Build a payment and follow its receipt", "runtime.transaction"),
        ("assets", "Classic assets, trustlines and token contracts", "runtime.asset"),
        ("signing", "Choose a signer and inspect authorization", "runtime.signer runtime.auth"),
        ("fees", "Fee policies and Soroban resources", "runtime.resources"),
        ("claims", "Claimable balances and sponsored reserves", "runtime.claimable_balance runtime.sponsorship"),
        ("markets", "Offers, exact prices and liquidity pools", "runtime.markets"),
    ]),
    ("Call contracts", [
        ("contracts", "Read, simulate and invoke a contract", "runtime.contract"),
        ("deploy", "Deploy code and inspect an interface", "runtime.interface runtime.interface.standards"),
        ("events", "Filter events and decode their payloads", "runtime.event runtime.event.sac runtime.event.sep41 runtime.contract.events"),
    ]),
    ("Customize execution", [
        ("pipelines", "Change a pipeline with Convee", "runtime.pipelines runtime.pipelines.connectors runtime.steps"),
        ("processes", "Run individual transaction processes", "runtime.processes"),
        ("plugins", "Sponsor fees, require memos and lease channels", "runtime.plugins runtime.plugins.channel"),
    ]),
    ("Read the ledger", [
        ("ledger", "Read current state and expiration ledgers", "runtime.ledger runtime.ledger.keys"),
        ("history", "Parse closed ledgers and operation IDs", "runtime.ledger_parser runtime.toid"),
        ("streams", "Stream, checkpoint and resume", "runtime.streamer"),
    ]),
    ("Discover and authenticate", [
        ("discovery", "Discover an anchor and its endpoints", "runtime.sep1"),
        ("webauth", "Authenticate with SEP-10 or SEP-45", "runtime.webauth runtime.webauth.sep10 runtime.webauth.sep45"),
        ("identicons", "Create and style an identicon", "runtime.identicon"),
    ]),
    ("Test on an in-memory Stellar network", [
        ("environment", "Test applications on an in-memory ledger", "testkit.env"),
        ("environment-accounts", "Create accounts and inspect ledger entries", ""),
        ("environment-time", "Advance time, close ledgers and run a timer", ""),
        ("environment-forks", "Fork a ledger and isolate test cases", ""),
        ("environment-snapshots", "Save and replay a checkpoint", ""),
        ("environment-submission", "Admit, queue and confirm a transaction", ""),
        ("environment-classic", "Test classic operations and rollback", ""),
        ("environment-networks", "Choose a preset or import network settings", ""),
        ("environment-fees", "Set prices and reproduce a surge", ""),
        ("environment-contracts", "Simulate and measure a contract call", ""),
        ("environment-archive", "Expire, extend and restore contract storage", ""),
        ("environment-rpc", "Connect a backend through RPC or Wasm", ""),
        ("environment-recovery", "Recover a submission after a lost response", ""),
        ("environment-history", "Page through receipts, ledgers and events", ""),
        ("environment-parity", "Compare a replay with Stellar Core", ""),
    ]),
    ("Run Quickstart and record tests", [
        ("quickstart", "Start, share and remove Stellar Quickstart", "testkit testkit.image_tags"),
        ("recorder", "Record tests and inspect execution evidence", "testkit.recorder testkit.recorder.cli"),
    ]),
    ("Generate typed clients", [
        ("bindings", "Generate a module or a Cargo package", "bindings bindings.cli"),
        ("generated", "Call generated methods and handle ABI changes", ""),
    ]),
    ("Verify a build", [
        ("verification", "Choose a target and a verification recipe", "verifier verifier.core verifier.providers verifier.providers.target"),
        ("isolation", "Limit source, image and Docker access", "verifier.core.policy verifier.archive verifier.providers.source verifier.providers.image verifier.runners"),
        ("evidence", "Select an artifact and interpret the report", "verifier.artifacts verifier.reporting verifier.cli"),
        ("stages", "Customize the verification pipeline", "verifier.pipelines verifier.pipelines.connectors verifier.steps verifier.processes"),
    ]),
]

GUIDES = {slug: title for _, group in CHAPTERS for slug, title, _ in group}
# Keep guides without their own Rust module discoverable from the shared API.
RELATED_GUIDES = {
    "stellar_colibri_testkit::env": [slug for slug in GUIDES if slug.startswith("environment-")],
    "stellar_colibri_bindgen": ["generated"],
}
MODULES = {}
for _, group in CHAPTERS:
    for slug, _, paths in group:
        for key in paths.split():
            package, *suffix = key.split(".")
            crate = next(name for name in CRATES if CRATES[name] == package)
            MODULES["::".join([crate, *suffix])] = slug


IMPORTS = {
    "AccountId": "An Ed25519 account ID in XDR. Use this for an unmuxed account key.",
    "Address": "Soroban account or contract address in XDR. Check its discriminant before extracting an ID.",
    "Asset": "Classic asset union for native XLM and issued credit assets.",
    "ContractId": "A 32-byte contract identity. A code hash identifies different data.",
    "MuxedAccount": "Transaction source or destination that can carry a routing ID.",
    "ScVal": "The tagged XDR value passed across a Soroban contract boundary.",
    "StrKey": "Parse the encoded key and match the resulting address or signer variant.",
    "ClaimableBalanceId": "Tagged ledger identifier for a claimable balance.",
    "Ed25519PublicKey": "Text codec for the public key of an ordinary Stellar account.",
    "LiquidityPoolId": "Protocol pool identifier used by ledger keys and pool operations.",
    "MuxedAddress": "Text encoding of an Ed25519 key and a 64-bit routing ID.",
    "PreAuthTx": "Encoded hash of the exact transaction preauthorized by an account.",
    "SecretSeed": "Secret Ed25519 seed encoding. Keep it out of client logs and responses.",
    "Sha256Hash": "Encoded HashX signer identity. Supply the preimage separately when signing.",
    "SignedPayload": "Encoded signer identity carrying a public key and a payload.",
    "SignerKey": "XDR union of signer identities used in account thresholds.",
    "BigInt": "Arbitrary-precision signed integer for decimal conversion before choosing a wire width.",
    "async_trait": "Attribute for implementing asynchronous provider traits used through trait objects.",
    "convee": "The pipeline engine used by the SDK. Import its step and plugin builders here.",
    "xdr": "The protocol types used in SDK signatures. Use this module to keep wire types compatible.",
    "HeaderMap": "Multi-value HTTP request and response headers.",
    "Method": "HTTP verb of a transport request.",
    "header": "Header constants and checked header values for custom transports.",
    "Url": "Parsed service location. Apply the network’s endpoint policy before sending a request.",
    "SigningKey": "Local Ed25519 signing material. Treat copies and exports as secrets.",
    "CancellationToken": "Clones share a cancellation signal. Cancel to tell an in-flight operation to stop.",
    "LedgerBounds": "Ledger sequence interval constraining transaction validity.",
    "Memo": "Transaction-level memo union. Select one supported arm before signing.",
    "Operation": "One operation body with an optional source account.",
    "OperationBody": "Protocol union that determines the operation and its payload.",
    "Preconditions": "Validity conditions, including the V2 bounds and extra signer form.",
    "TimeBounds": "Transaction validity window in Unix seconds.",
    "TransactionEnvelope": "Signed or unsigned wire envelope, including fee-bump and legacy forms.",
    "Value": "Dynamic JSON input for validation before conversion to typed values.",
    "Duration": "Soroban duration expressed in seconds.",
    "TimePoint": "Soroban timestamp expressed in Unix seconds.",
    "I256": "Signed 256-bit native integer for the corresponding Soroban value.",
    "U256": "Unsigned 256-bit native integer for the corresponding Soroban value.",
    "ScAddress": "Soroban address union used by token calls and authorization entries.",
    "ScError": "Tagged Soroban error with a contract code or host error category.",
    "ScErrorCode": "Protocol error code used by host error categories.",
}
