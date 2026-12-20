// Operation positions use a 31 / 20 / 12 bit partition. Prove these
// identities over mathematical integers independently of Rust bit shifts.
module Positions {
  datatype Location = Loc(ledger: nat, tx: nat, op: nat)

  predicate Valid(p: Location) {
    p.ledger < 2147483648 && 1 <= p.tx < 1048576 && 1 <= p.op < 4096
  }

  function Packed(p: Location, standard: bool): nat
    requires Valid(p)
  {
    4294967296 * p.ledger + 4096 * p.tx + p.op - (if standard then 0 else 1)
  }

  function Parts(n: nat, standard: bool): Location {
    Loc(n / 4294967296, n / 4096 % 1048576, n % 4096 + (if standard then 0 else 1))
  }

  lemma RoundTrip(p: Location, standard: bool)
    requires Valid(p)
    ensures 0 < Packed(p, standard) < 9223372036854775808
    ensures Parts(Packed(p, standard), standard) == p
    ensures Packed(p, true) == Packed(p, false) + 1
  {}

  predicate Earlier(a: Location, b: Location) {
    a.ledger < b.ledger || (a.ledger == b.ledger &&
      (a.tx < b.tx || (a.tx == b.tx && a.op < b.op)))
  }

  lemma OrderAndUniqueness(a: Location, b: Location, standard: bool)
    requires Valid(a) && Valid(b)
    ensures Earlier(a,b) <==> Packed(a, standard) < Packed(b, standard)
    ensures a == b <==> Packed(a, standard) == Packed(b, standard)
  {}
}
