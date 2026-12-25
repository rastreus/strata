#!/bin/sh
# Run from the repository root.
set -eu
sdk=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}
mode=${1:-sim}
case "$mode" in bench|sim|smoke|device|measure|save) ;; *) exit 2 ;; esac
if [ "$mode" = save ]; then
    mkdir -p target/playdate
    clang -O1 -Wall -fsanitize=address,undefined -DTARGET_SIMULATOR=1 -DTARGET_EXTENSION=1 -I"$sdk/C_API" \
      playdate/save_test.c -o target/playdate/save_test
    exec target/playdate/save_test
fi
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
    node playdate/card.mjs "$src"
    cp "$sdk"/Resources/Fonts/Roobert/Roobert-10-Bold.fnt "$sdk"/Resources/Fonts/Roobert/Roobert-10-Bold-table-*.png "$src/"
    features=default
    set --
    if [ "$mode" = smoke ]; then
        sed 's/com.rastreus.strata/com.rastreus.strata.smoke/' playdate/pdxinfo > "$src/pdxinfo"
        set -- "-DSMOKE=\"$out\""
    elif [ "$mode" = measure ]; then
        sed -e 's/^name=Strata$/name=Strata Measure/' -e 's/com.rastreus.strata/com.rastreus.strata.measure/' playdate/pdxinfo > "$src/pdxinfo"
        features=measure
    fi
fi
if [ "$mode" = device ] || [ "$mode" = measure ]; then
    RUSTC_BOOTSTRAP=1 RUSTFLAGS="-C target-cpu=cortex-m7 -C target-feature=+no-movt,-fp64,-d32 -Zemit-stack-sizes" \
      cargo build --manifest-path playdate/Cargo.toml --release --locked --target thumbv7em-none-eabihf --features "$features" -Zbuild-std=core,alloc
    if [ "$mode" = measure ]; then
        CFLAGS=-DMEASURE sh playdate/link.sh "$src" playdate/shim.c "$CARGO_TARGET_DIR/thumbv7em-none-eabihf/release/libstrata_playdate.a"
        pdx="$out/StrataMeasure.pdx"
    else
        sh playdate/link.sh "$src" playdate/shim.c "$CARGO_TARGET_DIR/thumbv7em-none-eabihf/release/libstrata_playdate.a"
        pdx="$out/Strata.pdx"
    fi
    if arm-none-eabi-readelf -r "$src/pdex.elf" | grep -qE 'R_ARM_THM_MOV[WT]'; then
        echo "error: MOVW/MOVT relocations remain in $src/pdex.elf" >&2
        exit 1
    fi
    if arm-none-eabi-objdump -d "$src/pdex.elf" | awk -F'\t' 'NF>=3 && $3 ~ /^v/{print $3, $4}' | grep -qE '\.f64|\bd(1[6-9]|2[0-9]|3[01])\b'; then
        echo "error: double-precision or d16-d31 VFP instructions remain in $src/pdex.elf" >&2
        exit 1
    fi
    "$sdk/bin/pdc" "$src" "$pdx"
    ls -la "$pdx"
    wc -c "$pdx/pdex.bin"
else
    cargo build --manifest-path playdate/Cargo.toml --release --locked --features "$features"
    clang -O2 -Wall -dynamiclib -DTARGET_SIMULATOR=1 -DTARGET_EXTENSION=1 -I"$sdk/C_API" "$@" \
      playdate/shim.c "$CARGO_TARGET_DIR/release/libstrata_playdate.a" -o "$src/pdex.dylib"
    "$sdk/bin/pdc" "$src" "$out/Strata.pdx"
fi
