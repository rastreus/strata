// Laws under the one-writer disk contract in SAVE-RECOVERY-MODEL.md
//
// L1  A cut preserves J, N, O and publication history and forgets the entire
//     operation. Only N can contain a prefix (including zero bytes). Even a
//     complete N has no authority before installation.
// L2  Only successful N -> J publishes. Replacement is atomic. Refusal keeps
//     both names unchanged. In the swap gap O holds the last publication,
//     and after installation J wins even before cleanup or confirmation.
// L3  Restart never changes the publication or N. Repair moves O only into
//     an absent J. A further cut on either side of repair is safe. Completed
//     recovery reads exactly the last published bytes, absent iff none.
// L4  From ready, any uninterrupted save (including a retry after recovery)
//     publishes its own complete bytes under either policy.
// L5  From empty or one complete J, after every finite history of operations,
//     retries and cuts, uninterrupted recovery satisfies L3. No bound on the
//     history and no progress assumption while power keeps failing.

// Whole preserves length and every byte. Prior and new are roles, not tags
// recycled on retry. Prove safety even for repeated byte values. Partial
// represents any proper prefix since no operation reads a torn scratch file.
type Bytes = seq<bv8>
datatype Slot = Absent | Partial | Whole(bytes: Bytes)
datatype Policy = Replace | Refuse
datatype Phase = Ready | Writing(candidate: Bytes) | Install | Unlink |
                 Backup | Second | Cleanup | Probe | Repair | Read
datatype State = S(j: Slot, n: Slot, o: Slot, pc: Phase, last: Slot)

function Initial(prior: Slot): State {
  S(prior, Absent, Absent, Ready, prior)
}

function Cut(s: State): State {
  s.(pc := Probe)
}

// playdate/save_test.c fs_rename and blood/play/host.c pdb_files_rename.
// A successful move consumes the source and replaces the destination.
predicate Moves(p: Policy, src: Slot, dst: Slot) {
  src != Absent && (dst == Absent || p == Replace)
}

// playdate/shim.c store/restore and blood/play/store.blood put/size_of/take.
// One step per disk change, also exposing failed calls. D/H share Partial.
// Close, repeated probes, open/read/close and return have no disk effect,
// so cuts there use the same before/after state. Only Ready accepts input.
// last is a history variable, updated only on successful installation.
function Step(p: Policy, s: State, input: Bytes): State {
  match s.pc
  case Ready => s.(n := Partial, pc := Writing(input))
  case Writing(b) => s.(n := Whole(b), pc := Install)
  case Install =>
    if Moves(p, s.n, s.j) then s.(j := s.n, n := Absent, last := s.n, pc := Ready)
    else s.(pc := Unlink)
  case Unlink => s.(o := Absent, pc := Backup)
  case Backup =>
    if Moves(p, s.j, s.o) then s.(o := s.j, j := Absent, pc := Second) else s
  case Second =>
    if Moves(p, s.n, s.j) then s.(j := s.n, n := Absent, last := s.n, pc := Cleanup)
    else s // unreachable under the contract, as is failure at Backup
  case Cleanup => s.(o := Absent, pc := Ready)
  case Probe => s.(pc := if s.j == Absent then Repair else Read)
  case Repair =>
    if Moves(p, s.o, s.j) then s.(j := s.o, o := Absent, pc := Read)
    else s.(pc := Ready)
  case Read => s.(pc := Ready)
}

predicate Safe(s: State) {
  !s.j.Partial? && !s.o.Partial? &&
  (if s.j == Absent then s.o else s.j) == s.last &&
  (s.pc.Ready? ==> s.j == s.last) &&
  (s.pc.Writing? ==> s.n == Partial) &&
  (s.pc in {Install, Unlink, Backup, Second} ==> s.n.Whole?) &&
  (s.pc in {Unlink, Backup, Read, Cleanup} ==> s.j.Whole?) &&
  (s.pc == Backup ==> s.o == Absent) &&
  (s.pc == Second ==> s.j == Absent && s.o.Whole?) &&
  (s.pc == Repair ==> s.j == Absent)
}

// L1
lemma PowerLoss(s: State)
  requires Safe(s)
  ensures Safe(Cut(s))
  ensures Cut(s) == S(s.j, s.n, s.o, Probe, s.last)
{}

// L2. The two moves that would require a rollback path cannot fail.
lemma Advance(p: Policy, s: State, input: Bytes)
  requires Safe(s)
  ensures Safe(Step(p, s, input))
  ensures s.pc in {Probe, Repair, Read} ==> Step(p, s, input).n == s.n
  ensures s.pc == Repair ==> Step(p, s, input).j == s.o && Step(p, s, input).o == Absent
  ensures s.pc == Backup ==> Moves(p, s.j, s.o)
  ensures s.pc == Second ==> Moves(p, s.n, s.j)
  ensures s.pc == Install && !Moves(p, s.n, s.j) ==> Step(p, s, input) == s.(pc := Unlink)
  ensures if s.pc in {Install, Second} && Moves(p, s.n, s.j)
          then Step(p, s, input).last == s.n && Step(p, s, input).j == s.n
          else Step(p, s, input).last == s.last
{}

// L3. Complete exactly the remaining restart calls, including Continue's
// read of J when present. The result of a missing repair source is absence.
function Recover(p: Policy, s: State): State
  requires Safe(s) && s.pc in {Probe, Repair, Read, Ready}
  ensures Safe(Recover(p, s)) && Recover(p, s).pc == Ready
  ensures Recover(p, s).j == s.last == Recover(p, s).last
  ensures Recover(p, s).n == s.n
  decreases if s.pc == Probe then 3 else if s.pc == Repair then 2 else if s.pc == Read then 1 else 0
{
  if s.pc == Ready then s else
  (Advance(p, s, []); Recover(p, Step(p, s, [])))
}

// L4. Follow the actual writer until return, using the original input as
// the independent expectation through both installation attempts.
function Finish(p: Policy, s: State, b: Bytes): State
  requires Safe(s) && s.pc !in {Probe, Repair, Read}
  requires s.pc.Writing? ==> s.pc.candidate == b
  requires s.pc in {Install, Unlink, Backup, Second} ==> s.n == Whole(b)
  requires s.pc in {Cleanup, Ready} ==> s.j == Whole(b)
  ensures Safe(Finish(p, s, b)) && Finish(p, s, b).pc == Ready
  ensures Finish(p, s, b).j == Whole(b) == Finish(p, s, b).last
  decreases match s.pc {
    case Writing(_) => 6 case Install => 5 case Unlink => 4
    case Backup => 3 case Second => 2 case Cleanup => 1 case _ => 0
  }
{
  if s.pc == Ready then s else
  (Advance(p, s, b); Finish(p, Step(p, s, b), b))
}

lemma Retry(p: Policy, s: State, b: Bytes)
  requires Safe(s) && s.pc == Ready
  ensures Finish(p, Step(p, s, b), b).last == Whole(b)
{
  Advance(p, s, b);
}

// L5. Each tick either loses power or advances the current operation.
// Induct on arbitrary prefixes. The policy stays fixed across restarts.
datatype Tick = Crash | Continue(input: Bytes)

function Run(p: Policy, prior: Slot, history: seq<Tick>): State
  decreases |history|
{
  if |history| == 0 then Initial(prior) else
  var i := |history| - 1;
  var s := Run(p, prior, history[..i]);
  match history[i]
  case Crash => Cut(s)
  case Continue(b) => Step(p, s, b)
}

lemma EveryHistory(p: Policy, prior: Slot, history: seq<Tick>)
  requires !prior.Partial?
  ensures Safe(Run(p, prior, history))
  ensures var s := Run(p, prior, history); Recover(p, Cut(s)).j == s.last
  decreases |history|
{
  if |history| != 0 {
    var i := |history| - 1;
    EveryHistory(p, prior, history[..i]);
    var s := Run(p, prior, history[..i]);
    match history[i] {
      case Crash => PowerLoss(s);
      case Continue(b) => Advance(p, s, b);
    }
  }
  PowerLoss(Run(p, prior, history));
}
