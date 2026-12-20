module Prices {
  datatype Price = P(n: nat, d: nat)
  predicate Positive(p: Price) { p.n > 0 && p.d > 0 }
  predicate AtMost(a: Price, b: Price) { a.n * b.d <= b.n * a.d }
  function Inverse(p: Price): Price { P(p.d, p.n) }

  lemma InvertingAnInterval(lo: Price, hi: Price)
    requires Positive(lo) && Positive(hi)
    ensures Positive(Inverse(lo)) && Positive(Inverse(hi))
    ensures Inverse(Inverse(lo)) == lo
    ensures Inverse(Inverse(hi)) == hi
    ensures AtMost(lo,hi) <==> AtMost(Inverse(hi), Inverse(lo))
  {
    assert lo.n * hi.d == hi.d * lo.n;
    assert hi.n * lo.d == lo.d * hi.n;
  }

  lemma ExactContainment(lo: Price, hi: Price, offer: Price)
    requires Positive(lo) && Positive(hi) && Positive(offer)
    ensures (AtMost(lo,offer) && AtMost(offer,hi))
        <==> (AtMost(Inverse(hi),Inverse(offer)) && AtMost(Inverse(offer),Inverse(lo)))
  {
    InvertingAnInterval(lo,offer);
    InvertingAnInterval(offer,hi);
  }

  lemma Monotone(a:nat, b:nat, c:nat)
    requires a <= b
    ensures a*c <= b*c
  {
    assert 0 <= (b-a)*c;
  }

  lemma WireProductsFit(a: Price, b: Price)
    requires a.n < 2147483648 && b.d < 2147483648
    ensures a.n * b.d < 9223372036854775808
  {
    Monotone(a.n,2147483647,b.d);
  }
}
