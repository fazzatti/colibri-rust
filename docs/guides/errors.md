# Diagnose failures and decide when to retry

Handle a failure at the boundary where you know what already happened. Most runtime calls return `Result<T>` with a `ColibriError`. The typed constants in [the code catalog](../reference/runtime/error-codes.md) distinguish failures even if their messages change.

## Branch on a known condition

```rust
use stellar_colibri::{Amount, error::codes::AMNT_002};

fn main() {
    let err = "1.00000001".parse::<Amount>().unwrap_err();
    assert!(err.is(AMNT_002));
    assert_eq!(AMNT_002.condition, "EXCESS_PRECISION");
}
```

Suggest a smaller number of decimal places for this input. Repeating the same parse cannot help. Use `ErrorCode::lookup` for a code received as text. Keep a fallback for a newer or application-defined code. `ErrorCode::error` creates a contextual failure, `caused_by` retains an underlying Rust error and `data` adds structured input.

## Decide whether to retry

| Last known outcome | What to keep | Next action |
| --- | --- | --- |
| Input rejected | Field and code | Correct the value before building |
| Read failed before a response | Request, ledger range and cursor | Retry a transient read within a bounded budget |
| Simulation rejected | Diagnostic events and invocation | Fix arguments, state or authorization before submitting |
| Send started, result uncertain | Network and envelope hash | Query the hash and inspect account sequence and validity bounds |
| Success followed by a decode error | Confirmed receipt and original payload | Retry interpretation locally |
| Cleanup failed | Primary error and cleanup diagnostics | Reconcile resources independently of transaction outcome |

Use `run_with` when both the Convee failure and cleanup evidence matter. `pipelines::domain_error` maps a pipeline failure into the runtime error type. See [pipeline control](pipelines.md) for the trade-off.

`error.data()` borrows optional structured fields. `to_json()` produces a diagnostic representation. Review and redact fields before logging. Envelopes, preimages, authorizations, token responses and endpoint URLs can contain sensitive data.

## Preserve a machine-readable cause

A boundary such as an invoice API can keep a stable SDK condition and a small amount of safe context. Return a field-level message to the caller. Keep the original error available for debugging.

```rust
use serde_json::json;
use stellar_colibri::{Amount, ErrorCode, error::codes::AMNT_002};

fn main() {
    let original = "1.00000001".parse::<Amount>().unwrap_err();
    let error = original.with_data(json!({"field": "invoice.total"}));
    assert!(error.is(AMNT_002));
    assert_eq!(error.data().unwrap()["field"], "invoice.total");
    let known = ErrorCode::lookup("AMNT_002").expect("SDK code");
    assert_eq!(known.condition, "EXCESS_PRECISION");
    assert!(ErrorCode::lookup("FUTURE_APPLICATION_CODE").is_none());
}
```

When receiving a serialized error from another service, match only recognized codes. Keep an unknown code for correlation and return a general failure. Do not infer that a failure is retryable from an unrecognized message.

## Trace a payment failure in order

- **Before dispatch** inspect validation, signer requirements and the selected network. A corrected input may be enough.
- **At admission** decode the XDR reason. A rejected envelope has no confirmed operation result. Check sequence and bounds against current state.
- **After dispatch with no reply** query the original hash. [Reproduce this case locally](environment-recovery.md) without relying on an actual outage.
- **After inclusion** check the result code and application metadata. A failed operation can leave fees and sequence changes. The [rollback example](environment-classic.md#check-atomic-rollback) verifies both effects.

When a cleanup hook also fails, report the primary outcome and the cleanup problem separately. Retrying the payment to make a cleanup error disappear risks repeating an already committed effect.

## Reference and examples

[`stellar_colibri::error`](../reference/runtime/error.md) · [`stellar_colibri::error::codes`](../reference/runtime/error-codes.md)

[Generate a typed counter client](../../examples/contract-bindings/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
