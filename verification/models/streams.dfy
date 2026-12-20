// The cursor is the next work item. A durable checkpoint describes the
// last completed ledger. Use unbounded naturals here and a checked
// successor in the Kani proofs to account for the host's u32 limit.
module Streaming {
  datatype Progress = Cursor(next: nat, saved: set<nat>, skipped: set<nat>, stopped: bool)
  datatype Delivery = Partial | DataFailure(allowSkip: bool) | CheckpointFailure
                    | Complete(resume: nat, due: bool) | Stop(resume: nat)

  ghost predicate Valid(p: Progress) {
    p.saved !! p.skipped
    && (forall i :: i in p.saved || i in p.skipped ==> i < p.next)
  }

  function Step(p: Progress, event: Delivery): Progress {
    if p.stopped then p else
    match event
      case Partial => p
      case DataFailure(allow) =>
        if allow then p.(next := p.next + 1, skipped := p.skipped + {p.next})
        else p.(stopped := true)
      case CheckpointFailure => p.(stopped := true)
      case Stop(n) => p.(next := if n < p.next then p.next else n, stopped := true)
      case Complete(n,due) =>
        if n < p.next then p.(stopped := true) else
        if n == p.next then p else
        p.(next := n, saved := if due then p.saved + {p.next} else p.saved)
  }

  lemma OneStep(p: Progress, event: Delivery)
    requires Valid(p)
    ensures Valid(Step(p,event))
    ensures p.next <= Step(p,event).next
    ensures p.saved <= Step(p,event).saved
    ensures p.skipped <= Step(p,event).skipped
    ensures p.stopped ==> Step(p,event) == p
    ensures Step(p,event).saved != p.saved <==>
      (!p.stopped && event.Complete? && event.resume > p.next && event.due)
    ensures event.CheckpointFailure? ==>
      Step(p,event).stopped && Step(p,event).next == p.next && Step(p,event).saved == p.saved
    ensures event.DataFailure? && !p.stopped && event.allowSkip ==>
      Step(p,event).next == p.next + 1 && p.next !in Step(p,event).saved
  {
    assert p.next !in p.saved && p.next !in p.skipped;
  }

  function Run(p: Progress, events: seq<Delivery>): Progress
    decreases |events|
  {
    if |events| == 0 then p else Run(Step(p,events[0]),events[1..])
  }

  lemma AnyRun(p: Progress, events: seq<Delivery>)
    requires Valid(p)
    ensures Valid(Run(p,events))
    ensures p.next <= Run(p,events).next
    ensures p.saved <= Run(p,events).saved
    ensures p.skipped <= Run(p,events).skipped
    ensures p.stopped ==> Run(p,events) == p
    decreases |events|
  {
    if |events| != 0 {
      OneStep(p,events[0]);
      AnyRun(Step(p,events[0]),events[1..]);
    }
  }

  lemma FailedCheckpointCannotAdvance(p: Progress, later: seq<Delivery>)
    requires Valid(p)
    ensures Run(p,[CheckpointFailure]+later) == p.(stopped := true)
  {
    OneStep(p,CheckpointFailure);
    AnyRun(Step(p,CheckpointFailure),later);
    assert ([CheckpointFailure]+later)[1..] == later;
  }

  lemma ExampleRun()
    ensures Run(Cursor(42,{}, {}, false),
                [Partial, Complete(43,true), DataFailure(true), CheckpointFailure])
            == Cursor(44,{42},{43},true)
  {
    var p := Cursor(42,{}, {}, false);
    var steps := [Partial, Complete(43,true), DataFailure(true), CheckpointFailure];
    assert Step(p,steps[0]) == p;
    var q := Step(p,steps[1]);
    assert q == Cursor(43,{42},{},false);
    var r := Step(q,steps[2]);
    assert r == Cursor(44,{42},{43},false);
    assert Run(r,steps[3..]) == r.(stopped := true);
    assert Run(q,steps[2..]) == r.(stopped := true);
    assert Run(p,steps[1..]) == r.(stopped := true);
  }
}
