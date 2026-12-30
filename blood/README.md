# Strata in Blood

The browser and the Playdate cartridge share `core/` (PLAN.md, the Blood arc). `picture/`, `picprobe/`, and `playdate/` are the Playdate country renderer
and all-map streaming shell (phase 22). `walkable/` and `paths/` are earlier experiments.
Everything is held to the live Rust core and CLI, which stay the reference.

From blood with ~/.blood/bin on PATH run `blood test`, then at the finish gate
`blood check && blood lint && sh gate.sh && sh diff.sh && sh diff.sh paths`. Requires Blood
0.0.28 ([changelog](https://blood-lang.org/changelog)), Clang, Rust with wasm-ld (the scripts find Rust’s bundled linker) and Node. `gate.sh`
also needs arm-none-eabi GCC and Python, and clones playdate-blood into target if it is not there.
The scripts build in target/blood and target/oracle.

Each member is a package because a Wasm build exports everything its package does. The
blood-anything CLI was unavailable, so these are direct differential tests, without a
blood-anything gate or confidence verdict.

## browser

From the root, `sh build-wasm.sh` builds `browser/` and `core/` for
`wasm32-unknown-unknown`. The build uses a fresh workspace because the Blood cache
does not track the extra object passed to the linker. No Playdate dependencies
are needed. Set `BLOOD_WASM_LD` to select a linker.

`browser.blood` holds the session, writer and buffers between calls. The seam reads
the command with the save reader’s JSON primitives. `abi.c` keeps the handle and
the addresses of the buffers and pairs the loader’s allocations with Blood’s frees.
The module imports nothing.
The writer keeps the last reply and lays only what is new over it, a small piece at a
time, and moves the rest when a section changes length. So the bytes held go by the
longest reply and not by its longest section. The loader reads the view and events before the next
step, init or successful load, and a save before the next save.

To compare a build with the last shipped Rust Wasm, from the root:

```sh
git show aa6330d:web/strata.wasm > target/rust.wasm
STRATA_ORACLE=target/rust.wasm node --test tests/wasm.test.js
node perf/view.mjs web/strata.wasm tests/journey.json target/rust.wasm
```

## core

The distinctives, the species, the dice, the state and the save; the maps and the graph, with
their parsers; what a seed deals; the threads, the roads and the people; the game itself
(`strata.step.game`, `battle.blood`, `turn.blood`); and what a shell is shown: `view.blood`,
`kept.blood`, `writer.blood` and `seam.blood`. `shell/` is a headless shell over the seam alone,
and `pilot/` is the Blood pilot and CLI instrument matching `strata-cli`.

Four files are tables, cut from the Rust and never edited: after a change in
`crates/strata-core` run `sh gate.sh cut`.

- `cast.blood`: the species and the distinctives.
- `maps.blood`: the twelve maps, the ground on each that can take a mark, and the ground near
  what a mark speaks of.
- `decisions.blood`: the graph and its threads, and the indexes a turn is quick by: the marks
  of a map, where to look for a hub's name, and what each hub's answers are to the threads.
- `prose.blood`: what the people say and where they stand, the roads, where each
  conversation is held, and every line of the story. The Rust keeps these to itself, so they are cut from its source.

The game plays on the tables. `parse.blood`, `thread_lines.blood` and the reading half of
`world.blood` make the same rows from the `.graph` and `.map` files. No shell calls them. The
gate holds them to the tables and to Rust, so that they can cut the tables when Rust is gone.

`gate.sh` checks the cut tables, prose lines and `PLAYDATE.md`'s laws (`laws.mjs`), then does:

1. It cuts the tables again and compares them with the committed ones, and holds every line
   that can be said to the Rust source, whichever Blood file it is in. `laws.mjs` holds the core
   to pure memory (no `extern`, clock, file, print or thread) and `shell/` to `strata.seam` alone.
2. `oracle/`, a Rust program of its own, pours out cases with what Rust makes of each.
   `gate.mjs` puts the same bytes through the Blood core in Wasm, by way of `gate/` and `shell/`,
   and compares every byte that comes back. It also holds the core's memory, tables included, to
   2 MiB. The parts of the corpus run side by side:
   - `runs`, `matrix`, `heed`, `spoiled`: saves, each read and written again as it was, and
     opened as the game opens it. Some are also looked at from every side (`gate/sight.blood`)
     and have a few things done to them (`gate/acts.blood`).
   - `journey`, `played0` to `played3`: games played a command at a time (`gate/steps.blood`),
     the journey and all 36 runs of the matrices, battles and all. After every command Blood
     gives what it told and the whole save.
   - `answers0`, `answers1`: every answer of the graph, wherever it can be given, and every line
     that hangs on two things, with both, either and neither.
   - `ground0`, `ground1`: a step and a reach from every tile, each way.
   - `people`: every opening and ending of a talk, lessons, battles met and left, and what the
     shore may not give away.
   - `wander0`, `wander1`: commands at random, from states at random.
   - `fights0`, `fights1`: every creature met by every kind of companion, battles played by
     chance to whatever end they come to, and battles stood at each of their edges. The oracle
     stops if there is a line in `battle.rs` that none of them says.
   - `graph`: what 10,000 seeds deal, states few journeys come to, then the graph and the maps
     as tables, as files, and as files with one line spoiled (`gate/dump.blood`).
   - `days0`, `days1`: six travellers on every map at every hour of eight days.
   - `ties0` to `ties3`: every way a thread can open, followed to its tie on 10,000 seeds. The
     one who follows is the witness in `strata-core`'s own `tests/threads.rs`, included.
   - `seen0` to `seen5`, `heeded0` to `heeded5`, `walked`, `looks-*`: whole views, kept views,
     `ViewWriter` JSON, `tile`/`walkable`, saves and refusals through `shell/shell.blood` over
     `strata.seam` alone.
   - `pilot/`: compares Blood's `--walkthrough`, `--matrix`, `--matrix --heed`, `--dump-json`
     and `--run befriend --trace` byte-for-byte with `strata-cli`, and checks every view of the
     walkthrough trace through `shell.wasm`.
3. It builds the same code for the Cortex-M7 (`gate.main` and `shell.main`). `frames.mjs` holds
   every function that can be reached to 2,000 bytes of stack and every chain of calls to 6 KB,
   and allows no recursion. The parsers' chains are measured but not held to 6 KB, since no
   console runs them.
4. It links those builds with a small heap of their own (`turns/`) and plays them in an emulator
   of the processor (`turns.py` on `turns.elf`, `budgets.py` on `shell.elf`). All ten non-picture
   budgets in `PLAYDATE.md` are checked across the full 4,315-command journey, and `consoled`
   checks the Arm shell's outputs against Rust. The first run puts unicorn in target.

The oracle uses only the public face of `strata-core`, but for `roads.rs`, which is private: it
compiles that same file again.

To add to the gate, export a question from `gate/gate.blood`, call it from `main` there so that
the console's build keeps it, and give `oracle/src/corpus.rs` the cases and Rust's answers.

In a function that reads the tables, index a table and pass what is in the row to another
function. A row of a `const` array is read where it lies, but a row of a list inside one is
copied to the stack first, and so is a list or a record that a method is called on. That costs
time as well as stack: `strata.world.tile(MAPS[m], x, y)`, never `MAPS[m].tile(x, y)`.

What is outside the contract, because no game ever wrote it: records spelled as JSON lists and
enums spelled as objects, which serde takes and Blood refuses; and counts above 32 bits in the
fields Rust calls `usize`, which the browser's Rust refuses too. The words after
`invalid save json: ` are Blood's own. Every other refusal is the same word for word, and so is
every refusal of a `.graph` or `.map` file, except that Rust panics on an entity line of a map
that is cut short, where Blood refuses it. The parsers take only ASCII space for space.

## walkable

Manual port of `TileKind::is_walkable` in crates/strata-core/src/world.rs. Only the 17
valid tile characters and masks 0–31 are defined. From low bit to high the mask carries
Vine Step, Resonant Tap, Lantern Lure, Aether Step and the Hematite Key. Update the Rust
example and case count whenever the domain changes. diff.sh compares every pair with the
real Rust method on a player.

The time is the median Node loop cost across nine warmed batches of 2,000 sweeps,
including JS calls. Inventory packing, loading and integration are excluded. Never compare
the cost of one predicate to a game step.

## paths

Manual port of `first_step` in crates/strata-core/src/pilot.rs, the search behind every
pilot walk, as `first_steps`: many searches in one call. crates/strata-cli/examples/paths.rs asks the real
Rust from every open tile of all twelve maps to every door, person, cache, seed-42 mark,
shrine and wild tile, under each set of gifts, keys, opened caches and the threshold that
changes that map. It packs the same maps, so a packing mistake fails the comparison too.
Marks on other seeds, and tiles nobody can stand on, are outside the contract.

`rust_ns` is the pilot's search. `packed_ns` is the kernel from `paths/path.blood` written in Rust on a
copy of the same bytes, which is the fair rival. `ns` is Blood by batch size, with the
tiles copied in, the call, and the answers copied out. `copy_ns` is the copy and an empty
call. `pack_ns` is the cost of making the tiles, which every new map or goal needs.

From the root record a run with `python3 perf/run.py trial-3 --native speed --slice`.
Not adopted: see the experiment row in ../perf/LEDGER.md. A walk asks for its next step,
takes it, and asks again, so there is no batch to send.

## picture, picprobe, and playdate

Phase 22 ports `perf/playdate/src/picture.rs` and `playdate/src/land.rs` to Blood over
`kubukoz/playdate-blood` (pinned in `package.lock` at `f46b99d8`).

- `picture/`: pure library (zero `@export`s, zero `Unsafe`, zero `f64`, flat `@repr(C)`
  `Canvas` 158,244 B) with `picture.blood`, `land.blood` (streaming `STM1` tables), and unit
  tests.
- `picprobe/`: `@export("pic_*")` wrappers and `picprobe.main` for Unicorn verification and
  `frames.mjs`.
- `playdate/`: `art.mjs` (all 12 standalone `STM1` map tables, <= 8 MB resident each, with
  `poses.bin`, `sweep.bin` and their Rust FNV-1a 32-bit hashes), `verify.py` (Unicorn
  Cortex-M7 differential runner), `gate.sh` (end-to-end Phase 22 gate), `build.sh` (device
  `StrataBlood.pdx`), `guard.sh` (no `MOVW`/`MOVT`, `.f64` or `d16..d31` in either build),
  `profile.py` (real-console USB profiler), and `src/main.blood` (flat `@repr(C)` `Game`
  streaming one map at a time from flash).

The gate draws each picture three ways and holds all three to the Rust renderer: from the
browser's own scenes, from the streamed tables as the browser would stage them, and from a
save through the seam and `land.prepare`, as a shell does. `frames.mjs --exports=pic_` counts
the probe's exports as called, since what `picprobe.main` does after its first sure failure is
not in the build.

From the root:

- Gate: `sh blood/playdate/gate.sh`
- Device bundle: `sh blood/playdate/build.sh device`
- Console profiling (requires an unlocked macOS session for `/Volumes/PLAYDATE` mount):
  `python3 blood/playdate/profile.py run`, and `fetch` for one that broke off

## play, cartridge, and rehearsal

Phase 23 is the whole game on a Playdate, in Blood, over the same library.

- `play/`: the shell. `held.blood` has what is kept between two updates, `hand.blood` the
  buttons and the crank, `words.blood` lines and pages, `draw.blood` the screen, `store.blood` the
  disk, `voices.blood` the eleven cues and `score.blood` the accompaniment, after
  `web/strata-score.js`. It reaches the game through `strata.seam` and `laws.mjs` holds it to that.
- `cartridge/`: the console's entries and the system menu, as `StrataPlay.pdx`. It never names
  the game. Exports can live only in an entry's own package, so they are here and not in `play`.
- `rehearsal/`: the same shell played by itself, by its buttons, through every command of
  `tests/journey.json`. Every save is read back from the disk and played on. `heap.h` counts the
  blocks of the heap that have not been given back.
- `play/art.mjs` makes the font and the portraits at each build. The SDK's Roobert 10 Bold has the
  em dash and lacks `×`, `·` and `→`, which are drawn into its free cells with `▲` and `▼`. The
  SDK's files stay out of the repository.
- `play/host.c` stands in for the console on the Mac, with no window. It also cuts the power at each
  step of a save, holds each screen's words to the screen, a talk to its window with the country over
  it, and a turned head to where it floats.

From the root:

- Gate: `sh blood/play/gate.sh`, about two minutes. The last of it plays the whole journey in the
  console's own code in the emulator, with the stack watched.
- Bundles: `sh blood/play/build.sh cartridge` and `sh blood/play/build.sh rehearsal`, each `all`,
  `sim` or `device`, in `target/blood/play`.
- In the Simulator: open `StrataRehearsal.pdx`, wait for a file named `done` in its data folder, and
  give `rehearsal.log` there to `node blood/play/oracle.mjs check`. A file named `want-shots` put
  there first asks for pictures, in `shots.bin`. One Simulator at a time: two share the folder, and
  a polite `kill` does not end one.
- On the console, with the Mac unlocked: `python3 blood/play/console.py rehearse`, then `install`.
  `Strata.pdx` and its save stay as they are.
- After a change to the web's score: `node blood/play/score.mjs`, which writes `play_tests.blood`.

## Shared budgets and save interchange

Phase 26 puts `PLAYDATE.md`'s eleven budgets in `perf/budgets.json`, read by
`blood/turns/budgets.py`, `blood/frames.mjs`, `blood/playdate/art.mjs`,
`blood/playdate/verify.py`, `perf/playdate.py`, `blood/browser/budgets.mjs`, and
`perf/budgets.py`. `perf/budgets.py` parses `PLAYDATE.md` directly and refuses
any mismatch.

From the root:

- Shared budget gate: `python3 perf/budgets.py --out perf/p27-review-budgets.json`.
  The two remaining misses, Playdate `frame_ms` and WASM `journey`, fail if they get worse
  than their record, and with `--strict` they fail as they are.
- Blood WASM budget probe: `node blood/browser/budgets.mjs [OUT_JSON]` (verifies
  `web/strata.wasm` rebuilds byte-identically, scans shadow-stack frames, wraps
  `malloc`/`calloc`/`realloc`/`free`/`posix_memalign` via `browser/probe.c`,
  replays the recorded journey and all 36 runs of the matrices, measures
  `web/strata-country.js` caches on `grown` and again across all twelve maps, and
  times moving turn frames in headless Chrome).
- Cortex-M7 Arm save interchange: `sh blood/play/interchange.sh` (runs
  `blood/cartridge` inside Unicorn with non-overwriting `rename`, checking Act I,
  Act II, Act III, Victory and `ContinueAfterVictory`).
- Browser `localStorage['strata-save-v1']` ↔ Playdate `journey.json` live
  round-trip: `node --test tests/interchange.test.js` (also part of the full
  Node test suite).
