#!/bin/sh
# The gate of the Blood core: PLAN.md, the Blood arc. Every later phase runs it again.
#   sh gate.sh        the tables, the laws, the corpus against Rust, the pilot, and the console's
#                     heap, frames, turns and budgets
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
mkdir -p "$out/cut" "$out/ir" "$out/arm" "$out/ir-shell" "$out/arm-shell" "$out/scenes" "$out/pilot"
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
node laws.mjs shell browser

blood build gate --target wasm32-unknown-unknown --emit cdylib -o "$out/gate.wasm" >&2
blood build shell --target wasm32-unknown-unknown --emit cdylib -o "$out/shell.wasm" >&2
blood build pilot --release -o "$out/pilot/strata-pilot" >&2

# The console's build, by the route of playdate-blood's own build.sh: IR for wasm32, which
# has the same 32-bit layout, sent to the Cortex-M7 instead.
arm_build() {
    entry=$1
    ir=$2
    arm=$3
    shift 3
    BLOOD_CPU=-mno-simd128 blood build "$entry" --target wasm32-unknown-unknown --emit ir -o "$ir" >&2
    for ll in "$ir"/*.ll; do
        awk -f ../target/playdate-blood/playdate/tools/retarget.awk "$ll" > "$arm/$(basename "$ll")"
    done
    ls "$arm"/*.ll | xargs -P 4 -I {} clang --target=thumbv7em-none-eabihf -mthumb \
        -mcpu=cortex-m7 -mfloat-abi=hard -mfpu=fpv5-sp-d16 -O2 -mno-movt -ffp-contract=off \
        -fno-builtin -mno-outline -ffunction-sections -fdata-sections -Wno-override-module -fstack-usage \
        -c {} -o {}.o
    node frames.mjs "$arm" "$entry" "$@"
}

frames() {
    sh playdate-spike/fetch.sh ../target/playdate-blood >&2
    # Reading the files is not for the console, which has the tables.
    arm_build gate.main "$out/ir" "$out/arm" gate.read_graph gate.read_map > "$out/frames.txt"
    arm_build shell.main "$out/ir-shell" "$out/arm-shell" > "$out/frames-shell.txt"
}

# The same objects made whole, to be played in an emulator that counts.
whole() {
    cpu="-mcpu=cortex-m7 -mthumb -mfloat-abi=hard -mfpu=fpv5-sp-d16"
    arm-none-eabi-gcc $cpu -O2 -ffreestanding -fno-builtin -fno-tree-loop-distribute-patterns -c turns/heap.c -o "$out/heap.o"
    arm-none-eabi-gcc $cpu -nostdlib -T turns/turns.ld -Wl,--gc-sections,--no-warn-rwx-segments,-z,noexecstack \
        "$out/heap.o" "$out"/arm/*.o -lgcc -o "$out/turns.elf"
    arm-none-eabi-gcc $cpu -nostdlib -T turns/turns.ld -Wl,-e,shell_play,--gc-sections,--no-warn-rwx-segments,-z,noexecstack \
        "$out/heap.o" "$out"/arm-shell/*.o -lgcc -o "$out/shell.elf"
    node ../perf/playdate/scenes.mjs ../web/strata.wasm ../tests/journey.json "$out/scenes"
    [ -x ../target/unicorn/bin/python ] || { python3 -m venv ../target/unicorn && ../target/unicorn/bin/pip install -q unicorn==2.1.4 >&2; }
}

turns() {
    "$oracle" corpus "${1%:*}" | ../target/unicorn/bin/python turns/turns.py "$out/turns.elf" "${1#*:}"
}

pilot_diff() {
    cli=../target/release/strata-cli
    (cd .. && cargo build --locked --release -p strata-cli -q)
    p="$out/pilot/strata-pilot"
    "$cli" --walkthrough --seed 42 > "$out/pilot/rust-walk.txt"
    "$p" --walkthrough --seed 42 --trace "$out/pilot/blood-walk.json" > "$out/pilot/blood-walk.txt"
    cmp "$out/pilot/rust-walk.txt" "$out/pilot/blood-walk.txt"
    "$oracle" trace "$out/pilot/blood-walk.json" | node gate.mjs "$out/shell.wasm" > "$out/pilot-walk-views.json"
    "$cli" --matrix 42 7 1234 > "$out/pilot/rust-mat.txt"
    "$p" --matrix 42 7 1234 > "$out/pilot/blood-mat.txt"
    cmp "$out/pilot/rust-mat.txt" "$out/pilot/blood-mat.txt"
    "$cli" --matrix 42 7 1234 --heed > "$out/pilot/rust-heed.txt"
    "$p" --matrix 42 7 1234 --heed > "$out/pilot/blood-heed.txt"
    cmp "$out/pilot/rust-heed.txt" "$out/pilot/blood-heed.txt"
    "$cli" --dump-json --seed 42 > "$out/pilot/rust-dump.json"
    "$p" --dump-json --seed 42 > "$out/pilot/blood-dump.json"
    cmp "$out/pilot/rust-dump.json" "$out/pilot/blood-dump.json"
    "$cli" --run befriend --seed 42 > "$out/pilot/rust-run.json"
    "$p" --run befriend --seed 42 --trace "$out/pilot/blood-journey.json" > "$out/pilot/blood-run.json"
    cmp "$out/pilot/rust-run.json" "$out/pilot/blood-run.json"
    cmp "$out/pilot/blood-journey.json" ../tests/journey.json
    echo '{"pilot":"byte-identical","walkthrough":true,"matrix":true,"heed":true,"dump_json":true,"journey_run":true,"journey_trace":true}'
}

# The parts stand alone. Each ends with the count of what was sent, so a cut pipe fails.
parts="runs matrix heed spoiled0 spoiled1 spoiled2 graph days0 days1 ties0 ties1 ties2 ties3
    journey played0 played1 played2 played3 answers0 answers1 ground0 ground1 people wander0 wander1
    fights0 fights1"
seen_parts="seen0 seen1 seen2 seen3 seen4 seen5 heeded0 heeded1 heeded2 heeded3 heeded4 heeded5 walked
    looks-days0 looks-days1 looks-answers0 looks-answers1 looks-ground0 looks-ground1 looks-people
    looks-fights0 looks-fights1 looks-wander0 looks-wander1"
running=
for part in $parts; do
    "$oracle" corpus "$part" | node gate.mjs "$out/gate.wasm" > "$out/$part.json" &
    running="$running $part:$!"
done
for part in $seen_parts; do
    "$oracle" corpus "$part" | node gate.mjs "$out/shell.wasm" > "$out/$part.json" &
    running="$running $part:$!"
done
pilot_diff > "$out/pilot.json" &
running="$running pilot:$!"
frames &
running="$running frames:$!"
failed=
settle() {
    for one in $running; do
        wait "${one##*:}" || failed="$failed ${one%:*}"
    done
}
settle
for part in $parts $seen_parts; do cat "$out/$part.json"; done
cat "$out/pilot.json" "$out/pilot-walk-views.json" "$out/frames.txt" "$out/frames-shell.txt"

# The journey whole, and of the other games one case in so many, plus all ten console budgets.
whole
running=
costed="journey:1 played0:11 played1:11 played2:13 played3:13 answers0:7 answers1:7 ground0:23 ground1:29 people:17 wander0:7 wander1:7 fights0:11 fights1:13"
for one in $costed; do
    turns "$one" > "$out/turns-${one%:*}.json" &
    running="$running turns-$one:$!"
done
"$oracle" corpus console | ../target/unicorn/bin/python turns/budgets.py "$out/shell.elf" "$out/scenes/scenes.json" > "$out/budgets.json" &
running="$running budgets:$!"
"$oracle" corpus consoled | ../target/unicorn/bin/python turns/budgets.py "$out/shell.elf" > "$out/consoled.json" &
running="$running consoled:$!"
settle
for one in $costed; do cat "$out/turns-${one%:*}.json"; done
cat "$out/budgets.json" "$out/consoled.json"
[ -z "$failed" ] || { echo "the gate is shut:$failed" >&2; exit 1; }
echo "the gate is open"
