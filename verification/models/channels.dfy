// Mathematical accounts and run IDs are distinct nats. Model each
// mutation under the pool mutex as one atomic transition. Notification,
// scheduler fairness and execution of Drop are outside this model.
module Channels {
  datatype State = Pool(free: set<nat>, leased: map<nat, nat>,
                        queue: seq<nat>, refs: map<nat, nat>)

  ghost predicate Distinct(q: seq<nat>) {
    forall i,j :: 0 <= i < j < |q| ==> q[i] != q[j]
  }

  ghost predicate Valid(s: State, accounts: set<nat>, limit: nat, pending: nat) {
    |s.leased| <= limit && |s.refs| <= pending
    && Distinct(s.queue)
    && (forall r :: r in s.refs ==> 0 < s.refs[r])
    && (forall r: nat :: r in s.refs <==> r in s.leased || r in s.queue)
    && (forall r :: r in s.leased ==> r !in s.queue)
    && (forall x,y :: x in s.leased && y in s.leased && x != y ==>
          s.leased[x] != s.leased[y])
    && (forall r :: r in s.leased ==> s.leased[r] !in s.free)
    && s.free + s.leased.Values == accounts
  }

  lemma Empty(accounts: set<nat>, limit: nat, pending: nat)
    ensures Valid(Pool(accounts, map[], [], map[]), accounts, limit, pending)
  {}

  function Acquire(s: State, r: nat, capacity: nat): State {
    if r in s.refs then s.(refs := s.refs[r := s.refs[r]+1])
    else if |s.refs| >= capacity then s
    else s.(queue := s.queue + [r], refs := s.refs[r := 1])
  }

  lemma Acquisition(s: State, accounts: set<nat>, limit: nat, pending: nat, r: nat)
    requires Valid(s, accounts, limit, pending)
    ensures Valid(Acquire(s,r,pending), accounts, limit, pending)
    ensures Acquire(s,r,pending).leased == s.leased
    ensures r in s.refs ==> Acquire(s,r,pending).queue == s.queue
    ensures r !in s.refs && |s.refs| < pending ==>
      Acquire(s,r,pending).queue == s.queue + [r]
  {
    if r !in s.refs && |s.refs| < pending {
      assert r !in s.queue;
      assert Distinct(s.queue + [r]);
    }
  }

  lemma AddAccount(m: map<nat, nat>, r: nat, a: nat)
    requires r !in m
    ensures m[r := a].Values == m.Values + {a}
  {
    var n := m[r := a];
    forall v | v in n.Values
      ensures v in m.Values || v == a
    {
      var k :| k in n && n[k] == v;
      if k != r { assert m[k] == v; }
    }
    forall v | v in m.Values
      ensures v in n.Values
    {
      var k :| k in m && m[k] == v;
      assert n[k] == v;
    }
    assert n[r] == a;
  }

  function Grant(s: State, account: nat): State
    requires |s.queue| > 0
  {
    s.(free := s.free - {account}, leased := s.leased[s.queue[0] := account],
       queue := s.queue[1..])
  }

  lemma Dispatch(s: State, accounts: set<nat>, limit: nat, pending: nat, a: nat)
    requires Valid(s, accounts, limit, pending)
    requires a in s.free && |s.queue| > 0 && |s.leased| < limit
    ensures Valid(Grant(s,a), accounts, limit, pending)
    ensures Grant(s,a).queue == s.queue[1..]
    ensures s.queue[0] in Grant(s,a).leased && Grant(s,a).leased[s.queue[0]] == a
    ensures |Grant(s,a).leased| == |s.leased| + 1
    ensures |Grant(s,a).free| + 1 == |s.free|
  {
    var r := s.queue[0];
    assert s.queue == [r] + s.queue[1..];
    assert r !in s.leased;
    assert r !in s.queue[1..] by {
      if r in s.queue[1..] {
        var k :| 0 <= k < |s.queue[1..]| && s.queue[1..][k] == r;
        assert s.queue[1+k] == r;
      }
    }
    assert Distinct(s.queue[1..]);
    AddAccount(s.leased,r,a);
  }

  lemma Handoff(s: State, accounts: set<nat>, limit: nat, pending: nat, count: nat)
    requires Valid(s, accounts, limit, pending)
    requires count <= |s.free| && count <= |s.queue| && |s.leased| + count <= limit
    ensures exists t: State ::
              Valid(t, accounts, limit, pending)
              && t.queue == s.queue[count..] && |t.leased| == |s.leased| + count
              && |t.free| + count == |s.free| && t.refs == s.refs
    decreases count
  {
    if count == 0 {
      assert s.queue[0..] == s.queue;
    } else {
      var a :| a in s.free;
      Dispatch(s, accounts, limit, pending, a);
      var u := Grant(s,a);
      Handoff(u, accounts, limit, pending, count-1);
      var t :| Valid(t, accounts, limit, pending)
        && t.queue == u.queue[count-1..] && |t.leased| == |u.leased| + count - 1
        && |t.free| + count - 1 == |u.free| && t.refs == u.refs;
      assert t.queue == s.queue[count..];
    }
  }

  lemma KeepShared(s: State, accounts: set<nat>, limit: nat, pending: nat, r: nat)
    requires Valid(s, accounts, limit, pending) && r in s.refs && s.refs[r] > 1
    ensures Valid(s.(refs := s.refs[r := s.refs[r]-1]), accounts, limit, pending)
  {}

  function Release(s: State, r: nat): State
    requires r in s.leased
  {
    s.(free := s.free + {s.leased[r]}, leased := s.leased - {r}, refs := s.refs - {r})
  }

  lemma ReturnLast(s: State, accounts: set<nat>, limit: nat, pending: nat, r: nat)
    requires Valid(s, accounts, limit, pending)
    requires r in s.leased && r in s.refs && s.refs[r] == 1
    ensures Valid(Release(s,r), accounts, limit, pending)
    ensures r !in Release(s,r).refs && r !in Release(s,r).leased
    ensures |Release(s,r).free| == |s.free| + 1
    ensures s.leased[r] in Release(s,r).free
  {
    var a := s.leased[r];
    assert a !in s.free;
    AddAccount(Release(s,r).leased,r,a);
    assert Release(s,r).leased[r := a] == s.leased;
  }

  function Without(q: seq<nat>, i: nat): seq<nat>
    requires i < |q|
  {
    q[..i] + q[i+1..]
  }

  lemma RemoveUnique(q: seq<nat>, i: nat)
    requires i < |q| && Distinct(q)
    ensures Distinct(Without(q,i))
    ensures forall r: nat :: r in Without(q,i) <==> r in q && r != q[i]
  {
    var t := Without(q,i);
    assert q == q[..i] + [q[i]] + q[i+1..];
    forall j | 0 <= j < |t|
      ensures t[j] == q[if j < i then j else j+1] && t[j] != q[i]
    {
      var k := if j < i then j else j+1;
      assert t[j] == q[k];
    }
    assert q[i] !in t;
    forall j,k | 0 <= j < k < |t|
      ensures t[j] != t[k]
    {
      assert (if j < i then j else j+1) < (if k < i then k else k+1);
    }
  }

  lemma CancelWaiting(s: State, accounts: set<nat>, limit: nat, pending: nat, i: nat)
    requires Valid(s, accounts, limit, pending) && i < |s.queue|
    requires s.queue[i] in s.refs && s.refs[s.queue[i]] == 1
    ensures Valid(s.(queue := Without(s.queue,i), refs := s.refs - {s.queue[i]}),
                  accounts, limit, pending)
  {
    RemoveUnique(s.queue, i);
    assert s.queue[i] !in s.leased;
  }
}
