# Strata SDLC audit · 26 December 2026

Baseline `fda6bb6` on main. The most useful next investment is proving which shell actually ran. The core already has a strong differential oracle.

## 1. What agents inherit

The last 50 commits touched 29 distinct files under `blood/` (43 file changes). The root Cargo workspace includes two crates and excludes the Playdate shell. There are 23 Node test files, no tracked CI workflow or dedicated lint config, and local gates in `README.md` and `blood/README.md`. Blood check and lint, generated table comparisons, `blood/laws.mjs` and Rust comparisons do different jobs. None makes the root suites exercise the C swap on its own.

A source scan found five Rust allow attributes (including module-wide allowances in `blood/oracle/src/ties.rs` and static mutable references in `perf/playdate/src/main.rs`), six Python E402 exemptions around path edits, four Clang module override flags and seven ShellCheck directives. No ESLint, TypeScript or Python type-ignore markers surfaced. Keep target-specific compiler work isolated. Replace the copied path edits with a package entry point when reorganizing the host tools.

- **Recovery.** Before `63ebc33`, `playdate/shim.c` moved the prior file aside on disks refusing replacement but restore knew only the final name. The fix recovered one lost cut in 12. Its sanitizer harness in `playdate/save_test.c` is still a separate invocation. Before `a7c0b8a`, `playdate/src/land.rs` reused initial positions for moving figures. Keep static art separate from live positions and compare a post-move frame in four directions.
- **Evidence.** `perf/budgets.py` labels modeled cycles and includes an older hardware note. `blood/playdate/profile.py` summarizes one capture at a time. The comparison in `5af2d0a` took three builds on one console to distinguish a modeled improvement from roughly 56 ms on hardware. Decision 18 in `perf/LEDGER.md` stands, including both accepted misses.
- **Intent.** `PLAN.md` phase 28 records “clank” interpreted as “crank”. The prior four-update snap made that plausible. The behavior in `2fe8ebb` and the sideload in `fda6bb6` cannot confirm the noun. Show a release-and-step clip with sound and ask Russell which cue he meant before closing that question.

## 2. A reproducible save check

`tests/interchange.test.js` accepts an existing host and font, catches build errors as skips, and builds the Rust CLI only if absent. Even its host-only fallback in `blood/play/interchange.sh` currently reaches the device build on a cold checkout.

Proposed entry point on a Mac with the documented SDK, Blood, Rust, Node and Chrome is `sh blood/play/check-saves.sh`. Run the Rust shim cut harness, build the CLI and simulator cartridge, link the host and compare a fresh browser build to the checked-in Wasm. Run the four existing interchange cases against that checkout with skips visible and fatal in this command. Keep the log under `target/`. Chrome opens `/strata/`, loads the fixture, persists to local storage and resumes via Continue. The host writes a temporary disk. Evidence is the cut/loss count, byte comparisons at 12 checkpoints, both rename modes, continuation in both directions and legacy recovery. The separate Arm run exercises instruction-level behavior. Neither proves physical disk durability.

## 3. Where stronger verification pays

1. Model the swap as a bounded state machine over absent, partial, prior and new bytes in three slots. Enumerate both rename policies, two successive cuts including during recovery, and a retry. Compare recovered bytes with the last complete versions in the C shim and `blood/play/host.c`. Shrink failures to an operation trace. A small TLA+ model could check repeated interruption before expanding the harness. Render a player chart alongside it from Save through interruption, restart, Continue and next Save.
2. Generate short seeded input sequences from the existing Rust oracle checkpoints, interleaving free looks, saves, reloads and real moves. Compare normalized legacy bytes after migration and exact bytes after subsequent commands across Rust, Wasm and host. Retain the shortest divergent prefix. Leave page layout and simple settings to Chrome and ordinary tests.

## 4. Rules and ablations

Tracked guidance consists of `AGENTS.md`, the two repo skill trees and the conversion prompt in `skills/blood-anything/agents/openai.yaml`, plus project manuals and the phase briefs. No CLAUDE.md or Cursor rules surfaced. The conversion skill suggests 0.0.19, the Blood skill installs 0.0.21, and both Playdate sections formerly specified an older release. Strata now requires Blood 0.0.25. Prefer one executable version check at build entry. The agent notes quote older Rust timings and point to `perf/playdate.py` while the shipping pair uses `perf/budgets.py`. Keep judgment about artwork, disclosure and ambiguous intent with people.

Run three paired clean checkouts per task with identical prompts and tools, hiding only the named guidance in one arm. For a shared navigation edit omit the repeated masthead instructions and compare first-pass `tests/site.test.js` results and time. For a cold cartridge build hide the generic skill install sections and compare selected versions, failed commands and time. Remove redundancy only with equal or better first-pass correctness, no extra repair and no lost coverage.

## 5. Feedback loop

For a missing Continue report, collect build, rename behavior and interruption point. Reproduce with synthetic bytes, attach the failing trace, fix the reader or writer and replay both shells. Review before release. After release verify the same sequence on a disposable device save and count repeat reports by build. Keep saves private. When a failure repeats, minimize it into the fixture corpus, retire the copied assumption and rerun the original reproduction before removing guidance.

## First work, in order

1. Move Arm setup behind the host-only exit in `blood/play/interchange.sh`. Prove it from an empty build tree.
2. Add the single save command above with current inputs and explicit failure on missing evidence.
3. Add an offline comparison of matching hardware TSV frames using the existing profile reader. Include source names, sample counts, medians and worst times.
4. Extend interruption coverage to recovery itself and repeat cuts. This needs agreement on the recovery model.
5. Automate Rust shell post-move pixel parity against the four reference views. This needs a separate capture fixture and review of rendering boundaries.
