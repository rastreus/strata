# Strata in Blood

The game's core is moving here from Rust a phase at a time (PLAN.md, the Blood arc). `core/`
is what has moved. `walkable/` and `paths/` are earlier experiments. Everything is held to
the live Rust, which stays the reference, and nothing here ships yet.

From blood with ~/.blood/bin on PATH run `blood test`, then at the finish gate
`blood check && blood lint && sh gate.sh && sh diff.sh && sh diff.sh paths`. Requires Blood
0.0.22, Clang, Rust with wasm-ld (the scripts find Rust’s bundled linker) and Node. `gate.sh`
also needs `arm-none-eabi-objdump`, and clones playdate-blood into target if it is not there.
The scripts build in target/blood and target/oracle.

Each member is a package because a Wasm build exports everything its package does. The
blood-anything CLI was unavailable, so these are direct differential tests, without a
blood-anything gate or confidence verdict.

## core

The distinctives, the species, the dice, the state and the save. `core/cast.blood` and
`core/country.blood` are cut from the Rust and never edited: after a change in
`crates/strata-core` run `sh gate.sh cut`. `country.blood` has only what opening an old save
asks of the maps and the graph, until phase 18 brings the rest.

`gate.sh` takes about a quarter of a minute and does three things:

1. It cuts the tables again and compares them with the committed ones.
2. `oracle/`, a Rust program of its own that uses only the public face of `strata-core`, pours
   out saves with what Rust makes of each. `gate.mjs` puts the same bytes through the Blood
   core in Wasm, by way of `gate/`, and compares every byte that comes back. A save is asked
   for twice: read and written again as it was, and opened as the game opens it.
3. It builds the same code for the Cortex-M7, and `frames.mjs` holds every function that can be
   reached to 2,000 bytes of stack and allows no recursion.

To add to the gate, export a question from `gate/gate.blood`, call it from `main` there so that
the console's build keeps it, and give `oracle/src/corpus.rs` the cases and Rust's answers.

What is outside the contract, because no game ever wrote it: records spelled as JSON lists and
enums spelled as objects, which serde takes and Blood refuses; and counts above 32 bits in the
fields Rust calls `usize`, which the browser's Rust refuses too. The words after
`invalid save json: ` are Blood's own. Every other refusal is the same word for word.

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
