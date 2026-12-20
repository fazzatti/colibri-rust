module Authorization {
  // Invocation identity includes the complete recursive invocation, with
  // arguments. The policy does not attempt to prove signature correctness.
  datatype Request = Req(nonce: int, address: nat, invocation: nat, until: nat)
  datatype Credential = Source | Legacy | V2 | Delegated
  datatype Auth = Entry(bound: Request, kind: Credential, present: bool)

  function EverySigned(tree: seq<Auth>): bool
    decreases |tree|
  {
    |tree| == 0 || (tree[0].present && EverySigned(tree[1..]))
  }

  predicate Ready(root: Request, latest: nat, tree: seq<Auth>) {
    latest < root.until && EverySigned(tree)
  }

  lemma EverySignerRequired(tree: seq<Auth>)
    ensures EverySigned(tree) <==> (forall i :: 0 <= i < |tree| ==> tree[i].present)
    decreases |tree|
  {
    if |tree| > 0 {
      EverySignerRequired(tree[1..]);
      if !EverySigned(tree[1..]) {
        var j :| 0 <= j < |tree[1..]| && !tree[1..][j].present;
        assert !tree[j+1].present;
      }
    }
  }

  lemma NoIncompleteDelegation(root: Request, latest: nat, tree: seq<Auth>, i: nat)
    requires i < |tree| && !tree[i].present
    ensures !Ready(root,latest,tree)
  {
    EverySignerRequired(tree);
  }

  function ClientDeadline(latest: nat, distance: nat, server: nat): nat {
    if latest + distance <= server then latest + distance else server
  }

  lemma ExpiryIntersection(latest: nat, distance: nat, server: nat, n: nat)
    requires latest < server && distance > 0
    ensures latest < ClientDeadline(latest,distance,server) <= server
    ensures ClientDeadline(latest,distance,server) <= latest + distance
    ensures n < ClientDeadline(latest,distance,server)
      <==> n < server && n < latest + distance
  {}

  predicate PermittedWebChallenge(returned: Auth, expected: Request, latest: nat) {
    returned.kind == Legacy && returned.bound == expected && latest < returned.bound.until
  }

  lemma NoCredentialUpgrade(returned: Auth, expected: Request, latest: nat)
    ensures PermittedWebChallenge(returned,expected,latest) ==>
      returned.kind == Legacy && expected.nonce == returned.bound.nonce
      && expected.address == returned.bound.address && expected.invocation == returned.bound.invocation
      && expected.until == returned.bound.until && latest < expected.until
  {}
}
