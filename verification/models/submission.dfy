// Abstract RPC outcomes. An acknowledgement is accepted only after its
// supplied hash, if any, has been checked against the local transaction ID.
module Submission {
  datatype Outcome = Fresh | Polling | Confirmed | Rejected | Uncertain
  datatype Request = Submit | Query | Nothing
  datatype Reply = Pending | Duplicate | Deferred | Refused | HashMismatch |
                   NotFound | Success | Failed | Invalid | Disconnected | Deadline
  datatype State = Session(id: nat, phase: Outcome, sent: nat, polls: nat)
  function RequestFor(s: State): Request {
    if s.phase == Fresh then Submit else if s.phase == Polling then Query else Nothing
  }
  function Transition(s: State, response: Reply): State {
    match RequestFor(s)
      case Submit => s.(sent := s.sent + 1, phase :=
        if response == Pending then Polling else
        if response == Refused || response == Deferred || response == Duplicate then Rejected
        else Uncertain)
      case Query => s.(polls := s.polls + 1, phase :=
        if response == Success then Confirmed else if response == Failed then Rejected
        else if response == NotFound then Polling else Uncertain)
      case Nothing => s
  }

  predicate Valid(s: State) {
    s.sent <= 1 && (s.phase == Fresh ==> s.sent == 0 && s.polls == 0)
  }
  lemma Once(s: State, r: Reply)
    requires Valid(s)
    ensures Valid(Transition(s,r))
    ensures s.id == Transition(s,r).id
    ensures s.phase != Fresh ==> Transition(s,r).phase != Fresh && Transition(s,r).sent == s.sent
    ensures RequestFor(s) == Nothing ==> Transition(s,r) == s
    ensures Transition(s,r).phase == Confirmed && s.phase != Confirmed ==>
              RequestFor(s) == Query && r == Success
    ensures s.phase == Fresh && r != Pending ==> RequestFor(Transition(s,r)) == Nothing
  {}

  function Run(s: State, trace: seq<Reply>): State
    decreases |trace|
  {
    if |trace| == 0 then s else Run(Transition(s,trace[0]),trace[1..])
  }

  lemma Inductive(s: State, trace: seq<Reply>)
    requires Valid(s)
    ensures Valid(Run(s,trace))
    ensures Run(s,trace).id == s.id
    ensures s.phase != Fresh ==> Run(s,trace).sent == s.sent
    ensures RequestFor(s) == Nothing ==> Run(s,trace) == s
    decreases |trace|
  {
    if |trace| > 0 {
      Once(s,trace[0]);
      Inductive(Transition(s,trace[0]),trace[1..]);
    }
  }

  lemma ReconcileNeverSubmits(id: nat, trace: seq<Reply>)
    ensures Run(Session(id,Polling,0,0),trace).sent == 0
    ensures Run(Session(id,Polling,0,0),trace).id == id
  {
    Inductive(Session(id,Polling,0,0),trace);
  }

  lemma PendingIsNotFinal(id: nat)
    ensures Run(Session(id,Fresh,0,0),[Pending,NotFound]) == Session(id,Polling,1,1)
    ensures Run(Session(id,Fresh,0,0),[Pending,Success]) == Session(id,Confirmed,1,1)
  {
    assert Run(Session(id,Polling,1,0),[NotFound]) == Session(id,Polling,1,1);
    assert Run(Session(id,Polling,1,0),[Success]) == Session(id,Confirmed,1,1);
  }
}
