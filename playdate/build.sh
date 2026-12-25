#!/bin/sh
# Run from the repository root.
set -eu
sdk=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}
mode=${1:-sim}
out="$PWD/target/playdate/$mode"
src="$out/Source"
mkdir -p "$src"
export CARGO_TARGET_DIR="$PWD/target/playdate/cargo"
export ART="$out"
node perf/playdate/scenes.mjs web/strata.wasm tests/journey.json "$out"
case "$mode" in
  bench)
    node -e 'console.log(JSON.stringify(require(process.env.ART+"/scenes.json").scenes.map(s=>s.scene)))' > "$out/index.rs"
    features=bench ;;
  sim)
    node playdate/art.mjs "$src"
    features=default ;;
  *) exit 2 ;;
esac
cargo build --manifest-path playdate/Cargo.toml --release --locked --features "$features"
clang -O2 -dynamiclib -DTARGET_SIMULATOR=1 -DTARGET_EXTENSION=1 -I"$sdk/C_API" \
  playdate/shim.c "$CARGO_TARGET_DIR/release/libstrata_playdate.a" -o "$src/pdex.dylib"
cp playdate/pdxinfo "$src/"
"$sdk/bin/pdc" "$src" "$out/Strata.pdx"
