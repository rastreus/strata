# Strata on Blood 0.0.25 · 27 December 2026

Started at `e2359df` on main. Used `~/.blood/bin` on PATH and
`BLOOD_TOOLCHAIN=local`, verified as 0.0.25 (store vintage #e480e909).
The installed `share/migrations/UPGRADE.md` and `to-0.0.24.blood` governed.

## Upgrade

1. Ran `blood pkg fetch` in all 13 members of `blood/workspace.blood` and the
   separate `blood/playdate-spike` package, then `blood pkg update` in all 14.
   Each verified playdate. Both locks stayed byte-identical at
   `f46b99d8e744077fa4fadec8e605097d991db24d`. No manifest had a compiler pin.
2. Ran `blood rewrite --to 0.0.24 --from 0.0.23` in `blood/` and the spike.
   Both previews reported zero files. Repeated with `--apply` in both.
   **No rewrites applied.** No use of IoKind.NotPermitted or affected enum
   variants required a manual change. No Blood source or dependency edits.
3. The first `sh ios/library.sh` stopped at the runtime triple assertion.
   All 55 IR shards including `0021-rt.ll` now declare aarch64-apple-darwin.
   Require that exact declaration once in each shard. Keep the single main
   and single runtime constructor checks. The rebuild passed all 11 exports.
4. Updated the iOS executable version check, Strata instructions and Playdate
   notes. Historical results retain their provenance. Decision 18, archived
   measurements, test oracles and save code are unchanged.

## Verification

- **Blood checks passed.** From `blood/`, `blood check`, `blood test` (52/52)
  and `blood lint` (zero findings). Separate spike check passed.
- **Wasm passed.** `sh build-wasm.sh` changed 1,404,520 bytes to 1,339,997.
  SHA-256 `00152e8780e571766ee055c5fa634d59133f265c863955a28ab7585307426fd5`.
  Ran `node --test tests/wasm.test.js` twice with STRATA_ORACLE set to the
  Wasm from `e2359df` and from Rust `aa6330d`. Both passed 4/4 including
  journey output, saves and reopens.
- **Rust passed.** `cargo test --locked` passed 153. Built the locked release
  CLI and ran `--walkthrough --seed 42` (1,126 turns, 12 beats, victory).
  Both `--matrix 42 7 1234` and its `--heed` run reached all five endings
  in 18 runs each.
- **Core and laws passed.** `sh blood/gate.sh` verified generated tables,
  shell and browser boundaries, Rust comparisons, pilot and Arm checks.
  `sh blood/diff.sh` matched 544 tiles and `sh blood/diff.sh paths`
  matched 258,404 searches.
- **Site passed.** Ran site and subpath tests with SHOTS under /strata/.
  Reviewed light and dark desktop and phone captures for all three pages.
  No overflow, console errors or reduced-motion failures. Theme persistence
  and public disclosure checks passed.
- **Playdate pixels passed.** `sh blood/playdate/gate.sh` matched Rust for
  all 213 scene and 213 streamed poses on 12 maps, 2,658,240 bytes each,
  zero bit differences. The guarded StrataBlood device build passed.
  `sh blood/playdate-spike/build.sh all` built both spike targets.
- **Save interchange passed.** `sh blood/play/check-saves.sh` reproduced the
  checked-in Wasm byte for byte, checked 36 return prefixes and exercised
  recovery on Rust, cartridge and phone (384 phone histories each on Mac
  and simulator). All seven interchange tests ran. Seven saves made 82
  trips in all directions, including a 64-bit seed. Legacy, interrupted,
  final and resumed saves passed. No serialization changes.
- **Playdate calibration held.** `sh blood/play/gate.sh` built StrataPlay
  and StrataRehearsal for simulator and device through the unmodified
  pinned rewrite. Device binaries measured 644,740 and 657,436 bytes.
  Both passed relocation, floating point and stack guards (deepest paths
  6,280 and 6,664 bytes). Mac and Cortex-M7 Unicorn each replayed 4,315
  commands and read back 142 saves. `sh blood/play/interchange.sh` matched
  all five Arm cases byte for byte.
- **Live camera control passed.** Ran the picture gate again in an archive
  of `e2359df` with the previous compiler. Both builds matched Rust and the
  browser at the same eye for 213 journey and 98 sweep frames. The separate
  comparison to the original camera gave 210/213 in both runs (maximum eye
  delta 4.77e-7). The two sweep.bin files matched byte for byte.
- **iOS Max display and touch passed.** Ran `bash ios/sweep.sh` on clean
  `b628f7b` (local sweep `20261227-084949.DWAUQv`). The iPhone 18 Pro Max
  simulator passed the arm64 build, holds, journey, native book and trace
  checks in phases 1 and 3.
- **Max phases 2 and 4 passed.** App saves survived interrupted writes and
  repair. Late web and cartridge journeys reopened and saved identically.
  Release replay, four pinned country frames, portrait composition and
  all five p95 checks passed.
- **iPhone 17 phases 1 and 3 passed.** The simulator build, holds, native
  UI and journey passed. On each phone, the trace gave exactly the same
  3,267 bytes in the app, web, Blood cartridge and Rust shell.
- **iPhone 17 phases 2 and 4 passed.** App saves, Release replay, country
  and composition comparisons passed. Highest per-run p95 of five replays
  was 2.375 ms on iPhone 17 and 2.252 ms on Max (limit 16.67 ms).
- **Phase 5 platform passed on both.** `bash ios/platform.sh` followed
  the sweep with the late journey, snapshot, companion, intents, widget
  render checks and local Clip URL.
- **Phase 5 surfaces passed on both.** `bash ios/surfaces.sh` exercised
  Home Screen widget styles, Lock Screen and Spotlight in fresh simulators.
- **Node and Chrome passed.** The parallel `node --test tests/*.test.js`
  had timing failures. The seven affected files passed 94/94 serially on
  `e2359df`. A serial migration run overlapping that control caught the
  Bestiary viewer before scroll restoration returned to auto. Once other
  lanes finished, `node --test --test-concurrency=1 tests/*.test.js`
  passed 260/260 with zero skips, including all 67 rest views. No reference
  was re-recorded.

## Scope

No migration blocker remains. Playdate execution evidence is from the host
and Cortex-M7 emulator. Phone evidence is simulator-only. No hardware run,
store deployment or live domain test was made. The accepted Decision 18
misses remain closed. Logs and captures stay local under `target/`.
