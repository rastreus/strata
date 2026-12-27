# Strata performance

Run `python3 perf/run.py new-label` on an idle host. Each link holds raw
samples. Clean locked release Wasm and CLI builds each get an empty target
directory, with warm Cargo registry. Build seconds are single shots. Rows above
the first correction shared one directory. Gzip level 9. CLI process wall times include startup and output capture.
Discard one warmup, report medians of seven walkthroughs and three matrices per
mode (six profiles × seeds 42, 7, 1234). Require victory, twelve beats and five
distinct endings per matrix. Step time is the median of nine in-process
replays after warmup (from the final rows on, of nine processes), 4,315 commands each since phase 8, previously 4,268 and 3,763 (Befriend 42 including NewRun).
In brackets, from the controls on: play alone, plus the one NewRun.
Check final save equality outside the timer. Recheck small deltas across runs.
Use `--native speed` for the optimized CLI and `--slice` for the Blood
ports (see ../blood/README.md). A shell without Cargo on its PATH is fine. Opening bytes compare the ASCII map
and `--describe` at seed 42 with `--ashore` including the prompt. A dash means unmeasured.
`dense` keeps the floods' visited tiles in a flat grid, not a tree set. `flood`
also marks people and caches as visited up front. The final rows are the same code.
Round 2 (`walk-plan`, `plant-cache`, `preview-dialogue`, `step-fast`, `prep-scratch`,
`round2`): plan walks once instead of per step (and drop `view()` from walkthrough),
cache static map mark ground and setting subsets, preview NPC dialogue without
cloning `GameState`, index map entities in a per-tile bitmask with zero-alloc graph
flag checks, and plan `prepare` walks with reusable BFS scratch buffers.
Round 3 (`r3-kept`, `r3-borrow`, `r3-ask-once`, `round3`): keep the Bestiary's JSON between
browser steps, borrow the view's fixed names, and ask once per search what a walker can
cross. From `r3-kept` on, `browser step` is one command, the view and its JSON in the release
Wasm under Node (view.mjs, median of three processes), without the page's own JSON.parse.
Round 4 (`r4-audit-*`, `r4-shared-world`, `r4-kept-view`, `round4`): audit Round 3, share the
static `World` maps via `OnceLock`, keep all nine rarely-changing view JSON sections by value
with reused output buffer, and batch 1-bit stipple runs + skip unchanged HUD DOM rebuilds in
`strata-app.js`.
Round 5 (`r5-audit-*`): audit Round 4, count the drawing the canvas had queued, and paint the
country in a typed array laid on the canvas once. The frame path now has harnesses of its own.
`frame.mjs` times checkouts in turn in headless Chrome, and `pixels.mjs` compares their pictures.
Round 6: audit Round 5 with `frame.mjs` and `pixels.mjs`, test the last named candidate (the
unseen paint per step with motion on), reject it, and close the climb at the confirmed plateau.

## The Playdate profile

`python3 perf/playdate.py new-label` judges the budgets in [PLAYDATE.md](../PLAYDATE.md). It
builds the core and the country's picture for the console's own processor (thumbv7em, a
Cortex-M7) and runs them in an emulator that counts instructions. The core plays the 4,315
commands of `tests/journey.json` through the seam and has to end on the browser's own save.
The picture is taken at 400×240 from 71 places on that journey, three ways each, and
compared with the web's renderer at the same size. No console was used. Milliseconds are at 168 MHz
and two cycles an instruction, and halve at one. Medians, then the 99th in a hundred, then the
worst. Bytes are the 32-bit build's. What it needs is at the head of the file.

| Run | Picture ms, median / worst | Over 20 ms | Turn ms, median / p99 / worst | Over 5 ms | A step's allocations | A step's bytes | Journey, game + shown | Core heap B | Pictures B | Core stack B | Budgets met |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [console-phase12](console-phase12.json) | 32.1 / 68.9 | 213 of 213 | 0.8 / 24.1 / 30.8 | 449 of 4315 | 12 / 323 / 443 | 336 / 19,936 / 31,696 | 39,168 + 45,912 | 1,050,568 | 6,137,186 | 7,680 | 4 of 11 |
| [pd13-control](pd13-control.json) | 32.1 / 68.9 | 213 of 213 | 0.8 / 24.1 / 30.8 | 449 of 4315 | 12 / 323 / 443 | 336 / 19,936 / 31,696 | 39,168 + 45,912 | 1,050,568 | 6,137,186 | 7,680 | 4 of 11 |
| [pd13-stack](pd13-stack.json) | 32.1 / 68.9 | 213 of 213 | 0.8 / 24.7 / 31.7 | 449 of 4315 | 12 / 323 / 443 | 336 / 19,936 / 31,696 | 39,520 + 45,912 | 1,050,920 | 6,137,186 | 5,736 | 6 of 11 |
| [pd13-picture](pd13-picture.json) | 24.7 / 49.2 | 169 of 213 | 0.8 / 24.7 / 31.7 | 449 of 4315 | 12 / 323 / 443 | 336 / 19,936 / 31,696 | 39,520 + 45,912 | 1,050,920 | 6,137,186 | 5,736 | 6 of 11 |
| [pd13-samples](pd13-samples.json) | 24.7 / 47.4 | 169 of 213 | 0.8 / 24.7 / 31.7 | 449 of 4315 | 12 / 323 / 443 | 336 / 19,936 / 31,696 | 39,520 + 45,912 | 1,050,920 | 6,137,186 | 5,736 | 6 of 11 |
| [pd13-entities](pd13-entities.json) | 24.7 / 47.4 | 169 of 213 | 0.8 / 8.6 / 12.2 | 113 of 4315 | 12 / 177 / 193 | 336 / 8,880 / 11,152 | 39,520 + 44,720 | 1,052,496 | 6,137,186 | 5,736 | 7 of 11 |
| [pd13-snapshots](pd13-snapshots.json) | 24.7 / 47.4 | 169 of 213 | 0.3 / 8.2 / 12.1 | 108 of 4315 | 12 / 35 / 55 | 336 / 5,144 / 6,448 | 39,624 + 48,712 | 1,043,384 | 6,137,186 | 5,520 | 9 of 11 |
| [pd13-graph](pd13-graph.json) | 24.7 / 47.4 | 169 of 213 | 0.3 / 3.1 / 12.0 | 1 of 4315 | 12 / 35 / 55 | 336 / 5,144 / 6,448 | 39,624 + 48,712 | 1,056,792 | 6,137,186 | 5,520 | 9 of 11 |
| [pd13-marks](pd13-marks.json) | 24.7 / 47.4 | 169 of 213 | 0.3 / 3.1 / 4.2 | 0 of 4315 | 12 / 35 / 55 | 336 / 5,144 / 6,448 | 39,624 + 48,712 | 995,928 | 6,137,186 | 5,520 | 10 of 11 |
| [pd13-final](pd13-final.json) | 24.7 / 47.4 | 169 of 213 | 0.3 / 3.1 / 4.2 | 0 of 4315 | 12 / 35 / 55 | 336 / 5,144 / 6,448 | 39,624 + 48,712 | 995,928 | 6,137,186 | 5,520 | 10 of 11 |
<!-- playdate.py puts its next row here -->

Phase 13 uses the same count. From `pd13-snapshots`, game and shown share
collections until a write. The two quantities above are measured after opening
the save, when the old view is still held alongside the new game. For the
journey limit use `core.heap.most` in the linked records, 63,144 B at the end
of the series. The unjudged `first` subtracts even the tables installed later
in play, so it can fall below zero.

## The web and the CLI

| Run | Native | Wasm B | gzip B | Wasm build s | CLI build s | Walk ms | Turns | Matrix s | Heed s | ns/step | Isolated Blood | Opening B |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|
| [baseline](baseline.json) | release | 606571 | 212590 | 6.524 | 6.938 | 70.964 | 1138 | 2.800 | 2.753 | 562.5 | — | — |
| [native-speed](native-speed.json) | speed | 606571 | 212590 | 6.536 | 13.133 | 50.764 | 1138 | 1.927 | 1.897 | 362.0 | — | — |
| [walkable](walkable.json) | speed | 606571 | 212590 | 6.569 | 13.145 | 51.008 | 1138 | 1.933 | 1.901 | 365.3 | 544 matches, +2555 B, 2.68 ns/call | — |
| [describe](describe.json) | speed | 606571 | 212590 | 7.155 | 13.294 | 51.404 | 1138 | 1.928 | 1.904 | 359.5 | 544 matches, +2555 B, 2.70 ns/call | 1454 → 155 |
| [audit-release-1](audit-release-1.json) | release | 606571 | 213385 | 6.780 | 7.107 | 71.461 | 1138 | 2.832 | 2.788 | 563.7 | — | 1454 → 155 |
| [audit-speed-1](audit-speed-1.json) | speed | 606571 | 213385 | 6.660 | 13.179 | 51.405 | 1138 | 1.934 | 1.901 | 363.3 | 544 matches, +2555 B, 2.78 ns/call | 1454 → 155 |
| [audit-release-2](audit-release-2.json) | release | 606571 | 213385 | 6.604 | 7.110 | 75.656 | 1138 | 2.915 | 2.874 | 635.6 | — | 1454 → 155 |
| [audit-speed-2](audit-speed-2.json) | speed | 606571 | 213385 | 6.581 | 13.197 | 51.189 | 1138 | 1.925 | 1.904 | 361.5 | 544 matches, +2555 B, 2.72 ns/call | 1454 → 155 |
| correction: Round 0 CLI build | release → speed | — | — | — | 8.33 → 13.28 | — | — | — | — | — | +4.95 s, not +6.20. Release was reusing the Wasm build's proc macros (two isolated builds each) | — |
| correction: audit gzip | both | 606571 | 212590 | — | — | — | — | — | — | — | 213385 above is level 6, the Python 3.15 default. Same Wasm bytes. Round 0 was right | — |
| correction: Round 0 ns/step | speed | — | — | — | — | — | — | — | — | — | Over half is the single NewRun. The replay runs no pathfinding, which is all in the pilot and so in the matrix | — |
| [control-release](control-release.json) | release | 606571 | 212590 | 6.604 | 8.282 | 76.970 | 1138 | 3.054 | 3.043 | 596.9 (301.4 + 1112 µs) | — | 1454 → 155 |
| [control-speed](control-speed.json) | speed | 606571 | 212590 | 6.694 | 13.495 | 52.977 | 1138 | 1.967 | 1.938 | 368.6 (167.1 + 759 µs) | — | 1454 → 155 |
| [dense-release](dense-release.json) | release | 604197 | 211804 | 6.570 | 8.630 | 68.273 | 1138 | 0.811 | 0.802 | 439.0 (300.6 + 521 µs) | — | 1454 → 155 |
| [dense-speed](dense-speed.json) | speed | 604197 | 211804 | 6.743 | 13.493 | 44.889 | 1138 | 0.432 | 0.428 | 227.2 (171.8 + 209 µs) | — | 1454 → 155 |
| [flood-release](flood-release.json) | release | 604339 | 211941 | 6.666 | 8.472 | 61.478 | 1138 | 0.425 | 0.420 | 454.2 (327.8 + 476 µs) | — | 1454 → 155 |
| [flood-speed](flood-speed.json) | speed | 604339 | 211941 | 6.614 | 13.385 | 43.380 | 1138 | 0.260 | 0.258 | 291.5 (234.9 + 213 µs) | 544 matches, +2555 B, 2.69 ns/call; paths 241665 matches, +6028 B, batch of 1 / 256 1531 / 1506 ns, packing 3444, Rust 4191, Rust packed 1872 | 1454 → 155 |
| correction: flood-speed ns/step | speed | — | — | — | — | — | — | — | — | 201.6 (163.3 + 144 µs) | One noisy process. Eight alternated with the parent commit: play 164.9 → 163.3, so unchanged, and only NewRun fell | — |
| [final-release](final-release.json) | release | 604339 | 211941 | 6.677 | 8.444 | 63.788 | 1138 | 0.427 | 0.422 | 413.7 (297.8 + 436 µs) | — | 1454 → 155 |
| [final-speed](final-speed.json) | speed | 604339 | 211941 | 6.613 | 13.409 | 43.224 | 1138 | 0.260 | 0.258 | 198.8 (160.0 + 146 µs) | 544 matches, +2555 B, 2.72 ns/call; paths 241665 matches, +6028 B, batch of 1 / 256 1531 / 1500 ns, packing 3455, Rust 4201, Rust packed 1863 | 1454 → 155 |
| experiment: Blood linked into the pilot | speed | — | — | — | — | — | — | — | — | — | Whole runs, six profiles × three seeds, three alternations: Rust 14.1 ms, Blood 18.2. Slower by 29%, not adopted. The kernel leads Rust's by 18%, but a live walk asks one search at a time and must pack the map (3455 ns) for each | — |
| [walk-plan-speed](walk-plan-speed.json) | speed | 604339 | 211941 | 6.587 | 13.198 | 6.472 | 1138 | 0.083 | 0.081 | 201.3 (162.4 + 147 µs) | — | 1454 → 155 |
| [plant-cache-speed](plant-cache-speed.json) | speed | 604619 | 211969 | 6.590 | 13.343 | 6.226 | 1138 | 0.079 | 0.076 | 174.1 (165.2 + 34 µs) | — | 1454 → 155 |
| [preview-dialogue-speed](preview-dialogue-speed.json) | speed | 595857 | 209369 | 6.812 | 13.445 | 6.073 | 1138 | 0.052 | 0.050 | 176.3 (167.7 + 32 µs) | — | 1454 → 155 |
| [step-fast-speed](step-fast-speed.json) | speed | 597126 | 210009 | 6.809 | 13.697 | 5.030 | 1138 | 0.050 | 0.048 | 152.4 (143.4 + 34 µs) | — | 1454 → 155 |
| [prep-scratch-speed](prep-scratch-speed.json) | speed | 597126 | 210006 | 6.620 | 13.288 | 6.223 | 1138 | 0.044 | 0.044 | 154.6 (145.6 + 34 µs) | — | 1454 → 155 |
| [round2-release](round2-release.json) | release | 597126 | 210006 | 6.774 | 8.384 | 8.155 | 1138 | 0.073 | 0.074 | 241.3 (227.2 + 53 µs) | — | 1454 → 155 |
| [round2-speed](round2-speed.json) | speed | 597126 | 210006 | 6.590 | 13.431 | 6.322 | 1138 | 0.043 | 0.044 | 150.6 (141.7 + 34 µs) | 544 matches, +2555 B, 2.71 ns/call; paths 241665 matches, +6028 B, batch of 1 / 256 1543 / 1517 ns, packing 3766, Rust 3750, Rust packed 1872 | 1454 → 155 |
| experiment: Blood step_field & NewRun | speed | — | — | — | — | — | — | — | — | — | NewRun runs 1 flood per static map (10 maps, seed-independent), not a batch over one map; caching static ground beats any runtime flood (NewRun 146 → 34 µs). Reverse-BFS distance field in Blood matches 237,689 non-goal searches across 418 layouts (+5676 B Wasm, 3749 ns/layout = 6.59 ns/search), but native Blood staticlib (--opt 3) is 3288 ns/layout vs native Rust 3122 (+5.3% slower) before map packing; not adopted | — |
| [r3-control](r3-control.json) | speed | 597126 | 210006 | 7.401 | 13.354 | 4.746 | 1138 | 0.043 | 0.043 | 155.3 (146.1 + 35 µs) | — | 1454 → 155 |
| [r3-cues](r3-cues.json) | speed | 598061 | 210320 | 6.665 | 13.455 | 6.139 | 1138 | 0.043 | 0.044 | 146.8 (137.7 + 34 µs) | — | 1454 → 155 |
| [r3-cache](r3-cache.json) | speed | 609036 | 213536 | 6.797 | 13.407 | 6.291 | 1138 | 0.043 | 0.044 | 155.8 (146.8 + 34 µs) | — | 1454 → 155 |
| [r3-kept](r3-kept.json) | speed | 599957 | 210961 | 6.766 | 13.638 | 6.227 | 1138 | 0.044 | 0.044 | 161.5 (152.1 + 36 µs) | browser step 66.9 µs, opening 173 | 1454 → 155 |
| [r3-borrow](r3-borrow.json) | speed | 598165 | 210464 | 6.535 | 13.322 | 6.033 | 1138 | 0.043 | 0.044 | 153.4 (144.1 + 35 µs) | browser step 58.4 µs, opening 172 | 1454 → 155 |
| [r3-ask-once](r3-ask-once.json) | speed | 598165 | 210464 | 6.528 | 13.333 | 6.175 | 1138 | 0.040 | 0.041 | 153.2 (144.2 + 34 µs) | browser step 58.1 µs, opening 172 | 1454 → 155 |
| [round3-speed](round3-speed.json) | speed | 598165 | 210464 | 6.965 | 13.335 | 5.981 | 1138 | 0.041 | 0.041 | 154.0 (144.9 + 34 µs) | browser step 58.0 µs, opening 171; 544 matches, +2555 B, 2.72 ns/call; paths 241665 matches, +6028 B, batch of 1 / 256 1535 / 1504 ns, packing 3715, Rust 3769, Rust packed 1875 | 1454 → 155 |
| [round3-release](round3-release.json) | release | 598165 | 210464 | 6.534 | 8.311 | 7.995 | 1138 | 0.074 | 0.074 | 242.8 (228.4 + 54 µs) | browser step 58.2 µs, opening 171 | 1454 → 155 |
| correction: r3-cues | speed | — | — | — | — | — | — | — | — | — | Not adopted, and the row did not say so. Its play time (137.7) is 4 ns under the lowest reading of unchanged code, whose own readings span 10 (141.7 in round 2, 144 to 152 in this one), so one run proves no gain, and the bundle grew 935 B | — |
| correction: r3-cache | speed | — | — | — | — | — | — | — | — | — | Not adopted. Measured on an uncommitted tree, so the revision in its JSON (0bc5aea) lacks the code. Its behaviour was sound: oracle, 139039 views and events, 1440 loads. Of its +11910 B, 5951 come from serde_json’s `raw_value` feature alone, which puts a second arm in every struct serializer | — |
| experiment: [browser step](r3-view.json) | release | — | — | — | — | — | — | — | — | — | Twelve bundles alternated, µs a step and bytes over round 2: round 2 120.4; r3-cache 58.2, +11910; r3-kept 66.9, +2831; names borrowed 58.3, +999. Not adopted: opt-level 3 53.1, +284402; opt-level 2 56.0, +268686; opt-level s 91.4, +65743; browser crate alone at 3 62.3, +198723; serde at 3 90.8, +3180 | — |
| correction: round 2 browser step | release | — | — | — | — | — | — | — | — | — | 90.8 µs came from a harness that was not kept. view.mjs gives the same bundle 120.4 here, so compare only within r3-view.json | — |
| correction: the matrix floor | speed | — | — | — | — | — | — | — | — | — | Round 2 called it near the native floor. It is not: before r3-ask-once, 43.7 ms wall was 2.6 of process startup, 11.1 of replaying the commands and some 26 of the pilot deciding and searching (4861 searches, 947134 tiles opened, none in vain). The walkthrough is nearer: 4.5 ms over 25 runs, 2.6 of it startup. Seven samples a run do not settle it, hence 4.7 to 6.3 above for the same work | — |
| [r4-audit-speed](r4-audit-speed.json) | speed | 598165 | 210464 | 6.648 | 13.254 | 5.456 | 1138 | 0.040 | 0.041 | 149.7 (140.9 + 33 µs) | browser step 58.4 µs, opening 172; 544 matches, +2555 B, 2.75 ns/call; paths 241665 matches, +6028 B, batch of 1 / 256 1532 / 1491 ns, packing 3658, Rust 3724, Rust packed 1859 | 1454 → 155 |
| [r4-audit-release](r4-audit-release.json) | release | 598165 | 210464 | 6.542 | 8.356 | 7.307 | 1138 | 0.073 | 0.073 | 243.0 (228.5 + 55 µs) | browser step 58.0 µs, opening 172 | 1454 → 155 |
| [r4-shared-world](r4-shared-world.json) | speed | 597769 | 210359 | 6.585 | 13.301 | 5.242 | 1138 | 0.039 | 0.040 | 152.6 (143.8 + 33 µs) | browser step 58.6 µs, opening 64 | 1454 → 155 |
| [r4-kept-view](r4-kept-view.json) | speed | 604383 | 213187 | 6.569 | 13.473 | 6.194 | 1138 | 0.039 | 0.040 | 156.5 (147.4 + 34 µs) | browser step 10.7 µs, opening 37 | 1454 → 155 |
| [round4-speed](round4-speed.json) | speed | 604383 | 213187 | 7.352 | 13.342 | 6.285 | 1138 | 0.040 | 0.040 | 152.4 (143.6 + 33 µs) | browser step 10.7 µs, opening 37; 544 matches, +2555 B, 2.69 ns/call; paths 241665 matches, +6028 B, batch of 1 / 256 1596 / 1508 ns, packing 3575, Rust 3902, Rust packed 1870 | 1454 → 155 |
| [round4-release](round4-release.json) | release | 604383 | 213187 | 6.627 | 8.382 | 7.866 | 1138 | 0.071 | 0.072 | 241.7 (227.6 + 53 µs) | browser step 10.7 µs, opening 37 | 1454 → 155 |
| audit: Round 3 verification | both | 598165 | 210464 | — | — | — | 1138 | 0.040 | 0.041 | 149.7 (140.9 + 33 µs) | Confirmed Round 3 rows: browser step 58.4 / 58.0 µs (vs 58.0 / 58.2), opening 172 µs (vs 171), matrix 0.040 s (vs 0.041). Direct view.mjs alternation of R2 (ea82314) vs R3 (0834edd): R2 120.9 µs / init 223.9 µs, R3 57.9 µs / init 173.5 µs (confirms R3's 120.4 µs correction; 3,763 matching views and events). No numeric corrections needed | — |
| experiment: Round 4 browser frame path | release | — | — | — | — | — | — | — | — | — | Headless Chrome overworld step+render+syncUI (3 alternating rounds, 7×200 steps each, reduced motion): 1567.5 → 1236.5 µs/step (-21.1%, adopted). Horizontal fillRect run-merging in toned/tree/block cut fillRect calls 9755 → 6521/frame (0 pixel mismatches across 1170 exhaustive checks) and metaKey caching cut 7 DOM creates/step to 0. Rejected GPU regressions: beginPath()+rect()+fill() 54.6 ms/step and CanvasPattern.setTransform() 57.2 ms/step (Skia GPU tessellation / render-pass flush) | — |
| experiment: Round 4 rejected Wasm candidates | release | — | — | — | — | — | — | — | — | — | Not adopted: serde_json::to_writer(&mut buf) added +1431 B Wasm (second Serializer<&mut Vec<u8>> monomorphization); KeyBuf canonical byte keys slowed browser step 10.7 → 18.1 µs in opt-level z (-2243 B Wasm); panic=abort gave +0 B (already default on wasm32-unknown-unknown); seed::plant taken.is_empty() fast path cut game_init 37.20 → 36.15 µs (-1.05 µs) for +265 B Wasm. Final shipped Wasm (604383 B) matched Round 3 oracle (0834edd) across all 18 runs (6 profiles × 3 seeds): 68,827 matching views and events | — |
| [r5-audit-release](r5-audit-release.json) | release | 604383 | 213187 | 7.324 | 8.340 | 8.306 | 1138 | 0.069 | 0.069 | 236.2 (222.5 + 52 µs) | browser step 10.7 µs, opening 37 | 1454 → 155 |
| [r5-audit-speed](r5-audit-speed.json) | speed | 604383 | 213187 | 6.617 | 13.489 | 5.396 | 1138 | 0.041 | 0.041 | 156.7 (147.7 + 34 µs) | browser step 10.7 µs, opening 37; 544 matches, +2555 B, 2.74 ns/call; paths 241665 matches, +6028 B, batch of 1 / 256 1542 / 1504 ns, packing 3585, Rust 3910, Rust packed 1869 | 1454 → 155 |
| audit: Round 4 verification | both | — | — | — | — | — | — | — | — | — | Confirmed: browser step 10.7 / 10.7 µs, opening 37, 604383 B shipped, matrix 0.041 s, 1138 turns, five endings, and 68827 matching views and events over 18 runs against Round 3's Wasm (0834edd) | — |
| correction: Round 4 frame path | — | — | — | — | — | — | — | — | — | — | 1236.5 µs/step came from a harness that was not kept, and stopped its clock before the canvas had drawn. The same measure in frame.mjs gives 1367 (1361 to 1380), and Round 3 1929, so the gain was real (-29% here). With the queued drawing counted, an overworld step was 2668 µs, and Round 3's 3160 (-16%). Use only `drawn` and `walk` for a frame's cost | — |
| correction: Round 4 GPU regressions | — | — | — | — | — | — | — | — | — | — | #strata-canvas was not GPU-accelerated: it already asked for `willReadFrequently`, which Chrome keeps in software. The 54.6 and 57.2 ms/step stand as measured and rejected, not re-run, but Skia's GPU was not shown to be the cause | — |
| profile: a step at 2fec37b | — | — | — | — | — | — | — | — | — | — | First 900 commands of befriend 42, still, 2596 µs each: 1865 the software canvas drawing 7423 queued rectangles (72%), 311 recording them, some 390 our own script, 10 layout, 32 the Wasm view and its parse. HUD DOM and style are under 5 µs a walking frame | — |
| experiment: Round 5 country as pixels | — | — | — | — | — | — | — | — | — | — | Adopted (0ed26c7). frame.mjs, 3 alternating rounds, 2fec37b → new, µs. Drawn step: overworld 2668 → 1296 (-51%), dialogue 2689 → 1561, all 2596 → 1316. Walking, a step every frame: main thread 2439 → 1743 a frame (-29%), 399 → 572 frames/s. Crossing: 1567 → 1004 (-36%), 597 → 943 frames/s. Rectangles a step 7423 → 72. Battle, not touched: 1046 → 1164 in the few battle steps of that trace, but 949 → 947 over 1500 commands of fight 1234. pixels.mjs: 0 of 11851 pictures differ (befriend 42; light, dark, 1440, 390, still, moving, crossings), nor any of 2348 with the canvas at 3 | — |
| experiment: Round 5 rejected canvas candidates | — | — | — | — | — | — | — | — | — | — | GPU-backed canvas: 546 → 875 frames/s until a crossing reads the picture back, then 853 to 864 against 831 to 885 in software, and battle 3713 → 2838. Doubling the pixels in script and one putImageData: walking 1774 → 1658 a frame, but script 493 → 766 and a drawn step 1211 → 1499. One sheet of paper for the whole ground in place of one a tile: not the same picture, since a tile's paper trims its neighbour's shade | — |
| audit: Round 5 verification | — | — | — | — | — | — | 1138 | — | — | — | Confirmed Round 5 via committed harnesses (2fec37b → 318c792, frame.mjs 3 alternating rounds, COMMANDS=600): drawn overworld 2603 → 1232 µs (-53%, vs R5 2668 → 1296), dialogue 2564 → 1491 (-42%, vs 2689 → 1561), all 2525 → 1253 (-50%, vs 2596 → 1316); walk 2370 → 1720 µs/frame (-27%, 411 → 562 fps, vs 2439 → 1743, 399 → 572 fps); cross 1546 → 975 µs/frame (-37%, 605 → 973 fps, vs 1567 → 1004, 597 → 943 fps). pixels.mjs: 0 of 11851 pictures differ across all 5 cases | — |
| correction: Round 5 pixel count | — | — | — | — | — | — | — | — | — | — | pixels.mjs compares 11851 pictures total across all 5 cases (3661 + 1146 + 2348 + 2348 at canvas 2× = 9503, plus 2348 at canvas 3× = 11851). The 2348 canvas-3× pictures are inside the 11851 total, not in addition to it (not 14199). Zero differ holds | — |
| experiment: Round 6 unseen paint per step | — | — | — | — | — | — | — | — | — | — | Not adopted (code unchanged). In dispatch(), synchronous render() followed by follow()'s glideRaf paints twice before the first vsync on keydown/pointerdown (2 draws vs 1; 2.004 draws/frame in frame.mjs walk), whereas held touch/gamepad repeats run in rAF every WALK=190 ms (>140 ms glide) and already paint once with 0 unseen draws. Plain deferral via scheduleRender() (frame.mjs, 3 alternating rounds vs 318c792): drawn overworld 1284 → 1283 µs (0%), cross 996 → 995 (0%), synthetic step-every-frame walk 1753 → 974 µs/frame (-44%, 550 → 601 fps); at real 60 Hz WALK=190 ms pace over 2 s, total draws fall only 92 → 91 (-1.1% keyboard) and 94 → 93 (-1.1% touch, because skipping dt=16 adds a tail glide frame; 80 ms fast repeat 143 → 119, -16.8%), 7 of 8 held touch/gamepad step frames go unpainted (+16.7 ms latency), and pixels.mjs fails with 1293/2348 diffs per moving case (3879/11851 total). Advancing eye via follow() without painting cuts 60 Hz draws 92 → 81 (-12%) and 94 → 83 (-12%, walk 974 µs/frame), but still delays 7 of 8 held touch/gamepad steps by +1 frame and fails pixels.mjs (476/2348 diffs in moving dark: [350, 36, 26, 65] across f0..f3) | — |
| closing: Blood climb plateau confirmed | both | 604383 | 213187 | — | — | 5.396 | 1138 | 0.041 | 0.041 | 156.7 (147.7 + 34 µs) | Baseline → now: matrix release 2.800 → 0.069 s (40.6×), speed 1.927 → 0.041 s (47.0×; 68.3× vs baseline); walkthrough release 70.964 → 8.306 ms (8.5×), speed 50.764 → 5.396 ms (9.4×; ~2.6 ms startup); per-step release 562.5 (ctrl 596.9: 301.4 + 1112 µs) → 236.2 ns (222.5 + 52 µs), speed 362.0 (ctrl 368.6: 167.1 + 759 µs) → 156.7 ns (147.7 + 34 µs); browser step (view.mjs) 120.4 → 10.7 µs (11.3×); game_init 223.9 → 37 µs (6.1×); frame path (frame.mjs, drawn overworld) 3160 (R3) / 2668 (R4, R6 audit 2603) → 1296 µs (R6 audit 1232, -51% to -53% vs R4), dialogue 2689 → 1561 (R6 2564 → 1491, -42%), walk 2439 → 1743 µs/frame (R6 2370 → 1720), cross 1567 → 1004 µs/frame (R6 1546 → 975), 0/11851 pixel diffs; Wasm 606571 → 604383 B raw (-2188 B), 212590 → 213187 B gzip (+597 B); Blood ports proven (544 / 241665 / 237689 matches), not adopted. Plateau confirmed across all measured surfaces | 1454 → 155 |
| [split-release](split-release.json) | release | 646292 | 230314 | 7.800 | 8.732 | 8.233 | 1126 | 0.106 | 0.109 | 462.7 (450.1 + 54 µs) | browser step 12.0 µs, opening 37 | 1454 → 155 |
| [split-speed](split-speed.json) | speed | 646292 | 230314 | 6.891 | 14.040 | 6.404 | 1126 | 0.054 | 0.056 | 236.1 (228.3 + 33 µs) | browser step 12.1 µs, opening 38; 544 matches, +2555 B, 2.71 ns/call; paths 242504 matches, +6028 B, batch of 1 / 256 1540 / 1509 ns, packing 3916, Rust 3893, Rust packed 1865 | 1454 → 155 |
| audit: standalone split frame path | both | 646292 | 230314 | — | — | 6.404 | 1126 | 0.054 | 0.056 | 236.1 (228.3 + 33 µs) | Paired frame.mjs (3 alternating rounds, COMMANDS=600, befriend 42) 0b31979 → standalone: call all 1115 → 1105 µs, dialogue 1845 → 1783, overworld 1013 → 1001, battle 738 → 703, menu 300 → 300; drawn all 1367 → 1411 µs, dialogue 1702 → 1684, overworld 1330 → 1397, battle 948 → 910, menu 1000 → 800; walk 475 → 476 fps (Task 2047 → 2040 µs/frame, Script 651 → 650, Layout 0 → 0, RecalcStyle 3 → 3); cross 912 → 921 fps (Task 1047 → 1037 µs/frame, Script 890 → 885, Layout 1 → 1, RecalcStyle 5 → 6) | 1454 → 155 |
| audit: Strata as its own site, frame path | both | 646292 | 230314 | — | — | — | 1126 | — | — | — | Masthead, foot and `web/site.css` around an unchanged game and Wasm. Paired frame.mjs (3 alternating rounds, COMMANDS=600, befriend 42) ef367b7 → own site: call all 1096 → 1097 µs, dialogue 1641 → 1651, overworld 1015 → 1017, battle 707 → 690, menu 300 → 300; drawn all 1437 → 1432 µs, dialogue 1732 → 1685, overworld 1409 → 1415, battle 914 → 890, menu 800 → 800; walk 466 → 465 fps (Task 2089 → 2092 µs/frame, Script 658 → 655, Layout 0 → 0, RecalcStyle 4 → 4); cross 916 → 916 fps (Task 1042 → 1042 µs/frame, Script 889 → 885, Layout 0 → 1, RecalcStyle 6 → 6). No change beyond the spread | — |
| audit: near wood and the cottage desk, frame path | both | 646292 | 230314 | — | — | — | 1126 | — | — | — | Picture only; engine, maps, art and Wasm unchanged. Paired frame.mjs (3 alternating rounds, COMMANDS=600, befriend 42) 77beb73 → trunks and desk: call all 1125 → 1120 µs, dialogue 1749 → 1704, overworld 1032 → 1035, battle 759 → 714; drawn all 1465 → 1483 µs, dialogue 1801 → 1755, overworld 1428 → 1463 (+2.5%), battle 983 → 952; walk 465 → 455 fps (Task 2087 → 2134 µs/frame, +2.3%, Script 662 → 680); cross 905 → 859 fps (Task 1052 → 1111 µs/frame, +5.6%, Script 890 → 945), its shrine having the wood at its back. Five of 67 rest views moved for the wood: the gate to the Grown Country, barred; the grove above the pool; Furca Rutile across the path; the first gate, barred; the Far Side, looking back through the gate. Two moved for the desk: from the cottage sill; the low shelf and the desk | — |
| audit: the fog closed at its edges, frame path | both | 646292 | 230314 | — | — | — | 1126 | — | — | — | Live words, bar and Journal only; engine and Wasm unchanged. Paired frame.mjs (3 alternating rounds, COMMANDS=600, befriend 42) 4a34a01 → fog: call all 1136 → 1132 µs, dialogue 1785 → 1747, overworld 1037 → 1040, battle 734 → 728; drawn all 1475 → 1462 µs, dialogue 1811 → 1808, overworld 1444 → 1441, battle 945 → 983; walk 457 → 456 fps (Task 2126 → 2130 µs/frame, Script 678 → 678); cross 867 → 864 fps (Task 1103 → 1107 µs/frame, Script 939 → 940). No change beyond the spread. L takes the picture all four ways to answer: 10 to 35 ms a press at 15 places, and nothing until it is pressed | — |
| [fog-phase1](fog-phase1.json) | release | 646292 | 230314 | 7.944 | 8.896 | 7.084 | 1126 | 0.106 | 0.113 | 462.1 (449.7 + 54 µs) | browser step 13.9 µs, opening 43 | 1454 → 155 |
| [fog-phase2](fog-phase2.json) | release | 654394 | 233409 | 7.074 | 9.259 | 7.785 | 1126 | 0.110 | 0.111 | 468.7 (455.5 + 57 µs) | browser step 13.6 µs, opening 42 | 1454 → 155 |
| audit of [the thread measure](THREADS.md) | release | 654394 | 233409 | — | — | — | 1126 | — | — | — | Paired frame.mjs, 3 alternating rounds, COMMANDS=600, befriend 42, 8c87d0c → 0b1734a. Call all 1124 → 1132 µs, drawn all 1478 → 1453 µs, drawn overworld 1452 → 1434, dialogue 1802 → 1735, battle 972 → 934. Walk 461 → 461 fps (Task 2107 → 2107 µs/frame), cross 866 → 863 fps (Task 1104 → 1106 µs/frame). Wasm grew by 8102 B raw and 3095 B gzip. All 67 rest views match and all 36 pilot traces and reports are identical. | — |
| [fog-phase3](fog-phase3.json) | release | 664329 | 237590 | 7.588 | 9.163 | 8.163 | 1126 | 0.108 | 0.110 | 468.8 (455.9 + 56 µs) | browser step 15.0 µs, opening 42 | 1455 → 156 |
| [fog-phase4](fog-phase4.json) | release | 665084 | 237965 | 7.472 | 9.842 | 7.999 | 1126 | 0.111 | 0.114 | 475.1 (462.0 + 56 µs) | browser step 15.3 µs, opening 42 | 1455 → 156 |
| [fog-phase5](fog-phase5.json) | release | 669648 | 239660 | 8.115 | 9.270 | 8.831 | 1126 | 0.138 | 0.141 | 548.9 (535.9 + 56 µs) | browser step 18.3 µs, opening 42 | 1455 → 156 |
| [fog-phase6](fog-phase6.json) | release | 682394 | 244598 | 8.129 | 9.372 | 8.635 | 1126 | 0.165 | 0.167 | 574.3 (561.4 + 56 µs) | browser step 18.8 µs, opening 38 | 1455 → 156 |
| [fog-phase7](fog-phase7.json) | release | 725900 | 259096 | 13.055 | 9.692 | 8.381 | 1126 | 0.194 | 0.202 | 699.7 (682.5 + 74 µs) | browser step 20.0 µs, opening 48 | 1455 → 156 |
| [fog-phase8](fog-phase8.json) | release | 834125 | 294134 | 8.445 | 9.594 | 9.416 | 1126 | 0.288 | 0.302 | 902.2 (884.9 + 75 µs) | browser step 29.8 µs, opening 47 | 1455 → 156 |
| [fog-phase9](fog-phase9.json) | release | 838235 | 295489 | 8.460 | 9.714 | 10.317 | 1126 | 0.289 | 0.300 | 906.7 (889.3 + 76 µs) | browser step 30.0 µs, opening 48 | 1455 → 156 |
| [fog-phase11](fog-phase11.json) | release | 840410 | 296924 | 7.748 | 9.858 | 9.261 | 1126 | 0.245 | 0.256 | 811.7 (794.8 + 74 µs) | browser step 27.6 µs, opening 47 | 1455 → 156 |
| [playdate-phase12](playdate-phase12.json) | release | 842556 | 298099 | 8.302 | 10.072 | 9.882 | 1126 | 0.235 | 0.251 | 764.8 (747.7 + 75 µs) | browser step 24.7 µs, opening 48 | 1455 → 156 |
| [p13-control](p13-control.json) | release | 842556 | 298099 | 8.012 | 10.285 | 10.693 | 1126 | 0.229 | 0.240 | 796.4 (778.4 + 78 µs) | browser step 23.4 µs, opening 53 | 1455 → 156 |
| [p13-final](p13-final.json) | release | 850617 | 299145 | 8.664 | 10.338 | 9.410 | 1126 | 0.138 | 0.144 | 570.5 (567.2 + 15 µs) | browser step 11.4 µs, opening 16; 544 matches, +2555 B, 2.99 ns/call; paths 258404 matches, +6028 B, batch of 1 / 256 1532 / 1502 ns, packing 4660, Rust 4454, Rust packed 1878 | 1455 → 156 |

### Phase 14 · Simulator, 24 December 2026

Apple M3 Max, SDK 3.1.2, native release dylib. One tour to warm, one to
measure, a single picture per update. Rust Instant around draw_begin through
the copy to getFrame and markUpdatedRows. No file writes, display refresh,
scene preparation, text or game turns inside that clock. Chrome tests were
also running. The maximum includes any time the host took away.

| Simulator wall time | pictures | median ms | max ms |
| --- | ---: | ---: | ---: |
| At rest | 71 | 0.218 | 0.500 |
| In a step | 71 | 0.207 | 0.581 |
| In a turn | 71 | 0.200 | 2.577 |
| All | 213 | 0.206 | 2.577 |

All 2,658,240 bytes match the previous Arm frame dump. Against the web at
400×240 the median difference is 8 pixels and the largest 296. Reproduce
with the bench build and playdate/report.py in [PLAYDATE.md](../PLAYDATE.md).

The separate Unicorn run repeated phase 13 (24.7 / 47.4 ms modelled at two
cycles per instruction, 44 within 20 ms). There is no device timing.

#### Phase 14 · Device build (static, no hardware timing)

`sh playdate/build.sh device`, SDK 3.1.2, arm64 GCC 16.2.0 / binutils 2.47
with newlib 9-2019-q4-major archives, Rust 1.100.0 `thumbv7em-none-eabihf`:

| Artifact / metric | Value |
| --- | ---: |
| `pdex.elf` `.text` | 921,624 B |
| `pdex.elf` `.data` | 2,989,816 B (incl. 2,989,112 B `opening.bin`) |
| `pdex.elf` `.bss` | 157,176 B |
| `pdex.elf` total | 4,068,616 B |
| `Strata.pdx/pdex.bin` | 885,838 B |
| `Strata.pdx` total | 895,954 B |
| Largest `.stack_sizes` frame | 1,704 B (`GameState` deserialize; 2,000 B budget met) |
| Largest `playdate/` frame | 1,048 B (`draw_figures`) |

No Playdate hardware was used; these are static artifact and stack-frame
sizes only, not runtime timings.

### Phase 15 · Hardware (Playdate OS 3.1.2, Cortex-M7, 24 December 2026)

Real console measures on `PDU1-Y011515` (`dvt1`, `pcbver=0x01`, Playdate OS
`3.1.2` build `213590`, Cortex-M7 at 168 MHz, single-precision `fpv5-sp-d16`).
Measured via `StrataMeasure.pdx` (`playdate/build.sh measure`, `pdex.bin`
934,176 B, 0 `MOVW`/`MOVT`, 0 `.f64`/`d16..d31`, max stack frame 1,720 B)
using `getElapsedTime()` around each pass and `present()`, with atomic
allocator counters. **Real hardware evidence — kept strictly separate from
Unicorn counts and Simulator host wall times.**

| Hardware frame timing (Doorstep) | Frames | min ms | median ms | p99 ms | worst ms | Over 20 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Opening country, `render` | 19 | 36.916 | 49.026 | 62.362 | 62.362 | 19 of 19 |
| Opening country, `draw` | 19 | 37.488 | 49.372 | 62.765 | 62.765 | 19 of 19 |
| Opening country, `update` | 19 | 39.949 | 52.374 | 67.857 | 67.857 | 19 of 19 |
| Moving Doorstep sweep, `render` | 95 | 24.912 | 44.795 | 60.903 | 62.016 | 95 of 95 |
| Moving Doorstep sweep, `draw` | 95 | 25.942 | 45.153 | 61.990 | 62.563 | 95 of 95 |
| Moving Doorstep sweep, `update` | 95 | 25.967 | 45.187 | 61.990 | 62.586 | 95 of 95 |
| Opening turns (`input`) | 63 | 0.051 | 2.263 | 23.544 | 60.842 | 3 of 63 |

Doorstep benchmark poses (`render` / `draw` ms): `bench_rest` `(5,17,0°)`
`36.103 / 37.283`, `bench_step` `(5,17.5,0°)` `39.070 / 40.322`, `bench_turn`
`(5,17,315°)` `38.589 / 40.052`.

Per-pass median / worst ms across 98 Doorstep sweep frames: `ground`
`15.288 / 28.415`, `stands` `14.627 / 29.355`, `outline` `4.985 / 8.149`,
`blocks` `3.457 / 5.708`, `develop` `3.002 / 3.245`, `figures`
`1.316 / 17.478`, `prep` `1.008 / 1.560`, `present` `0.606 / 0.819`, `mix`
`0.243 / 0.817`.

| Hardware boot / heap | Value |
| --- | ---: |
| Boot (`Game::new()`) | 1,688.4 ms |
| Post-boot Rust live / peak | 777,495 / 783,172 B (`+8-hdr` 899,664 / 904,112 B, 13,673 allocs) |
| Post-opening Rust live / peak | 780,751 / 789,107 B (`+8-hdr` 903,504 / 911,896 B, 16,013 allocs) |
| Post-sweep Rust live / peak | 780,751 / 789,107 B (0 leak across 98 frames) |
| OS `mem alloced` (boot / opening) | 921,324 / 925,736 B |
| OS `mem reserved` (boot / opening) | 5,260,480 / 5,267,168 B |
| OS `mem total` | 16,416,308 B (11,149,140 B unreserved after opening) |

Static `Strata.pdx` after `-Zbuild-std=core,alloc`, `-fp64,-d32` and the
`store()` fix: `pdex.elf` `.text` 913,936 B, `.data` 2,989,816 B,
`.bss` 157,176 B (4,060,928 B total); `pdex.bin` 881,485 B; largest
`.stack_sizes` frame 1,704 B (600 entries).

### Phase 16 · Slice 1 — Launcher card (static bundle, 24 December 2026)

Added runtime-independent 1-bit launcher assets (`playdate/card.mjs`,
`imagePath=launcher` in `playdate/pdxinfo`): `launcher/card.pdi` 1,341 B
(350×155), `launcher/launchImage.pdi` 1,839 B (400×240), `launcher/icon.pdi`
175 B (32×32); 3,355 B total packed (4,436 B source PNGs). `pdex.bin` unchanged
at 881,485 B; `pdxinfo` 145 B; `Roobert-10-Bold.pft` 9,990 B; device
`Strata.pdx` total 894,975 B.

Card fix, same day: without the `rastreus.com` line, `card.pdi` 1,109 B,
`launchImage.pdi` 1,500 B, `icon.pdi` 175 B; 2,784 B packed (3,758 B source PNGs),
`Strata.pdx` 894,404 B, `pdex.bin` byte-identical at 881,485 B.

### Phase 16 · Slice 2 — `playdate-blood` spike (24 December 2026)

Pinned `kubukoz/playdate-blood` at `f46b99d8e744077fa4fadec8e605097d991db24d`
(Apache License 2.0) with Blood `0.0.22`, Playdate SDK `3.1.2`, Apple Clang
`21.0.0`, and `blood/playdate-spike/arm-gcc.sh`. Evidence kinds kept strictly
separate (static device ELF/stack vs real console hardware timing; no Unicorn
or Simulator wall times blended).

| Static device build | `pdex.elf` `.text` / `.data` / `.bss` | `pdex.bin` | Max reachable stack | `MOVW`/`MOVT` | `.f64`/`d16..31` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `examples/bloodstream` | 25,320 / 512 / 1,160 B (26,992 B) | 15,784 B | 1,816 B (`std.rt.print_f64`; `update` 368 B) | 0 | 0 |
| `StrataSpike` (no core/raycaster) | 21,820 / 528 / 1,176 B (23,524 B) | 16,153 B | 1,816 B (`std.rt.print_f64`; `update` 768 B) | 0 | 0 |

Real hardware (`PDU1-Y011515`, Playdate OS `3.1.2`, Cortex-M7 at 168 MHz):

- `Bloodstream`: booted cleanly (0 crash), `frame count: 367`, `frame time:
  10.318 ms` (50 fps), `mem alloced: 114,072 B`, `mem reserved: 141,344 B`,
  `game: 42.0%`, `audio: 6.2%`.
- `StrataSpike` (`Game` 36,816 B, `shore.bin` 24,064 B, 1 warmup + 64 measured
  frames of naive per-cell Bayer develop + `write_frame` + `draw_bar` +
  `mark_updated_rows`): **4.528 ms min · 4.621 ms median · 4.855 ms max**;
  `mem alloced: 80,160 B`, `mem reserved: 143,392 B`, `game: 0.2%` idle after
  burst; **0 byte diffs across all 12,000 visible bytes** (400×240) vs
  `target/playdate/spike-ref.bin`. (Phase 15 Rust shell baseline for
  table-driven `draw_develop` + `present` alone: 3.002 + 0.606 = 3.608 ms
  median / 3.245 + 0.819 = 4.064 ms worst.)

### Phase 17 · Blood core I (24 December 2026)

`sh blood/gate.sh`, Blood `0.0.22`, on the host. Stack is `clang -O2 -fstack-usage` for the
Cortex-M7 through playdate-blood's `retarget.awk`. No console was used, and nothing was timed.

| Blood core | Cases | Differ | Functions reached | Largest frame | Largest of ours | Deepest chain | Recursion | Gate Wasm | Wasm heap, settled |
|---|---|---|---|---|---|---|---|---|---|
| tables, dice, state, save | 73,808 | 0 | 487 | 1,808 B (`std.validate_utf8_nonascii`) | 1,416 B (`strata.save.read_run`) | 4,672 B | 0 | 372,304 B | 3,407,872 B, with 2 MiB of the gate's own buffers |

The whole gate takes 16 s, warm.

### Phase 18 · Blood core II (25 December 2026)

`sh blood/gate.sh`, measured as in phase 17, now with `-mno-outline`. No console was used, and
nothing was timed but the gate.

| Blood core | Cases | Differ | Functions reached | Largest frame | Largest of ours in play | Deepest chain | Recursion | Gate Wasm | Core memory, tables included |
|---|---|---|---|---|---|---|---|---|---|
| maps, graph, seeding, threads, roads and folk as well | 251,717 | 0 | 1,202 | 1,912 B (`gate.put_hub`); 1,808 B (`std.validate_utf8_nonascii`) | 1,376 B (`strata.save.read_run`) | 5,656 B, 1,552 B of it the gate's | 0 | 1,439,725 B | 1,441,792 B, 912,122 B of it constants |

Phase 17's 3,407,872 B counted the gate's two 1 MiB buffers and the 1 MiB stack that comes with
a Wasm. Counted as here it was 262,144 B. The whole gate takes 39 s, warm.

### Phase 19 · Blood core III (25 December 2026)

`sh blood/gate.sh`, which now plays the Cortex-M7 build in unicorn 2.1.4 as `perf/playdate.py`
does: 168 MHz at two cycles to an instruction, and only the step itself counted. No console was
used.

| Turn | Worst | New journey | Longest talk | Journey, median / p99 | Step, asks / bytes |
|---|---|---|---|---|---|
| control: as first ported | 474.5 ms | 39,857,300 instructions, 474.5 ms | 3,701,130, 44.1 ms | 0.069 / 451.9 ms | 5 / 1,512 B |
| candidate: near ground cut, and a map read where it lies | 44.1 ms | 504,677 (seed 7), 6.0 ms | 44.1 ms | not run whole | 5 / 1,512 B |
| candidate: hubs, marks and links cut; decisions gone through once a question | 6.3 ms | 2.5 ms (seed 42) | 529,188, 6.3 ms | not run whole | 5 / 1,512 B |
| **adopted: once a talk** | 2.94 ms | 217,353, 2.59 ms | 246,910, 2.94 ms | 0.068 / 2.4 ms | 5 / 1,512 B |

The candidates were measured on samples, and the last row on the gate's 37,706 turns. Most of the
journey's dearest one in a hundred are new runs, which its cases begin 43 times.

| Blood core | Cases | Commands | Differ | Functions reached | Largest frame | Largest of ours in play | Deepest chain | Recursion | Gate Wasm | Core memory, tables included |
|---|---|---|---|---|---|---|---|---|---|---|
| step, dialogue, Doorstep and raising as well | 308,431 | 377,319 | 0 | 1,554 | 1,912 B (`gate.put_hub`); 1,808 B (`std.validate_utf8_nonascii`) | 1,368 B (`strata.step.on_the_ground`, `strata.save.read_run`) | 5,824 B, 656 B of it the gate's | 0 | 1,653,203 B | 1,507,328 B, 979,451 B of it constants |

The whole gate takes 72 s, warm.

### Phase 20 · Blood core IV (25 December 2026)

`sh blood/gate.sh`, measured as in phase 19. A turn of a battle is now held to a step's 64
allocations and 16 KB as well as to 5 ms. The turns below were counted once, whole; the gate
itself counts a sample of them. No console was used.

| Turns of a battle | Counted | Median | p99 | Worst | Asks, median / most | Bytes, median / most |
|---|---|---|---|---|---|---|
| the journey | 187 | 2,984 instructions, 0.036 ms | 11,831, 0.14 ms | 12,082, 0.14 ms | 4 / 10 | 296 / 2,320 B |
| the 36 runs, by quarters | 8,701 | 4,119 to 4,566, 0.05 ms | 42,190, 0.50 ms | 44,430, 0.53 ms | 5 to 6 / 18 | 408 to 416 / 4,744 B |
| the new cases, by halves | 48,203 | 2,478 to 2,551, 0.03 ms | 40,284, 0.48 ms | 45,124, 0.54 ms | 3 / 26 | 184 / 2,864 B |

| Blood core | Cases | Commands | Turns of a battle | Differ | Functions reached | Largest frame | Largest of ours in play | Deepest chain | Deepest in a battle | Recursion | Gate Wasm | Core memory, tables included |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| battles as well | 311,940 | 445,622 | 63,507 | 0 | 1,630 | 1,976 B (`strata.parse.thread`, at the desk) | 1,368 B (`strata.step.on_the_ground`, `strata.save.read_run`) | 5,824 B, 656 B of it the gate's | 4,832 B, 656 B of it the gate's | 0 | 1,688,442 B | 1,507,328 B |

The worst turn of any kind was 2.84 ms, on the gate's sample. The whole gate took 45 s and
77 s, warm. Phase 19's took 45 s on the same day, where its own record has 72 s.

### Phase 21 · Blood core V (25 December 2026)

`sh blood/gate.sh`, playing the Arm Cortex-M7 build of `blood/shell/` across the whole
4,315-command journey in Unicorn 2.1.4 at 168 MHz, two cycles per instruction. No console
was timed.

| `shell.elf` (4,315 turns) | Turn med / p99 / worst | Stack runtime / static | Journey heap | Core heap (peak) | Step asks / bytes | Save / Start |
|---|---|---|---|---|---|---|
| control: initial draft | 0.341 / 7.397 / 10.568 ms | 5,560 / 8,728 B | 97,856 B | 395,648 B | 81 / 41,880 B | 8.586 / 2.465 ms |
| candidate: `sanctuary_count`, compact views, `GRAFT_HUBS`, `@inline(never)` save, `words.seek`, `entity_views` split | 0.306 / 4.291 / 7.182 ms | 4,608 / 5,984 B | 54,744 B | 314,688 B | 14 / 15,640 B | — |
| candidate: flat `GRAFTS`, reverted `graph.blood` `==`, `with_capacity` | 0.306 / 3.603 / 6.056 ms | 4,608 / 5,984 B | 53,272 B | 311,744 B | 12 / 13,400 B | — |
| **adopted: unsaved `Decision` `hub_row`/`node_row` cache** | **0.306 / 2.508 / 3.967 ms** | **4,608 / 5,984 B** | **55,320 B** | **313,792 B** | **12 / 13,400 B** | **8.533 / 2.417 ms** |

Pictures kept for the heaviest map: 6,137,186 B (limit 8,388,608 B). Worst turn parts:
`tell` 207,052, `changed` 7,340, `glance` 89,406, `entities` 68,800, `parts` 199,096
instructions. Unjudged: `opening_ms` 30.64 ms, `image` 26,723,288 B, `handed` 4,320.
On `turns.py` (44,840 turns): worst 2.622 ms, battle worst 0.532 ms / 26 asks / 4,552 B,
step 5 asks / 1,512 B.

| Blood core | Cases | `seen` scripts / cmds / looks | Differ | Functions (`gate` / `shell`) | Largest frame (`gate` / `shell`) | Deepest chain (`gate` / `shell`) | Recursion | `gate.wasm` | `shell.wasm` | `strata-pilot` |
|---|---|---|---|---|---|---|---|---|---|---|
| seam, views, `Kept`, `ViewWriter`, pilot as well | 312,522 | 582 / 450,167 / 331,716 (of which the walkthrough 1 / 1,126 / 1,127) | 0 | 1,676 / 1,439 | 1,976 B (`strata.parse.thread`) / 1,808 B (`std.validate_utf8_nonascii`; ours 1,768 B) | 5,784 B / 5,984 B | 0 | 1,705,927 B | 1,628,473 B | 1,590,841 B |

The whole gate took 72 s, warm (`1:11.88`).

### Phase 22 · Playdate Blood shell I (25 December 2026)

Three evidence kinds are kept strictly separate below: static device build,
Unicorn Cortex-M7 emulator instruction counts, and real hardware.

**1. Static device build (`sh blood/playdate/build.sh device`, `playdate-blood` `f46b99d8`)**

| Target | Size | Relocs / VFP | Reachable fns / recursion | Max `.su` frame | Deepest chain |
|---|---|---|---|---|---|
| `StrataBlood.pdx` (`pdex.elf` / `pdex.bin`) | 1,347,516 B (`.text` 1,346,532 / `.data` 528 / `.bss` 456) / **450,942 B** | 0 `R_ARM_THM_MOV[WT]`, 0 `.f64`/`d16..d31` | 2,133 / 0 | 1,408 B (`strata.step.on_the_ground`) | 6,552 B |
| the same, reviewed | 1,295,984 B (`.text` 1,295,000 / `.data` 528 / `.bss` 456) / **410,990 B** | 0, 0 | 1,688 / 0 | 1,808 B (`std.validate_utf8_nonascii`) | 5,992 B |
| `picprobe.main` (`frames.mjs`) | — | 0 `R_ARM_THM_MOV[WT]`, 0 `.f64`/`d16..d31` | 638 / 0 | 272 B (`picture.blocks`) | 544 B |
| `picprobe`, reviewed, with its exports | — | 0, 0 | 1,821 / 0 | 1,808 B (`std.validate_utf8_nonascii`) | 5,968 B |

Art tables (all 12 maps, `STM1`, streamed one map at a time from flash):
**35,962,572 B (34.30 MB)** total on flash; largest resident map **`grown.bin` =
6,486,348 B (6.19 MB)** (limit 8,388,608 B / 8 MB).

**2. Unicorn Cortex-M7 emulator counts (2 cy/instr, 168 MHz — NOT console speed)**

`sh blood/playdate/gate.sh`: `scenes.bin` **213/213 exact** and all 12 streamed
`STM1` maps **213/213 exact** vs the frozen Rust Arm dump (**0 byte diffs, 0 bit
diffs** across 2,658,240 B).

| Pass / total (213 poses) | Rust Arm median / p99 / worst instr | Blood Arm median / p99 / worst instr |
|---|---|---|
| Total | 2,072,169 / 3,460,221 / 3,980,485 (24.67 / 47.39 ms) | 3,763,416 / 6,813,516 / 8,336,892 (44.80 / 99.25 ms) |
| `blood_land_draw` | — | 3,814,402 / 6,872,817 / 8,414,670 |
| `mix` | 12,734 / 12,734 / 12,734 | 13,925 / 13,925 / 13,925 |
| `ground` | 593,220 / 1,169,803 / 1,381,840 | 854,236 / 1,297,448 / 1,485,570 |
| `blocks` | 246,303 / 416,284 / 433,847 | 445,712 / 896,694 / 1,088,006 |
| `stands` | 394,318 / 1,618,370 / 1,755,964 | 669,940 / 2,663,078 / 2,958,505 |
| `outline` | 258,659 / 722,720 / 835,620 | 668,050 / 1,947,127 / 2,299,063 |
| `develop` | 130,594 / 130,594 / 130,594 | 216,920 / 216,924 / 216,924 |
| `figures` | 101,691 / 1,537,492 / 2,058,631 | 238,015 / 3,569,424 / 5,110,241 |

**3. Real hardware (`PDU1-Y011515`, Playdate OS 3.1.2, 25 December 2026)**

`python3 blood/playdate/profile.py run`, timed by the console's own
`getElapsedTime()`. `render` is mix to figures and the present, as in phase 15.
[console-phase22-first.tsv](console-phase22-first.tsv) is Russell's run of `5d3511c` at
07:06, and [console-phase22.tsv](console-phase22.tsv) the reviewed build's. `python3
blood/playdate/profile.py summarize FILE` reads both.

| `render`, ms | Frames | First: min / median / p99 / worst | Reviewed: min / median / p99 / worst | Over 20 ms |
|---|---:|---:|---:|---:|
| journey, at rest | 71 | 36.029 / 62.813 / 110.489 / 117.619 | 32.188 / 56.486 / 93.571 / 97.608 | all |
| journey, in a step | 71 | 36.570 / 63.131 / 108.334 / 115.405 | 34.599 / 56.194 / 91.508 / 97.662 | all |
| journey, in a turn | 71 | 36.806 / 59.693 / 93.838 / 100.947 | 34.318 / 55.450 / 81.921 / 89.342 | all |
| journey, all | 213 | 36.029 / 61.618 / 110.489 / 117.619 | 32.188 / 55.978 / 93.571 / 97.662 | all |
| Doorstep sweep, moving | 95 | 30.976 / 69.908 / 96.805 / 120.349 (another save) | 30.106 / 57.524 / 79.272 / 79.773 | all |

Without the present the first run is 61.474 median and 116.994 worst at rest, with
the Doorstep at rest 53.048, and `stands` 21.382 and `ground` 17.176 its medians there.

| Map | Bytes | Load ms | Frames | Reviewed `render`: min / median / worst ms | First: median / worst ms |
|---|---:|---:|---:|---:|---:|
| `doorstep` | 3,085,164 | 466.9 | 3 | 48.057 / 49.604 / 53.506 | 54.747 / 59.499 |
| `doorstep_pier` | 2,170,384 | 328.7 | 3 | 38.736 / 42.473 / 46.330 | 43.581 / 49.506 |
| `shallows` | 5,701,072 | 861.0 | 63 | 33.270 / 69.061 / 89.230 | 76.049 / 100.850 |
| `cottage` | 971,544 | 147.8 | 6 | 43.450 / 52.612 / 74.932 | 54.574 / 77.161 |
| `cairn_study` | 880,568 | 134.0 | 3 | 44.424 / 48.478 / 56.561 | 49.589 / 58.929 |
| `grown` | 6,486,348 | 980.7 | 24 | 47.975 / 73.379 / 97.662 | 80.356 / 117.619 |
| `conservatory` | 1,286,832 | 195.0 | 6 | 49.661 / 56.295 / 62.469 | 59.128 / 66.968 |
| `stone` | 3,425,476 | 518.2 | 24 | 40.308 / 63.302 / 80.456 | 66.838 / 88.034 |
| `loom_vault` | 1,888,868 | 286.1 | 9 | 44.172 / 49.199 / 79.667 | 51.888 / 83.631 |
| `deep` | 3,835,340 | 579.8 | 24 | 32.188 / 51.281 / 70.659 | 56.469 / 84.343 |
| `sky` | 3,811,536 | 577.0 | 36 | 34.824 / 46.613 / 56.776 | 52.623 / 64.700 |
| `quiet_rim` | 2,419,440 | 367.3 | 12 | 40.897 / 46.806 / 55.959 | 51.560 / 63.557 |

| Pass, median / worst ms | Blood, journey (213) | Blood, sweep (98) | Rust, sweep (98, phase 15) |
|---|---:|---:|---:|
| `prep` | 2.346 / 6.230 | 1.508 / 2.184 | 1.008 / 1.560 |
| `begin` | 0.252 / 1.249 | 0.249 / 1.232 | not timed |
| `mix` | 0.259 / 1.244 | 0.259 / 1.233 | 0.243 / 0.817 |
| `ground` | 17.830 / 27.004 | 17.912 / 29.473 | 15.288 / 28.415 |
| `blocks` | 5.038 / 35.098 | 4.295 / 5.875 | 3.457 / 5.708 |
| `stands` | 16.853 / 65.499 | 20.543 / 40.034 | 14.627 / 29.355 |
| `outline` | 5.770 / 19.674 | 8.707 / 14.084 | 4.985 / 8.149 |
| `develop` | 2.727 / 3.420 | 2.790 / 3.290 | 3.002 / 3.245 |
| `figures` | 2.071 / 28.367 | 1.967 / 9.944 | 1.316 / 17.478 |
| `present` | 1.089 / 1.603 | 1.090 / 1.606 | 0.606 / 0.819 |

Same save, same places, Rust and then Blood: `bench_rest` 36.103 and 42.383,
`bench_step` 39.070 and 47.300, `bench_turn` 38.589 and 48.082, moving median 44.795 and
57.524, moving worst 62.016 and 79.773. The Rust shell of phase 15 drew Lophius two
tiles off, so a few of its frames are not quite the same picture.

| Same renderer source | `pdex.bin` | Median / worst, 213 poses | `stands` median |
|---|---:|---:|---:|
| `5d3511c`, first run | 450,942 B | 61.618 / 117.619 | 21.153 |
| `5d3511c`, built and run again | 450,942 B | 62.210 / 117.338 | 21.028 |
| reviewed, first run | 410,990 B | 55.978 / 97.662 | 16.853 |
| reviewed, run again | 410,990 B | 55.918 / 98.504 | 16.817 |

In the slower build four small helpers are called from the inner loops and in the
faster they are inlined. A single frame moves by up to 8% from run to run. No
moving-frame tradeoff is adopted (Decision 18 remains Russell's).

### Review of phases 14–16, 21 and 22 (25 December 2026)

| Checked | As recorded | Now |
|---|---|---|
| Phase 17 gate, at `802afe7` | 73,808 | the same |
| Phase 21 gate | 312,522 cases, 76,550 seen, 80,481 heeded, 9 budgets | the same |
| Phase 22 gate | 213 + 213 poses, 0 differ | the same, and 213 + 98 by the live path |
| Frames held to a hash on the console | "every row" | 213 of 311 then, 311 of 311 now |
| Functions the probe's stack check follows | 638 | 1,821 |
| Save cut off at each step, Rust shell | not tried | 1 of 12 lost before, 0 after |
| Rust `Strata.pdx` with its two fixes | `pdex.bin` 881,485 B | 881,595 B, `pdex.elf` 4,061,120 B |
| Picture gate, warm | 17 s | 42 s |

The findings are in ../PLAN.md, under phase 22.

### Phase 23 · Playdate Blood shell II (25 December 2026)

Kinds of evidence are kept apart. **Nothing here is a time on the console: the rehearsal has
not run there yet.**

**1. Static device build (`sh blood/play/build.sh cartridge device`)**

| Target | `pdex.bin` | `MOVW`/`MOVT`, doubles | Functions reached | Largest frame | Deepest chain |
|---|---:|---:|---:|---:|---:|
| `StrataPlay.pdx` | 633,116 B | 0, 0 | 2,201 | 1,808 B (`std.validate_utf8_nonascii`) | 6,384 B |
| `StrataRehearsal.pdx` | 653,464 B | 0, 0 | | 1,808 B | 6,544 B |

Opening a save, by the core gate: 5,992 B before, 4,356 after. The portraits are 409,928 B, and the
maps are phase 22's.

**2. The whole journey, 4,315 commands by the buttons**

| | Mac, no window | Emulator (Cortex-M7), the console's code | Simulator | Console |
|---|---:|---:|---:|---|
| Saves read back and played on, as the Rust's | 142 | 142 | 142 | not run |
| Other sums, as the Rust's | 43 | 43 | 43 | not run |
| Presses / updates | 8,147 / 8,909 | 8,147 / 8,909 | 8,134 / 8,896 | |
| Maps / rounds of the sweep | 12 / 15 | 12 / 15 | 12 / 15 | |
| Left on the heap after the rounds | 0 | 0 B | 0 blocks | |
| Sum of every screen | 2520319517 | 2520319517 | not comparable | |
| Deepest stack seen | | 5,744 B | | |
| Most held on the heap | | 235,552 B | | |
| Allocations / instructions | | 44,361 / 24,020,370,427 | | |
| `Game` | | 6,753,128 B | | |

The Mac and the emulator do not draw words, so their sum of the screens is another one than the
Simulator's. The Simulator's run was not alone: others of the same phase were open and share its data
folder. It is to be made once more. Its slowest read of a map was 32.4 ms, which is the Mac's
time and says nothing of the console's.

**3. Saves, screens and mistakes, on the Mac**

| Checked | Result |
|---|---|
| Power cut at each step of a save, on two kinds of disk | 12 cuts, 0 lost |
| Presses at random, from 6 browser saves | 144,000, each action met, 24 of 24 opened as put away |
| Mistakes seeded | 22, of which 3 got past the first form of the gate and 0 the last |

## Phase 24 · The browser, 25 December 2026

The same 4,315 commands through the two shipping builds. Blood costs **550,287 B**
more on disk and **37,823 B** more at gzip 9 (+12.6%). A step with its written
view and events fell from **11.34 to 6.92 µs** (39% less time). Opening rose from
**15.22 to 18.47 µs**. These are Node 24 medians of three runs of `view.mjs`,
nine timed samples apiece after two warmups. Inputs are in Wasm before timing.
The timer ends before JavaScript reads the reply or draws anything.

Both clean builds matched their checked-in binaries. The Rust control is
`aa6330d`, the Blood build `9f513f6` (0.0.22, `--opt z`). The native columns
in both rows still measure the Rust CLI. Only the last timing column measures
the browser engine.

| Run | Native | Wasm B | gzip B | Wasm build s | CLI build s | Walk ms | Turns | Matrix s | Heed s | ns/step | Browser | Opening B |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|
| [p24-rust](p24-rust.json) | release | 850617 | 299145 | 8.713 | 9.723 | 9.121 | 1126 | 0.127 | 0.132 | 527.9 (524.7 + 14 µs) | browser step 11.3 µs, opening 15 | 1455 → 156 |
| [p24-blood](p24-blood.json) | release | 1400904 | 336968 | 2.120 | 10.325 | 9.324 | 1126 | 0.137 | 0.145 | 572.9 (569.6 + 15 µs) | browser step 6.9 µs, opening 18 | 1455 → 156 |

## Phase 26 · Shared console budgets, 25 December 2026

One budget table ([budgets.json](budgets.json)), parsed against `PLAYDATE.md`
verbatim by `perf/budgets.py`, now governs both shipping Blood builds. Evidence
kinds stay strictly separate: Blood Playdate uses Unicorn Cortex-M7 counts at
168 MHz (two cycles per instruction), `STM1` art manifests and clang `.su` call
graphs; Blood WASM uses Node 24 runtime timing, shadow-stack painting, a
wrapped `malloc`/`calloc`/`realloc`/`free`/`posix_memalign` probe
(`blood/browser/probe.c`), uncompressed `web/strata-country.js` cache sizes, and
headless Chrome moving turn frames. Saved run: [p26-budgets.json](p26-budgets.json).

| Budget | `PLAYDATE.md` | Blood Playdate | Blood WASM |
|---|---:|---|---|
| The country, in a moving frame | 20 ms | **MISS** 44.80 med / 99.25 worst ms (2 cy/instr) | **MET** 1.10 med / 11.30 worst ms (142 frames) |
| A turn (worst) | 5 ms | **MET** 0.306 med / 3.966 worst ms | **MET** 0.0042 med / 0.0875 worst ms |
| Stack, the core at its deepest | 6,144 B | **MET** 4,608 rt / 5,984 static B | **MET** 4,152 B (load; step 3,952 B) |
| Stack, any one function | 2,000 B | **MET** 1,808 B (`std.validate_utf8_nonascii`) | **MET** 1,440 B (fn 177) |
| Heap, a journey | 65,536 B | **MET** 55,320 B | **MISS** 248,952 B max live |
| Heap, core with world and graph | 2,097,152 B | **MET** 313,792 B peak | **MET** 1,376,256 B linear (258,528 B heap peak) |
| Heap, pictures kept to hand | 8,388,608 B | **MET** 6,486,348 B (`grown.bin`) | **MISS** 30,767,729 B (grown, uncompressed) |
| A step along a road, allocations | 64 | **MET** 12 asks | **MET** 7 med / 17 worst asks |
| A step along a road, bytes | 16,384 B | **MET** 13,400 B | **MET** 1,136 med / 13,720 worst B |
| Saving | 100 ms | **MET** 8.533 ms | **MET** 0.0353 ms (cold 0.530 ms) |
| Starting | 1,000 ms | **MET** 2.417 ms | **MET** 0.0282 ms (cold 3.455 ms) |

Summary: **Blood Playdate 10/11 MET**, **Blood WASM 9/11 MET**. No budget number
in `PLAYDATE.md` changed. On Playdate, `frame_ms` misses (Decision 18); real
hardware (`PDU1-Y011515`, OS 3.1.2, [console-phase22.tsv](console-phase22.tsv),
separate evidence kind) measured 32.188 min / 55.978 med / 97.662 worst ms over
213 journey frames. On WASM, `journey` misses because `Host` retains
`ViewWriter`'s ten cached JSON sections plus the view, events and save buffers
for JavaScript, and `pictures` misses because `web/strata-country.js` keeps
uncompressed `Float32Array` cuts and `Uint16Array` summed-area creature views
(`PLAYDATE.md` Risk #2).

## Phase 27 · The three misses

### The moving frame

[Unicorn, 213 poses](p27-picture.json), 168 MHz at two cycles an instruction.
The parent took 44.80 ms median and 99.25 worst. Caching cut columns and
reading individual figure bits brought that to 44.39 / 95.03 with a trial
ground and outline that cost more. Dropped those two changes. On axial
rays only one coordinate moves. A rigid cut needs one run of column
indices. Two lines of a magnified figure can share a coverage test when
they share depth, Bayer phase and source row. Most reduced samples fit
one word across. The same 2,658,240 bytes in each comparison, now
**39.65 / 78.73 ms**. Still over 20. Ground, stands and outline alone
have medians of 746,665, 635,426 and 668,050 instructions, where 20 ms
is 1,680,000 for the entire frame. No change to the canvas or map format.

The phase 22 console record remains 55.978 / 97.662 ms. PDU1-Y011515
enumerated over USB but macOS blocked the profile harness at directory
creation on the mounted disk. A paired control and candidate on the
console are still owed.

### Browser runs

| Run | Native | Wasm B | gzip B | Wasm build s | CLI build s | Walk ms | Turns | Matrix s | Heed s | ns/step | Isolated Blood | Opening B |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|
| [p27-control](p27-control.json) | release | 1400904 | 336968 | 2.948 | 10.287 | 8.935 | 1126 | 0.130 | 0.133 | 528.9 (525.8 + 14 µs) | browser step 6.9 µs, opening 18 | 1455 → 156 |
| [p27-reply](p27-reply.json) | release | 1402076 | 337757 | 10.476 | 26.714 | 16.473 | 1126 | 0.322 | 0.321 | 882.3 (876.4 + 26 µs) | browser step 23.1 µs, opening 43 | 1455 → 156 |

The reply run above shared the machine with the corpus gate. Its elapsed
times are under load. The wrapped allocator counts below are independent
of that load.

### The journey in Wasm

The phase 26 probe counts live allocations after init and every command.
It does not prepare a save in that loop. The separate save still belongs
to the caller until another save. The longest view in this run is 56,685 B.

| Writer | Live B at most | Worst road asks | Worst road B |
| --- | ---: | ---: | ---: |
| Ten retained sections and a copy | 248,952 | 17 | 13,720 |
| Write every section every turn | 159,320 | 116 | 43,008 |
| Edit the reply, 4 KiB scratch | 164,176 | 19 | 22,056 |
| Edit the reply, 6 KiB scratch | **166,224** | **17** | **13,720** |

The last is the smallest of these to stay within both road limits.
A 56 KiB growable buffer holds the reply and serves as its own cache.
Only a changed length moves the remaining bytes. The writer releases
oversized scratch after each turn. The ABI still lends out a contiguous
view. Blood 0.0.22's `std.rt.hot_ensure_table` reserves 1,024 slots
on freestanding Wasm for `std.hot.box_new`. The allocator sees a single
65,608 B request for that table, already over 65,536 before the game or
the reply. It stays in the count. Heap peak fell from 258,528 to 203,584 B.

The new moves also exercised the Arm instrument's forward overlap case.
On turn four of `consoled` the map's tiles key was damaged. With a forward
copy for overlapping ranges the same ELF objects passed all 5,275 handoffs.
The browser probe now copies the save before allocating its load input.
A Node Buffer slice had held a view that could detach on memory growth.

### The pictures in Wasm

Same `grown` survey as phase 26. The probe counts backing stores, now
including every row offset. It draws one 128-square figure before
counting its planes and charges all five people all 48 views apiece.
Running this counter against `eb31104` reproduced the original total.

| Kept | Before, B | After, B |
| --- | ---: | ---: |
| 15 models, all 16 angles and three grains | 10,646,160 | 4,947,504 |
| Skins | 139,776 | 139,776 |
| Ground | 74,273 | 74,273 |
| One figure view | 82,948 | 4,096 |
| 240 figure views | 19,907,520 | 983,040 |
| **Total** | **30,767,729** | **6,144,593** |

The 8,388,608 B check passes with 2,244,015 B to spare. The renderer
keeps floats from the first solid cell of each row through the last.
A tone of air never asks for depth. A figure keeps four cells in a byte.
At a distance the sampling rectangles do not overlap, so one pass through
their cells gives the same two majority votes as the summed-area tables.

A separate check visited the first overworld view on each of twelve maps,
asking for every angle before going on. With no eviction, the cuts alone
reached 10,109,992 B. Bound them to 5 MiB, retiring the least recently
used first. With that limit the largest sum in this check was 7,809,650 B,
including all 48 views for each person on the current map. The browser
keeps fronts and up to 160 side views across maps and can read the others
again from the loaded strips. As before, the shared check measures retained
typed arrays for the named map. It excludes browser image decoding, object
headers and temporary work while making a picture.

[Shared result](p27-budgets.json). Pictures now fail the gate on regression.
Only Playdate frame time and Wasm journey heap remain on the exceptions list.

## Review of phase 27

25 December 2026. [The shared table](p27-review-budgets.json). Phases 26 and 27 were
built again from their own commits on one Mac, and measured with the scripts they left.
Every number that is counted came out as recorded: 44.80 / 99.25 and 39.65 / 78.73 ms,
248,952 and 166,224 B, 30,767,729 and 6,144,593 B.

### The writer, over all 36 games

Phase 27 weighed one journey. These are the 36 runs of the matrices, 118,679 road steps.

| | Phase 26 | Phase 27 | Now |
| --- | ---: | ---: | ---: |
| Live after a command, recorded journey, B | 248,952 | 166,224 | 168,304 |
| Live after a command, most of 36, B | 249,024 | **223,640** | 169,744 |
| Peak, most of 36, B | 261,424 | **300,704** | 184,384 |
| Road step, most asks | 18 | 20 | 18 |
| Road step, most bytes | 13,720 | **51,744** | 13,720 |
| Road steps over 16,384 B | 0 | **45** | 0 |
| Any move, most bytes | 76,816 | 59,048 | 25,672 |
| Live with a save held as well, most of 36, B | 281,496 | 256,112 | 202,416 |

The longest reply is 57,833 B, by a befriender who heeds on seed 42. Phase 27 had room
for 57,344, so it doubled. Sections run to 18,291 B (bestiary), 15,419 (decisions) and
13,918 (sanctuary) where the scratch had 6,144. Lists go through 4 KiB now, a row at a
time, and the reply has 60 KiB and grows by 4. That costs the recorded journey 2,080 B.
Of the 169,744, the runtime's handle table is 65,608 and the reply 61,448. The game and
the rest of its host have the other 42,688.

The two rows of the shared table are not alike in this. The cartridge has the same handle
table, and the console's 55,320 B is of a headless shell that has none. In the emulator the
whole rehearsal holds 126,000 B beside its pictures, its own log and pages with it.

### The frame

Unicorn, 213 poses, instructions, median / most.

| Pass | Phase 26 | Phase 27 | Now |
| --- | ---: | ---: | ---: |
| mix | 13,925 / 13,925 | 13,925 / 13,925 | 13,925 / 13,925 |
| ground | 854,236 / 1,485,570 | 746,665 / 1,508,248 | 675,757 / 1,371,880 |
| blocks | 445,712 / 1,088,006 | 445,712 / 1,088,006 | 445,712 / 1,088,006 |
| stands | 669,940 / 2,958,505 | 635,426 / 2,967,690 | 635,426 / 2,967,690 |
| outline | 668,050 / 2,299,063 | 668,050 / 2,299,063 | 447,196 / 982,629 |
| develop | 216,920 / 216,924 | 216,920 / 216,924 | 216,920 / 216,924 |
| figures | 238,015 / 5,110,241 | 177,546 / 3,704,699 | 177,546 / 3,704,699 |
| **All, ms at two cycles** | 44.80 / 99.25 | 39.65 / 78.73 | **34.76 / 75.09** |

Tried and left out: a figure's bits gathered into whole bytes of the frame (74.81 against
75.02 ms at the worst, for a longer loop); the columns of a cut worked out by a function
of their own (the stands cost a tenth more until it was held inline); `weight` without
its two short ways (up to 79.20 ms). These are instructions and not the console's time.

### The pictures in Wasm

`grown` as before, 6,144,593 B. Then all twelve maps one after another, every solid from
all sixteen sides and every person from all forty-eight: 7,996,532 B at the most, on the
Shallows, 392,076 under the limit. With nothing let go it is 12,687,514. The page itself
keeps less than that: fronts and turned views together stop at 983,040 B, and this charges
2,162,688 for the Shallows alone.

### The console, paired — 25 December 2026

The run the phase 27 review prescribed, taken once the Mac and the console were
both unlocked: gate.sh and profile.py for eb31104, 27b0928 and 3f298f1, back to
back on PDU1-Y011515. All 311 frames in each build held to the Rust renderer
hashes, none differing. Journey frames, median / worst: eb31104 54.665 /
96.263 ms; 27b0928 57.846 / 115.397 ms; 3f298f1 56.614 / 117.137 ms. Phase 22
on the same console read 55.978 / 97.662 ms.

So the emulator improvement does not appear on the console. At two cycles an
instruction the renderer went 44.80 to 39.65 to 34.76 ms; on hardware the three
builds are one build, about 56 ms at the median, and the later two are worse
at the worst frame. The 20 ms budget is missed on the console by all three.
Raw runs: perf/profile-eb31104.tsv, perf/profile-27b0928.tsv,
perf/profile-3f298f1.tsv; summary perf/p27-console.json.

### Decision 18 closed — 25 December 2026

Russell accepted both remaining misses as recorded. The Playdate frame
budget (20 ms) stands missed at about 56 ms median on the console, the
number all three builds measured in the paired run; the Wasm journey heap
budget (65,536 B) stands missed at 168,304 B, its floor set by Blood
0.0.22 handle table at 65,608 B. Twenty of twenty-two budgets met. No
budget number changed. Either miss may be reopened deliberately; neither
is quietly retried.

## Phase 28 · The window and the float

25 December 2026, against `8ab5a00`. `perf/talk.py` counts one press of a button in the cartridge's own
code, in the Cortex-M7 emulator, as the difference between two runs alike but for that press and
the six updates after it. The place is before Lophius Geode on the Doorstep, 18 commands into the
journey. Raw counts: [p28-talk.json](p28-talk.json).

Instructions / ms at two cycles to each and 168 MHz.

| | `8ab5a00` | Now |
| --- | ---: | ---: |
| The window opens on who is met | 5,008,790 / 59.63 | 62,171 / 0.74 |
| The next line | 4,998,084 / 59.50 | 51,370 / 0.61 |
| The line after | 4,994,405 / 59.46 | 47,691 / 0.57 |
| A quarter turn, to where it rests | 3,010,059 / 35.83 | 15,384,865 / 183.15 |
| The step after it | 3,306,330 / 39.36 | 3,307,582 / 39.38 |
| An update in which nothing happens | 3,958 / 0.05 | 3,969 / 0.05 |

**The window costs 0.57 to 0.74 ms in the emulator and draws no second country.** `8ab5a00` drew
the whole country again for each line, which is all of its 59 ms. Now the picture there was is
kept. The type, the frame and the plates are drawn by the SDK, which the emulator has not got, so
they are in neither column. Over the whole journey the country is drawn 5,059 times, 44
of them for a talk, which has more than 600 updates. Those 44 bring in somebody who was not in the picture.

**A turn costs more, on purpose.** It is three pictures now and was one: 183 ms of work in the emulator
over three updates, for 36. All three look between two ways, and from here that is dearer
than the square view. Where she comes to rest nothing is drawn.

**No time was taken on the console.** The accepted median of about 56 ms a picture (Decision 18) is of the
renderer, which has not changed. How three pictures of a turn feel there is not known.

`pdex.bin` of `StrataPlay.pdx` is 636,421 B, from 635,929. The deepest stack by the call graph
is 6,384 B in the cartridge and 6,608 in the rehearsal, of 10,000.

## iOS Phase 4 · 27 December 2026

Clean serial sweep at `b683319`, Xcode 27.3, arm64 iOS 27.3 simulators.
[Method](../ios/README.md#release-parity-and-frame-budget). **Simulator model numbers only.**
Keep the physical proposal unverified until [Russell’s run](../ios/HARDWARE.md).
Decision 18 stays closed. Neither the device picture nor the browser journey heap
was profiled for this work.

Both phones matched all four 12,480-byte country writes including padding
and all 36 save prefixes, including legacy normalization. All four composed
images on each matched the 3× portrait screenshots. Max placed the frame at
(60,570), small at (3,555). A local control flipped a padding bit and a visible
bit in copies. The report put the shorter pose 33 prefix first at (415,239),
then pose 39 at (112,102). Each had one differing bit.

Initial Release runs with sound on missed the proposed 16.67 ms p95 in all
five traces on each simulator. Worst p95 was 22.469 ms on Max and 22.225 ms
on small. Those development runs overlapped other work. Slow frames clustered
on movement and book actions. The app now interrupts the old buffer on a
voice without stopping and restarting its player for every sound. The same
replays passed on both simulators. The final sweep also required successful
audio scheduling on every trace.

Each row covers 36 changed frames in 56 ticks, after one warm trace.
Times are milliseconds. Gaps count estimated missed refresh intervals
over the whole trace, including idle ticks. A passing p95 can hide stalls.

| Simulator | Run | p50 | p95 | Max | Gaps |
| --- | ---: | ---: | ---: | ---: | ---: |
| 18 Pro Max | 1 | 1.168 | 1.844 | 2.138 | 0 |
| 18 Pro Max | 2 | 1.107 | 1.723 | 1.786 | 0 |
| 18 Pro Max | 3 | 0.945 | 2.002 | 43.819 | 3 |
| 18 Pro Max | 4 | 1.002 | 1.838 | 1.839 | 0 |
| 18 Pro Max | 5 | 1.122 | 1.805 | 2.229 | 0 |
| 17 | 1 | 1.306 | 2.182 | 2.412 | 0 |
| 17 | 2 | 1.739 | 2.240 | 2.295 | 0 |
| 17 | 3 | 1.477 | 2.302 | 43.274 | 3 |
| 17 | 4 | 1.472 | 1.939 | 2.495 | 0 |
| 17 | 5 | 1.250 | 2.063 | 2.234 | 0 |

Cold launch through first loaded picture includes host launch and polling.
Warm-up and process memory are separate from the five p95 checks.

| Simulator | Cold ms | Warm-up max ms | Peak RSS bytes |
| --- | ---: | ---: | ---: |
| 18 Pro Max | 482.53 | 151.499 | 246,022,144 |
| 17 | 477.76 | 150.291 | 245,891,072 |
