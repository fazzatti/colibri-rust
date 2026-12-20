module Fees {
  const U32: nat := 4294967295
  const I64: nat := 9223372036854775807
  const U64: nat := 18446744073709551615

  function Min(a: nat, b: nat): nat { if a <= b then a else b }
  function Saturate(n: nat): nat { Min(n, U64) }
  datatype Outcome = Below | Overflow | Accepted(n: nat)

  function Resource(simulated: nat, amount: nat, absolute: bool): Outcome
    requires simulated <= U32
  {
    var adjusted := if absolute then amount else Saturate(simulated + amount);
    if adjusted < simulated then Below
    else if adjusted > U32 then Overflow else Accepted(adjusted)
  }

  lemma ResourceBounds(simulated: nat, amount: nat, absolute: bool)
    requires simulated <= U32
    ensures var r := Resource(simulated, amount, absolute);
      var exact := if absolute then amount else simulated + amount;
      (r.Accepted? <==> simulated <= exact <= U32)
      && (r.Accepted? ==> r.n == exact)
      && (r.Below? <==> exact < simulated)
      && (r.Overflow? <==> exact > U32)
  {}

  datatype Mode = Base | Inclusion | Max

  function Bid(mode: Mode, input: nat, ops: nat, resources: nat): Outcome {
    var floor := 100 * ops;
    if mode == Base && input == 0 then Below
    else if mode == Inclusion && input < floor then Below
    else if mode == Max && input < floor + resources then Below
    else
      var total := match mode
        case Base => Saturate(Saturate(input * ops) + resources)
        case Inclusion => Saturate(input + resources)
        case Max => input;
      if total > U32 then Overflow else Accepted(total)
  }

  function Exact(mode: Mode, input: nat, ops: nat, resources: nat): nat {
    match mode
      case Base => input * ops + resources
      case Inclusion => input + resources
      case Max => input
  }

  predicate Affordable(mode: Mode, input: nat, ops: nat, resources: nat) {
    match mode
      case Base => input > 0
      case Inclusion => input >= 100 * ops
      case Max => input >= 100 * ops + resources
  }

  lemma ExactOrExplicitFailure(mode: Mode, input: nat, ops: nat, resources: nat)
    ensures var r := Bid(mode, input, ops, resources);
      var total := Exact(mode, input, ops, resources);
      var affordable := Affordable(mode, input, ops, resources);
      (r.Below? <==> !affordable)
      && (r.Overflow? <==> affordable && total > U32)
      && (r.Accepted? <==> affordable && total <= U32)
      && (r.Accepted? ==> r.n == total && resources <= r.n <= U32)
  {}

  function Meter(units: nat, rate: nat, increment: nat): nat
    requires increment > 0
  {
    var product := Min(Saturate(units * rate), I64);
    product / increment + (if product % increment == 0 then 0 else 1)
  }

  lemma MeterCeiling(units: nat, rate: nat, increment: nat)
    requires increment > 0
    ensures var charged := Meter(units, rate, increment);
      var clamped := Min(units * rate, I64);
      (charged - 1) * increment < clamped <= charged * increment
    ensures Meter(units, rate, increment) <= I64
  {
    var n := Min(Saturate(units * rate), I64);
    assert n == Min(units * rate, I64);
    assert n == n / increment * increment + n % increment;
    assert 0 <= n % increment < increment;
    var charged := Meter(units, rate, increment);
    assert (charged - 1) * increment < n <= charged * increment;
    if charged > I64 {
      assert (charged - 1) * increment >= charged - 1;
    }
  }

  lemma Scale(a: nat, b: nat, scale: nat)
    requires a <= b
    ensures a * scale <= b * scale
  {
    assert 0 <= (b-a) * scale;
  }

  lemma Quotient(v: nat, increment: nat, m: nat)
    requires increment > 0 && m * increment <= v < (m + 1) * increment
    ensures m == v / increment
  {
    var q := v / increment;
    assert v == q * increment + v % increment;
    assert 0 <= v % increment < increment;
    if m < q {
      Scale(m+1, q, increment);
    } else if m > q {
      Scale(q+1, m, increment);
    }
  }

  lemma Shift(n: nat, d: nat, m: nat)
    requires d > 0 && (m-1)*d < n <= m*d
    ensures m*d <= n+d-1 < (m+1)*d
  {
    assert (m+1)*d == m*d+d;
    assert (m-1)*d == m*d-d;
  }

  lemma RoundUpPerDimension(n: nat, rate: nat, increment: nat)
    requires increment > 0
    ensures Meter(n, rate, increment) == (Min(n * rate, I64) + increment - 1) / increment
  {
    MeterCeiling(n, rate, increment);
    var m := Meter(n, rate, increment);
    var v := Min(n * rate, I64) + increment - 1;
    Shift(Min(n * rate, I64), increment, m);
    Quotient(v, increment, m);
  }
}
