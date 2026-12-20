# Diagnose failures and decide when to retry

Handle a failure at the boundary where you know what already happened. Most runtime calls return `Result<T>` with a `ColibriError`. The typed constants in [the code catalog](../reference/runtime/error-codes.md) distinguish failures even if their messages change.

## Branch on a known condition

```rust
use stellar_colibri::{Amount, error::codes::AMNT_002};

let err = "1.00000001".parse::<Amount>().unwrap_err();
assert!(err.is(AMNT_002));
assert_eq!(AMNT_002.condition, "EXCESS_PRECISION");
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

## Reference and examples

[`stellar_colibri::error`](../reference/runtime/error.md) · [`stellar_colibri::error::codes`](../reference/runtime/error-codes.md)

[Generate a typed counter client](../../examples/contract-bindings/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
