module Verification {
  // Model the XOR and OR fold used by compare_wasm_bytes. Hash identity
  // is deliberately absent from this decision.
  function Difference(a: seq<bv8>, b: seq<bv8>): bv8
    requires |a| == |b|
    decreases |a|
  {
    if |a| == 0 then 0 else (a[0] ^ b[0]) | Difference(a[1..], b[1..])
  }

  lemma ByteStep(x: bv8, y: bv8, carry: bv8)
    ensures (((x ^ y) | carry) == 0) <==> (x == y && carry == 0)
  {}

  lemma FoldExact(a: seq<bv8>, b: seq<bv8>)
    requires |a| == |b|
    ensures Difference(a,b) == 0 <==> a == b
    decreases |a|
  {
    if |a| > 0 {
      FoldExact(a[1..],b[1..]);
      ByteStep(a[0],b[0],Difference(a[1..],b[1..]));
      assert a == [a[0]] + a[1..];
      assert b == [b[0]] + b[1..];
    }
  }

  datatype Mode = Strict | CallerSupplied
  datatype Outcome = Unavailable | Failure | Mismatch(kind: Mode) | Verified(kind: Mode)
  datatype Evidence = Captured(applicable: bool, resolved: bool, count: nat, mode: Mode,
                               target: seq<bv8>, rebuilt: seq<bv8>)

  function Decision(e: Evidence): Outcome {
    if !e.applicable then Unavailable
    else if !e.resolved || e.count != 1 then Failure
    else if |e.target| != |e.rebuilt| || Difference(e.target,e.rebuilt) != 0
         then Mismatch(e.mode)
    else Verified(e.mode)
  }

  lemma NoAmbiguity(e: Evidence)
    ensures Decision(e).Verified? <==>
      (e.applicable && e.resolved && e.count == 1 && e.target == e.rebuilt)
    ensures Decision(e).Verified? || Decision(e).Mismatch? ==> Decision(e).kind == e.mode
    ensures Decision(e).Unavailable? <==> !e.applicable
    ensures e.count != 1 && e.applicable ==> Decision(e) == Failure
  {
    if |e.target| == |e.rebuilt| {
      FoldExact(e.target,e.rebuilt);
    }
  }
}
