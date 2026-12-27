# Interrupted saves · recommendation for Russell to amend

**Invariant.** After any finite sequence of cuts, uninterrupted recovery returns exactly the bytes of the last published save, or clean absence only if none was published. A prefix, a mixture, or an older version after publication fails.

## Disk and contract

One writer, one journey, three persistent names. A slot is absent, partial (including truncated to zero), prior or new. Complete values carry their exact length and bytes. Prior means the last published version at the start of an attempt. New means that attempt's candidate. Keep version identity across attempts so a stale backup cannot pass as the latest prior.

| Name | Purpose | Reachable contents |
| --- | --- | --- |
| `journey.json` (J) | Continue reads here | absent, prior, new |
| `new.tmp` (N) | scratch, never a recovery source | absent, partial, complete candidate even if abandoned |
| `old.tmp` (O) | fallback when J is absent | absent, complete prior (possibly stale) |

Start empty or with one complete J. Explore reachable states, carrying all three names through restart. A cut forgets memory and handles. Completed file operations persist in order. Rename and unlink are atomic. Writes can tear. Use a half write to represent a nonempty prefix because recovery never interprets N. Assume valid, distinct saves within the size cap and successful I/O except for missing names and collisions. This checks the protocol, not flash durability, concurrent access, arbitrary corruption or independent I/O faults.

[Shim store and restore](../../../playdate/shim.c#L75-L104) and [Blood put, size_of, take, go_on and recall](../../../blood/play/store.blood) try replacement first. [Host file operations](../../../blood/play/host.c#L85-L170) and [shim test disk](../../../playdate/save_test.c) implement both policies. **Replace** removes an occupied destination and moves the source in one step. **Refuse** fails without changing either name when the destination exists. Both fail for a missing source and move to an empty destination.

## Cuts and retry

Each boundary below is a cut before the indicated call, including calls that fail. The next boundary covers the preceding call's completion. Include a final cut just before returning to the player.

1. Save opens N for writing (truncating it), writes (also cut halfway), closes, then tries N → J. **Only a successful N → J publishes**, even if the player never gets confirmation.
2. On collision, unlink O, move J → O, retry N → J, then unlink O. A cut in the gap leaves O authoritative. Once published, J wins even alongside O. Both writers try O → J on failed second installation with a backup. That rollback requires an additional fault since J is now free, so it is unreachable under either policy here.
3. Restart probes J with stat. On absence try O → J, then stat J again on success. Continue probes again, opens J, reads and closes it. Cut at each of these operations and at return, including before and after the repair rename. A cut within a read has the same disk effect as one before it. With neither J nor O, report no Continue and leave N alone.
4. For every first Save cut, cut again either during restart/Continue or during another Save after uninterrupted recovery. Always restart from the surviving disk before writing again. Use a distinct retry candidate to detect stale reads. After the second cut recover, finish a fresh Save and recover again. Require exact bytes at every completed recovery and successful publication on uninterrupted retry. Include shorter histories as controls. Minimize failures over reachable histories by fewest cuts then shortest operation prefix, retaining policy, starting state and cut locations.

## What the player sees

```mermaid
flowchart TD
    S[Save] --> I[Interruption]
    I --> R[Restart]
    R -->|Interrupted again| R
    R -->|Last published save| C[Continue]
    R -->|No save published yet| B[Begin]
    C --> N[Next Save]
    B --> N
    N -->|Interrupted| R
    N -->|Completed| D[Restart and Continue from next Save]
```

## Evidence

Run `sh blood/play/check-saves.sh`. The [shared schedules](../../../playdate/recovery.h) predict publication from the policy, starting state and completed operations. They check the actual call sequence. The shim returns bytes directly. The host checks the title choice and J, then uses the Save menu to serialize the loaded game onto a separate empty disk for comparison. Terminate alone can skip an unchanged game. Each interrupted retry uses the same surviving disk with a fresh handle set. The fixtures supply deterministic game positions for later writes independently of the recovered position.

| Per implementation | First Save cuts (empty + prior) | Second in recovery | Second in retry | Zero or one cut | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| Refuse | 6 + 10 | 83 | 140 | 18 | 241 |
| Replace | 6 + 6 | 57 | 72 | 14 | 143 |

The second count depends on the first cut. Recovery has 3 boundaries for absence, 6 for J and 8 for repair. Saving has 6 for direct publication and 10 for the swap. All 384 histories passed on each implementation, including 352 with two cuts. Each ends with an uninterrupted write and a byte check.

A trace uses W for open scratch, D for write, H for halfway, C for close, I for install, U for unlink, B for backup, S for stat, R for repair, O for open journey, L for read and E for return. The bar precedes the interrupted operation. Expected values 0 through 3 mean absent, prior, candidate and retry. The harness keeps the failing prefix with the fewest completed cuts, then the fewest observed operations. As a negative control, flipping one byte during O → J in a temporary shim fixture reduced to `refuse, prior, save[WDHCIUB|IUE] restart[SRSSOLCE]`. The unmodified implementations showed no divergence.

## Repeated interruptions

[SaveRecovery.tla](SaveRecovery.tla) and [its configuration](SaveRecovery.cfg) collapse disk-neutral calls and let power fail at every state, including immediately before and after repair. Three complete byte identities can be reused across attempts. The safety check compares the authoritative slot against a separate last-publication record, and requires J itself to match on return to ready. This makes no progress claim while cuts continue.

TLC 2.19 explored both policies to completion with 407 states generated, 190 distinct, depth 12, none pending and no invariant violation. To reproduce from the repository root with `TLA2TOOLS` set to the absolute path of the jar, run

```sh
mkdir -p target/recovery
(cd target/recovery && java -cp "$TLA2TOOLS" tlc2.TLC -workers 1 ../../docs/spdd/2026-12-26/SaveRecovery.tla)
```

## Unbounded proof and implementation checks

Run `sh docs/spdd/2026-12-26/verify-recovery.sh` from the root with .NET and
the usual save harness prerequisites. The first run checks the release archive
against its pinned SHA-256 and caches Dafny 4.11.0 under the user cache.
A pass requires both verification and the complete `blood/play/check-saves.sh` run.

[SaveRecovery.dfy](SaveRecovery.dfy) states L1–L5 at its head. `PowerLoss` and
`Advance` preserve `Safe` for one cut or call. `EveryHistory` inducts over
arbitrary finite sequences of those steps. `Recover` and `Finish` decrease a
phase rank until ready, with `Retry` starting the writer from any safe ready
state. The rank bounds a single uninterrupted operation. Histories and byte
identities have no such bound.

The proof covers the disk contract above. The [named mirrors](../../../playdate/recovery.h)
check the connection to each implementation separately. They compare lengths and
bytes in all three slots at interruption and return, including a torn first save,
both publication paths, refusal, cuts on either side of repair, and an interrupted
retry followed by a fresh save. A mirror failure invalidates the connection even
when Dafny succeeds.

## The third implementation

The iPhone shell runs `store.blood` over [its own disk](../../../ios/App/Storage.c). `check-saves.sh`
puts it through the same schedules and mirrors with real files, 384 histories in the iOS simulator and
the same 384 in a Mac build, each attempt a process of its own. The laws, histories and mirrors are as
they were. [ios/README.md](../../../ios/README.md#saves) has what the disk makes up for.

One fault outside this model matters more there. Both writers take any failed stat for absence. Where
renames replace, one that fails for another reason lets the repair put a stale `old.tmp` over a newer
`journey.json`. (On iOS an `old.tmp` is only there at all after an earlier rename has failed.) A lane
injects the fault. The phone's disk refuses every change until the journey has
been read.
