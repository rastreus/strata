#!/bin/sh
# The gate of the Blood core: PLAN.md, the Blood arc. Every later phase runs it again.
#   sh gate.sh        the tables, the corpus against Rust, and the console's heap and frames
#   sh gate.sh cut    writes the tables again, after crates/strata-core changes
set -eu
cd "$(dirname "$0")"
export PATH="$HOME/.blood/bin:$PATH:$HOME/.cargo/bin"
if ! command -v wasm-ld >/dev/null && [ -z "${BLOOD_WASM_LD:-}" ]; then
    host=$(rustc -vV | sed -n 's/^host: //p')
    export BLOOD_WASM_LD="$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld/wasm-ld"
fi
out=../target/blood/gate
rm -rf "$out"
mkdir -p "$out/cut" "$out/ir" "$out/arm"
(cd oracle && CARGO_TARGET_DIR=../../target/oracle cargo build --locked --release -q)
oracle=../target/oracle/release/strata-oracle
if [ "${1:-}" = cut ]; then
    exec "$oracle" cut core
fi

"$oracle" cut "$out/cut"
for table in "$out"/cut/*; do
    cmp "$table" "core/$(basename "$table")" || { echo "run: sh gate.sh cut" >&2; exit 1; }
done
"$oracle" prose core

blood build gate --target wasm32-unknown-unknown --emit cdylib -o "$out/gate.wasm" >&2

# The console's build, by the route of playdate-blood's own build.sh: IR for wasm32, which
# has the same 32-bit layout, sent to the Cortex-M7 instead.
frames() {
    sh playdate-spike/fetch.sh ../target/playdate-blood >&2
    BLOOD_CPU=-mno-simd128 blood build gate.main --target wasm32-unknown-unknown --emit ir -o "$out/ir" >&2
    for ll in "$out"/ir/*.ll; do
        awk -f ../target/playdate-blood/playdate/tools/retarget.awk "$ll" > "$out/arm/$(basename "$ll")"
    done
    ls "$out"/arm/*.ll | xargs -P 4 -I {} clang --target=thumbv7em-none-eabihf -mthumb \
        -mcpu=cortex-m7 -mfloat-abi=hard -mfpu=fpv5-sp-d16 -O2 -mno-movt -ffp-contract=off \
        -fno-builtin -mno-outline -ffunction-sections -fdata-sections -Wno-override-module -fstack-usage \
        -c {} -o {}.o
    # Reading the files is not for the console, which has the tables.
    node frames.mjs "$out/arm" gate.main gate.read_graph gate.read_map
}

# The parts stand alone. Each ends with the count of what was sent, so a cut pipe fails.
parts="runs matrix heed spoiled graph days0 days1 ties0 ties1 ties2 ties3"
running=
for part in $parts; do
    "$oracle" corpus "$part" | node gate.mjs "$out/gate.wasm" > "$out/$part.json" &
    running="$running $part:$!"
done
frames > "$out/frames.txt" &
running="$running frames:$!"
failed=
for one in $running; do
    wait "${one#*:}" || failed="$failed ${one%:*}"
done
for part in $parts; do cat "$out/$part.json"; done
cat "$out/frames.txt"
[ -z "$failed" ] || { echo "the gate is shut:$failed" >&2; exit 1; }
echo "the gate is open"
