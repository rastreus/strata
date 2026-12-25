#!/bin/sh
# The gate of the Blood core: PLAN.md, the Blood arc. Every later phase runs it again.
#   sh gate.sh        the tables, the corpus against Rust, and the console's heap, frames and turns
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

# The same objects made whole, to be played in an emulator that counts.
whole() {
    cpu="-mcpu=cortex-m7 -mthumb -mfloat-abi=hard -mfpu=fpv5-sp-d16"
    arm-none-eabi-gcc $cpu -O2 -ffreestanding -fno-builtin -fno-tree-loop-distribute-patterns -c turns/heap.c -o "$out/heap.o"
    arm-none-eabi-gcc $cpu -nostdlib -T turns/turns.ld -Wl,--gc-sections,--no-warn-rwx-segments,-z,noexecstack \
        "$out/heap.o" "$out"/arm/*.o -lgcc -o "$out/turns.elf"
    [ -x ../target/unicorn/bin/python ] || { python3 -m venv ../target/unicorn && ../target/unicorn/bin/pip install -q unicorn==2.1.4 >&2; }
}

turns() {
    "$oracle" corpus "${1%:*}" | ../target/unicorn/bin/python turns/turns.py "$out/turns.elf" "${1#*:}"
}

# The parts stand alone. Each ends with the count of what was sent, so a cut pipe fails.
parts="runs matrix heed spoiled0 spoiled1 spoiled2 graph days0 days1 ties0 ties1 ties2 ties3
    journey played0 played1 played2 played3 answers0 answers1 ground0 ground1 people wander0 wander1
    fights0 fights1"
running=
for part in $parts; do
    "$oracle" corpus "$part" | node gate.mjs "$out/gate.wasm" > "$out/$part.json" &
    running="$running $part:$!"
done
frames > "$out/frames.txt" &
running="$running frames:$!"
failed=
settle() {
    for one in $running; do
        wait "${one##*:}" || failed="$failed ${one%:*}"
    done
}
settle
for part in $parts; do cat "$out/$part.json"; done
cat "$out/frames.txt"

# The journey whole, and of the other games one case in so many.
whole
running=
costed="journey:1 played0:11 played1:11 played2:13 played3:13 answers0:7 answers1:7 ground0:23 ground1:29 people:17 wander0:7 wander1:7 fights0:11 fights1:13"
for one in $costed; do
    turns "$one" > "$out/turns-${one%:*}.json" &
    running="$running turns-$one:$!"
done
settle
for one in $costed; do cat "$out/turns-${one%:*}.json"; done
[ -z "$failed" ] || { echo "the gate is shut:$failed" >&2; exit 1; }
echo "the gate is open"
