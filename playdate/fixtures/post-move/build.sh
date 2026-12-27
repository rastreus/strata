#!/bin/sh
set -eu
cd "$(dirname "$0")/../../.."
export ART="$PWD/target/playdate/post-move"
mkdir -p "$ART"
node perf/playdate/scenes.mjs web/strata.wasm tests/journey.json "$ART" opening
cargo build --manifest-path playdate/Cargo.toml --locked --release --target-dir "$ART/cargo"
clang -O2 -Wall playdate/fixtures/post-move/capture.c "$ART/cargo/release/libstrata_playdate.a" -o "$ART/capture"
node blood/play/oracle.mjs saves "$ART" 11 35
