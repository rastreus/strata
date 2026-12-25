#!/bin/sh
# Run from the repository root.
set -eu
sdk=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}
mode=${1:-sim}
case "$mode" in bench|sim|smoke|device) ;; *) exit 2 ;; esac
out="$PWD/target/playdate/$mode"
src="$out/Source"
mkdir -p "$src"
export CARGO_TARGET_DIR="$PWD/target/playdate/cargo"
export ART="$out"
cp playdate/pdxinfo "$src/"
if [ "$mode" = bench ]; then
    node perf/playdate/scenes.mjs web/strata.wasm tests/journey.json "$out"
    node -e 'console.log(JSON.stringify(require(process.env.ART+"/scenes.json").scenes.map(s=>s.scene)))' > "$out/index.rs"
    set -- -DBENCH
    features=bench
else
    node perf/playdate/scenes.mjs web/strata.wasm tests/journey.json "$out" opening
    cp "$sdk"/Resources/Fonts/Roobert/Roobert-10-Bold.fnt "$sdk"/Resources/Fonts/Roobert/Roobert-10-Bold-table-*.png "$src/"
    features=default
    set --
    if [ "$mode" = smoke ]; then
        sed 's/com.rastreus.strata/com.rastreus.strata.smoke/' playdate/pdxinfo > "$src/pdxinfo"
        set -- "-DSMOKE=\"$out\""
    fi
fi
if [ "$mode" = device ]; then
    RUSTC_BOOTSTRAP=1 RUSTFLAGS="-C target-cpu=cortex-m7 -C target-feature=+no-movt -Zemit-stack-sizes" \
      cargo build --manifest-path playdate/Cargo.toml --release --locked --target thumbv7em-none-eabihf --features "$features" -Zbuild-std=core,alloc
    sh playdate/link.sh "$src" playdate/shim.c "$CARGO_TARGET_DIR/thumbv7em-none-eabihf/release/libstrata_playdate.a"
    if arm-none-eabi-readelf -r "$src/pdex.elf" | grep -qE 'R_ARM_THM_MOV[WT]'; then
        echo "error: MOVW/MOVT relocations remain in $src/pdex.elf" >&2
        exit 1
    fi
    "$sdk/bin/pdc" "$src" "$out/Strata.pdx"
    ls -la "$out/Strata.pdx"
    wc -c "$out/Strata.pdx/pdex.bin"
else
    cargo build --manifest-path playdate/Cargo.toml --release --locked --features "$features"
    clang -O2 -Wall -dynamiclib -DTARGET_SIMULATOR=1 -DTARGET_EXTENSION=1 -I"$sdk/C_API" "$@" \
      playdate/shim.c "$CARGO_TARGET_DIR/release/libstrata_playdate.a" -o "$src/pdex.dylib"
    "$sdk/bin/pdc" "$src" "$out/Strata.pdx"
fi
