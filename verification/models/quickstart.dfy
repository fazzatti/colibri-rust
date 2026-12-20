// The ID is Docker's opaque container identity, independent of its name.
module Quickstart {
  datatype Handle = Empty | Attached(external: nat) | Owned(id: nat, running: bool)
  datatype Container = State(id: nat, token: nat, managed: bool, compatible: bool, live: bool)

  function Recover(h: Handle, borrow: bool, expectedId:nat, expectedLabel:nat, c:Container): Handle {
    if !borrow && h.Empty? && c.compatible && c.managed
       && c.id == expectedId && c.token == expectedLabel
    then Owned(c.id, c.live)
    else h
  }

  lemma ReopenExactOwner(h:Handle, borrow: bool, id:nat, token:nat, c:Container)
    ensures var r := Recover(h,borrow,id,token,c);
      (r != h ==> (h.Empty? && !borrow && c.managed && c.compatible
        && c.id == id && c.token == token && r == Owned(id,c.live)))
    ensures !borrow && h.Empty? && c.compatible && c.managed && c.id == id && c.token == token
      ==> Recover(h,borrow,id,token,c) == Owned(id, c.live)
  {}

  datatype Command = Stop | Destroy | Restart | FailStart
  datatype Effect = NoEffect | Kill(id: nat) | Pause(id: nat) | Resume(id: nat)

  function Act(h: Handle, cmd: Command): (Handle,Effect) {
    if !h.Owned? then (h,NoEffect)
    else match cmd
      case Stop => (Owned(h.id,false),Pause(h.id))
      case Restart => (Owned(h.id,true),Resume(h.id))
      case Destroy => (Empty,Kill(h.id))
      case FailStart => (Empty,Kill(h.id))
  }

  lemma OnlyOperateOnOwnedId(h: Handle, cmd: Command)
    ensures var result := Act(h,cmd);
      (!h.Owned? ==> result == (h,NoEffect))
      && (!result.1.NoEffect? ==> h.Owned? && result.1.id == h.id)
      && (result.1.Kill? ==> result.0 == Empty)
    ensures Act(Act(h,Destroy).0,Destroy).1 == NoEffect
  {}

  function Execute(h: Handle, commands: seq<Command>): seq<Effect>
    decreases |commands|
  {
    if |commands| == 0 then [] else
      var pair := Act(h,commands[0]);
      [pair.1] + Execute(pair.0,commands[1..])
  }

  lemma NoBorrowerCleanup(h: Handle, commands: seq<Command>)
    requires !h.Owned?
    ensures forall e :: e in Execute(h,commands) ==> e == NoEffect
    decreases |commands|
  {
    if |commands| > 0 {
      OnlyOperateOnOwnedId(h,commands[0]);
      NoBorrowerCleanup(h,commands[1..]);
    }
  }

  lemma UniqueRemoval(h: Handle, commands: seq<Command>)
    ensures forall i,j :: 0 <= i < j < |Execute(h,commands)| ==>
      !(Execute(h,commands)[i].Kill? && Execute(h,commands)[j].Kill?)
    decreases |commands|
  {
    if |commands| > 0 {
      var pair := Act(h,commands[0]);
      var tail := Execute(pair.0,commands[1..]);
      OnlyOperateOnOwnedId(h,commands[0]);
      UniqueRemoval(pair.0,commands[1..]);
      if pair.1.Kill? { NoBorrowerCleanup(pair.0,commands[1..]); }
      var effects := Execute(h,commands);
      forall i,j | 0 <= i < j < |effects|
        ensures !(effects[i].Kill? && effects[j].Kill?)
      {
        assert effects[j] == tail[j-1];
        if i > 0 {
          assert effects[i] == tail[i-1];
        } else {
          assert effects[i] == pair.1;
          assert tail[j-1] in tail;
        }
      }
    }
  }
}
