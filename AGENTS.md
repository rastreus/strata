# Strata

Read README.md for commands and DESIGN.md before changing play or presentation.
Keep this a static project site: the game at the root, `bestiary/` and `country/`.
Use relative URLs throughout, including dynamic images, controller diagrams and
Wasm. Serve the project under its directory prefix when testing. Keep the browser
shell in plain HTML, CSS and JavaScript.

## Where to work

- The Cargo workspace is at the root. Keep decisions in the graph assets in
  `crates/strata-core`. The CLI is the Rust reference. The browser and Blood
  cartridge share `blood/core`. Refresh tables with `sh blood/gate.sh cut` after data
  changes. Rebuild with `sh build-wasm.sh` and include the browser binary when it changes.
- A shell reaches the core through `strata_core::seam` or Blood’s `strata.seam` alone. The laws, the
  budgets and the known debt are in `PLAYDATE.md`. Read it before changing the seam or
  starting a shell. The core stays `no_std`: no clock, file, print or thread.
- The Playdate shell lives in `playdate/` (Rust for `thumbv7em-none-eabihf` plus
  `playdate/shim.c`, built with `sh playdate/build.sh sim|smoke|bench|device`, and `save` to test
  its saves against power loss). Active SDK
  is 3.1.2 at `~/Developer/PlaydateSDK` (2.6.2 kept beside it). Device linking uses
  arm64 `/opt/homebrew/bin/arm-none-eabi-gcc` (GCC 16.2.0, binutils 2.47) with newlib
  headers/archives from `/usr/local/playdate/gcc-arm-none-eabi-9-2019-q4-major/arm-none-eabi`
  (`NEWLIB` overrides); SDK 3.1.2 `pdc` packs both GNU ld and `rust-lld` outputs
  (`sh playdate/proof.sh`). Ten of eleven budgets pass in the Cortex-M7 emulator; the
  picture still misses 20 ms (24.7 / 47.4 ms at two cycles/instruction). Simulator wall
  times are host speed, not console speed. `PLAYDATE.md` is the canonical record and
  `perf/LEDGER.md` holds the measures.
- The Blood shell for the Playdate is `blood/play`, with its entries in `blood/cartridge` and
  `blood/rehearsal`. Build and check it with `sh blood/play/build.sh` and `sh blood/play/gate.sh`.
  It installs as `StrataPlay.pdx` beside the Rust `Strata.pdx`, which stays the oracle.
- The iPhone shell is in `ios/`, for the simulator only. Its lanes and its save layer are in
  `ios/README.md`. Its game surface is BloodKit's: `ios/Surface` takes the finished one-bit frame to
  Metal through a pinned Git dependency, and no other source uses BloodKit. Everything around
  the picture is SwiftUI. Set `BLOODKIT` to a clone when the pinned commit is not on GitHub.
  The save protocol stays in `blood/play/store.blood`. What iOS does differently belongs in
  `ios/App/Storage.c`.
- The camera belongs to `web/strata-lens.js` and the view to `web/strata-country.js`.
  Turning is free. Keep the player's heading out of engine state and saves.
- Preserve the one-screen layout, keyboard, touch and gamepad controls, live
  transcript, reduced motion and theme tokens in `web/strata.css`.
- The masthead and foot are Strata's own, styled in `web/site.css` and written out in
  all three pages. Change them together. They stay outside the game's frame, and the
  game stays whole on the first screen.
- `country/` keeps the game's secrets. Never name the Stair, an ending, the sleeper,
  the chimes or any place beyond the shore and the four countries.
- `bestiary/` and the game's Bestiary share `dex.js` and `pieces.js`. Styles for the page
  alone go in `bestiary/bestiary.css`; what both use stays in `web/strata.css`.
- The game's Bestiary reads the game without advancing it. Edit species and the
  distinctive matrix only in `crates/strata-core/src`. Run `node pieces.mjs`
  to sync the tables, the index, the country page and both llms files. Keep their
  prose current too.
- Preserve original artwork. The eighty SVGs stay at the root under the names the engine
  returns. The source models for `web/views` are in `views`.
  Use `node views.mjs ID` to rebuild a strip. Never edit generated files by hand.
- Use Blood 0.0.27 ([changelog](https://blood-lang.org/changelog)) for `blood/`. Follow its README. Compare the same inputs with
  Rust before adopting a port. Profile first and record controls and candidates
  using `python3 perf/run.py LABEL` and the performance ledger.
  `perf/playdate.py` judges the Playdate budgets. Changing `web/strata-lens.js` or
  `web/strata-country.js` can stop it, since it draws their picture at another size.

## Finish

Run the full Node and Cargo suites in README.md with Chrome present. Retry
timing failures serially and compare the parent revision. Require a clean pass.
Keep all 67 rest views pixel-exact. Never record over a failing reference.
Verify seed 42 at 1,126 turns, 12 beats and victory. Both matrices must reach
all five endings. Preserve older saves and browser storage keys.

View desktop and phone screenshots of every page in both themes, check overflow and the
console, and verify theme persistence and reduced motion. Keep commits small
and topical. Use Russell Dillin <rastreus@gmail.com> as author.
