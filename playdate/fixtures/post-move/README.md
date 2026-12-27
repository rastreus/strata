# Four return steps

Recommended fixture and comparison boundary for item 5, open to amendment by Russell.
Internal test data only. Keep saves and failure reports under ignored target/.

Use the seed 42 Rust trace in tests/journey.json through command 35, the
OPENED checkpoint in blood/playdate/art.mjs. The figure that starts at
(9,13) has moved to (11,15). Both its shadow and its body must follow the
live coordinates in playdate/src/land.rs prepare. The four independent
references are Test C's sweep_cast poses 27, 33, 39 and 45 at (9,10),
clockwise from north (playdate/src/game.rs sweep_pose). In
blood/playdate/verify.py check_live the Blood Arm frame is checked against
the Rust Arm drawing and the staging from the browser view.

Start each leg in a fresh process with Continue (A). Use L/R for free
looks, U for a forward step and D for a backward step. Walk backward
one square, save, restart from those bytes, turn again and walk forward.
Use LR for north so even this leg exercises a free look. Verify the
neighbor and the return, each costing one turn. A blocked step, load,
idle update or look cannot stand in for either move.

| View | Out and save | Reload and capture | Neighbor |
| --- | --- | --- | --- |
| N | ALRD | ALRU | 9,11 |
| E | ARD | ARU | 8,10 |
| S | ARRD | ARRU | 9,9 |
| W | ALD | ALU | 10,10 |

Capture the normal host build of the Rust shell at present, called by
playdate/src/lib.rs draw after draw_figures. Require a fresh presentation
on the final U update, before requesting any save. Game::walk snaps on a
successful step. Game::paint and Game::window add no overlay in this
overworld state with no dialogue or notice. Reject overlays. Do not crop
the lower rows, mask figures, or tolerate rounding differences.

Require every visible bit exactly, x=0..399 and y=0..239. Also hold the
two unused bytes per row equal as a storage check. There are no excluded
regions. perf/playdate/src/picture.rs FRAME is MSB first, paper is one,
and playdate/shim.c present copies all 52 bytes per row. The fixture
ends before SDK display processing. It makes no claim about LCD output.
profile.py compare pairs timing TSVs and has no pixel data. Test C and
its check_diff operate on these actual frame bytes.

Run `sh blood/play/check-steps.sh` from the root. The save gate also
runs it. Each numbered file here is a Rust capture checked against the
corresponding live Test C frame before inclusion. The picture gate
rechecks those files against the live sweep. Neither gate records over
them. New captures and failures.json (shortest failing prefix first,
inclusive pixel bounds, x=400..415 for padding) go in a fresh run
directory under target/playdate/post-move/. Only the final step of a
return has a pixel oracle. Prefixes are relative to the stated checkpoint.

For each leg replay every nonempty button prefix from the same disk.
Probe Save after capture and compare Rust and host bytes with Wasm.
Only movement reaches Wasm as a command. Use the first leg's verified
save for the second Continue. Also take command 11 without map_revision
and heard, compare the normalized saves, then step north and back with
the same reload and exact byte checks. The checkpoints come from
blood/play/oracle.mjs replaying the Rust trace. No save is checked in.

## Verification on 26 December 2026

On a clean detached checkout of 7339181 with neither target/ nor
blood/cartridge/build/, the command above produced all four files.
From turn 34 each first step reached the listed neighbor at turn 35.
Each return reached (9,10) at turn 36. All four frames matched in
12,480 bytes apiece and all 36 save probes agreed. Test C also matched
the four pinned captures in its 98-pose sweep.

Negative control in that checkout only, with playdate/src/land.rs
from the parent of a7c0b8a and the same capture build. The command
failed on pose 39 alone. The first failing prefix from checkpoint 35
was `A R R D SAVE restart A R R U`. The report counted 686 changed
bits in x=112..225, y=102..149 inclusive. All 36 save probes still
agreed. Restoring the current file and rebuilding cleared the failure.
This reproduces the old coordinate bug without changing any reference.
