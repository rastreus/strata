# Strata

Read README.md for commands and DESIGN.md before changing play or presentation.
Keep this a static project site. Use relative URLs throughout, including dynamic
images, controller diagrams and Wasm. Serve the project under its directory
prefix when testing. Keep the browser shell in plain HTML, CSS and JavaScript.

## Where to work

- The Cargo workspace is at the root. Keep decisions in the graph assets in
  `crates/strata-core`. The CLI and Wasm share this engine. Rebuild with
  `sh build-wasm.sh` and include the browser binary when it changes.
- The camera belongs to `web/strata-lens.js` and the view to `web/strata-country.js`.
  Turning is free. Keep the player's heading out of engine state and saves.
- Preserve the one-screen layout, keyboard, touch and gamepad controls, live
  transcript, reduced motion and theme tokens in `web/strata.css`.
- The Bestiary reads the game without advancing it. Edit species and the
  distinctive matrix only in `crates/strata-core/src`. Run `node pieces.mjs`
  to sync the tables and both llms files. Keep their prose current too.
- Preserve original artwork. The source models for `web/views` are in `views`.
  Use `node views.mjs ID` to rebuild a strip. Never edit generated files by hand.
- Use Blood 0.0.22 for `blood/`. Follow its README. Compare the same inputs with
  Rust before adopting a port. Profile first and record controls and candidates
  using `python3 perf/run.py LABEL` and the performance ledger.

## Finish

Run the full Node and Cargo suites in README.md with Chrome present. Retry
timing failures serially and compare the parent revision. Require a clean pass.
Keep all 67 rest views pixel-exact. Never record over a failing reference.
Verify seed 42 at 1,126 turns, 12 beats and victory. Both matrices must reach
all five endings. Preserve older saves and browser storage keys.

View desktop and phone screenshots in both themes, check overflow and the
console, and verify theme persistence and reduced motion. Keep commits small
and topical. Use Russell Dillin <rastreus@gmail.com> as author.
