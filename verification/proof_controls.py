"""Expected counterexamples for specific faults, run in disposable copies."""
from pathlib import Path
import re
import shutil
from subprocess import PIPE, STDOUT, run
from tempfile import TemporaryDirectory

from proof_tools import ROOT

PROOFS = ROOT / "verification" / "proofs"
SMT = {"fees::instruction_fee_matches_meter_rule"}
MODELS = ROOT / "verification" / "models"
RUNTIME = Path("stellar-colibri/src")
KERNEL = RUNTIME / "kernel.rs"
CHANNEL = RUNTIME / "plugins/channel/leasing.rs"
STREAM = RUNTIME / "streamer/progress.rs"
COMPARE = Path("stellar-colibri-verify/src/core/compare.rs")
PRODUCTION = [KERNEL, CHANNEL, STREAM, COMPARE]


def change(source, before, after):
    if not before or before == after or source.count(before) != 1:
        raise ValueError(f"Mutation requires one exact source match for {before!r}")
    return source.replace(before, after)


# A control passes only when the named safety property actually fails.
# Compiler failures, unwinding failures and solver timeouts are not evidence.
KANI_CONTROLS = [
    ("auth::default_fee_and_validity_are_stable", KERNEL,
     "Self::Ledgers(120)", "Self::Ledgers(121)", "default authorization is 120 ledgers"),
    ("positions::valid_position_round_trips", KERNEL,
     "op } else { op - 1", "op } else { op", "all position fields survive packing"),
    ("positions::invalid_position_rejected_before_packing", KERNEL,
     "ledger > i32::MAX", "ledger == i32::MAX", "oversized ledger rejected before shifting"),
    ("positions::position_order_lexicographic", KERNEL,
     "(tx as u64) << 12", "(tx as u64) << 11", "packed order matches ledger order"),
    ("fees::resource_floor_and_ceiling", KERNEL,
     "result < recommended", "result < recommended.saturating_sub(1)", "reductions below simulation rejected"),
    ("fees::maximum_fee_accounts_for_resources", KERNEL,
     "max < minimum + resources", "max < minimum", "cap covers minimum inclusion and resource fees"),
    ("fees::inclusion_retains_remainders", KERNEL,
     "bid.saturating_add(resources)", "bid.saturating_add(0)", "inclusion bid plus resources exact"),
    ("fees::base_fee_multiplies_without_wrapping", KERNEL,
     "base.saturating_mul(count)", "base.saturating_add(count)", "base bid charged per operation"),
    ("fees::metering_saturates_at_signed_maximum", KERNEL,
     "min(i64::MAX as u64)", "min(u32::MAX as u64)", "metering saturates before rounding"),
    ("fees::metering_rounds_partial_units_up", KERNEL,
     "product.div_ceil(increment.get())", "product / increment.get()", "a fractional kilobyte rounds up"),
    ("fees::instruction_fee_uses_full_increments", KERNEL,
     "product.div_ceil(increment.get())", "product / increment.get()", "partial instruction increments are billed once"),
    ("fees::instruction_fee_matches_meter_rule", KERNEL,
     "product.div_ceil(increment.get())", "product / increment.get()", "instruction rounding agrees with quotient and remainder"),
    ("amounts::stroops_are_strictly_bounded", KERNEL,
     "filter(|n| *n >= 0)", "filter(|n| *n >= -1)", "out-of-range stroops refused"),
    ("amounts::decimal_combination_is_exact", KERNEL,
     "STROOPS_PER_UNIT: i64 = 10_000_000", "STROOPS_PER_UNIT: i64 = 1_000_000", "classic amount has no truncation"),
    ("amounts::reciprocal_reverses_price_interval", KERNEL,
     "((max.1, max.0), (min.1, min.0))", "((min.1, min.0), (max.1, max.0))", "inverted range swaps endpoints"),
    ("amounts::price_order_uses_widened_products", KERNEL,
     "i64::from(a) * i64::from(d)", "i64::from(a) * i64::from(b)", "price comparison agrees with wide rational order"),
    ("auth::absolute_and_relative_validity_are_distinct", KERNEL,
     "Until(sequence) => Expiry::Absolute(sequence)", "Until(sequence) => Expiry::Relative(sequence)", "absolute expiry preserved"),
    ("auth::validity_in_seconds_uses_ceiling", KERNEL,
     "value.div_ceil(5)", "value / 5", "validity rounds up at most four seconds"),
    ("auth::ledger_advance_never_wraps", KERNEL,
     "ledger.checked_add(distance)", "Some(ledger.wrapping_add(distance))", "overflow is not a valid checkpoint"),
    ("auth::client_expiration_bounded_by_both_parties", KERNEL,
     "saturating_add(distance).min(server)", "saturating_add(distance).max(server)", "authorization stays within server window"),
    ("auth::signing_preserves_bound_fields", KERNEL,
     "&& same_invocation &&", "&&", "changing any bound field rejects the signed request"),
    ("channels::repeated_acquisition_shares_one_slot", CHANNEL,
     "n.checked_add(1)", "n.checked_add(0)", "shared acquisition retains one extra owner"),
    ("channels::admission_bounds_pending_count", CHANNEL,
     "pending >= capacity", "pending > capacity", "full pool refuses a new run"),
    ("channels::dispatch_respects_all_three_limits", CHANNEL,
     ".min(available).min(waiting)", ".min(waiting)", "dispatch never exhausts either collection early"),
    ("channels::last_release_returns_or_cancels_exactly_once", CHANNEL,
     "None if assigned =>", "None if !assigned =>", "last active lease returns account"),
    ("streams::only_completed_live_ledgers_checkpoint", STREAM,
     "Delivery::Unchanged", "Delivery::Completed", "checkpoints require forward progress and complete delivery"),
    ("streams::archive_does_not_stall_or_overlap_live", STREAM,
     "(oldest - 1).min", "oldest.min", "archive stays strictly behind the live window"),
    ("streams::checkpoint_failures_never_skip", STREAM,
     "!checkpoint_failure && decision()", "decision()", "checkpoint failure bypasses user recovery"),
    ("streams::no_poll_later_than_the_deadline", KERNEL,
     "interval.min(remaining)", "interval", "polling delay is bounded by remaining time"),
    ("artifacts::exact_comparison_matches_all_bytes_and_length", COMPARE,
     "return false", "return true", "Wasm comparison requires equal length and every byte"),
    ("artifacts::two_differences_cannot_cancel", COMPARE,
     "difference | (x ^ y)", "difference ^ (x ^ y)", "two modified bytes never cancel"),
]


def duplicate(root):
    for name in PRODUCTION:
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / name, root / name)
    here = root / "verification" / "proofs"
    here.mkdir(parents=True)
    for file in PROOFS.iterdir():
        if file.suffix in (".rs", ".toml", ".lock"):
            shutil.copy2(file, here / file.name)
    return here


def kani_controls(launcher, env, out, only=None):
    with TemporaryDirectory() as tmp:
        root = Path(tmp)
        proofs = duplicate(root)
        for name, path, before, after, expected in KANI_CONTROLS:
            if only and name not in only:
                continue
            source = (ROOT / path).read_text()
            (root / path).write_text(change(source, before, after))
            print("Kani negative control", name, flush=True)
            solver = ["--cbmc-args", "--z3"] if name in SMT else []
            outcome = run([launcher, "kani", "--harness", name, "--exact",
                           "-Z", "unstable-options", "--harness-timeout", "90s", *solver],
                          env=env, cwd=proofs, stdout=PIPE, stderr=STDOUT, text=True, timeout=150)
            (root / path).write_text(source)
            text = outcome.stdout
            (out / (name.replace("::", "-") + ".log")).write_text(text)
            failed = re.findall('Failed Checks: "([^"]+)"', text)
            if not (outcome.returncode == 1 and "Failed Checks:" in text and expected in failed
                    and "VERIFICATION:- FAILED" in text and f"Verification failed for - {name}" in text
                    and "1 failures, 1 total" in text):
                raise ValueError(f"Missing Kani counterexample for {name}\n{text[-1800:]}")
# Each tuple selects a single checked lemma. A syntax error, failed
# precondition or timeout must not be mistaken for a caught mutation.
MODEL_CONTROLS = [
    ("positions", "RoundTrip", "4096 * p.tx + p.op", "2048 * p.tx + p.op"),
    ("fees", "ResourceBounds", "adjusted < simulated", "adjusted <= simulated"),
    ("fees", "ExactOrExplicitFailure", "input < floor + resources", "input < floor"),
    ("fees", "MeterCeiling", "if product % increment == 0 then 0 else 1", "if product % increment == 0 then 0 else 0"),
    ("prices", "InvertingAnInterval", "P(p.d, p.n)", "P(p.n, p.d)"),
    ("channels", "Acquisition", "s.queue + [r], refs", "[r] + s.queue, refs"),
    ("channels", "Dispatch", "free := s.free - {account}", "free := s.free"),
    ("channels", "ReturnLast", "free := s.free + {s.leased[r]}", "free := s.free"),
    ("streams", "OneStep", "case CheckpointFailure => p.(stopped := true)", "case CheckpointFailure => p.(next := p.next+1)"),
    ("streams", "OneStep", "if allow then p.(next := p.next + 1", "if allow then p.(next := p.next + 2"),
    ("submission", "Once", "if s.phase == Polling then Query", "if s.phase == Polling then Submit"),
    ("auth", "NoCredentialUpgrade", "returned.kind == Legacy && returned.bound == expected", "returned.bound == expected"),
    ("auth", "NoIncompleteDelegation", "latest < root.until && EverySigned(tree)", "latest < root.until"),
    ("verification", "NoAmbiguity", "e.count != 1 then Failure", "e.count == 0 then Failure"),
    ("verification", "FoldExact", "(a[0] ^ b[0]) | Difference", "(a[0] ^ b[0]) ^ Difference"),
    ("quickstart", "ReopenExactOwner", "&& c.token == expectedLabel", ""),
    ("quickstart", "OnlyOperateOnOwnedId", "if !h.Owned? then (h,NoEffect)", "if !h.Owned? then (h,Kill(0))"),
]


def model_controls(dafny, out):
    with TemporaryDirectory() as tmp:
        for number, (stem, lemma, before, after) in enumerate(MODEL_CONTROLS, 1):
            path = Path(tmp) / (stem + ".dfy")
            text = change((MODELS / path.name).read_text(), before, after)
            path.write_text(text)
            module = re.search(r"^module (\w+)", text, re.M)[1]
            name = module + "." + lemma
            print("Dafny negative control", number, name, flush=True)
            result = run([dafny, "verify", path, "--cores", "1", "--verification-time-limit", "30",
                          "--filter-symbol", name + "."], cwd=tmp, text=True,
                         stdout=PIPE, stderr=STDOUT, timeout=80)
            report = result.stdout
            (out / f"{number}-{name}.log").write_text(report)
            if not (result.returncode == 4 and "program verifier finished" in report
                    and re.search(r"Error: (a postcondition could not be proved|assertion might not hold)", report)
                    and not re.search(r"timed out|time out|timeout|inconclusive", report, re.I)):
                raise ValueError(f"Missing model counterexample for {name}\n{report[-1300:]}")
