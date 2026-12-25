#!/bin/sh
# The gate of the play shell, on the Mac: sh blood/play/gate.sh
# The console and the Simulator have their own runs of the rehearsal; see blood/README.md.
set -eu
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"
export PATH="$HOME/.blood/bin:$PATH:$HOME/.cargo/bin"
for one in play cartridge rehearsal; do (cd blood && blood check "$one"); done
node blood/play/score.mjs --check
(cd blood && blood test play)
# Both are held to the console's limits here: relocations, doubles, 2,000 B a function, 10,000 B in all.
sh blood/play/build.sh cartridge all > target/blood/play-cartridge.log 2>&1 || { tail -40 target/blood/play-cartridge.log; exit 1; }
sh blood/play/build.sh rehearsal all > target/blood/play-rehearsal.log 2>&1 || { tail -40 target/blood/play-rehearsal.log; exit 1; }
grep -h '"guard"\|"deepest"\|pdex.bin$' target/blood/play-cartridge.log target/blood/play-rehearsal.log
# Every screen's words fit it, talking keeps the country up, looking is not told to the game, no cut
# of the power loses a save, and the whole journey by the buttons is the Rust's, save by save.
sh blood/play/host.sh cartridge rehearsal
# And once more in the code the console gets, in the emulator of its processor, with the stack watched.
sh blood/play/arm.sh
echo "the play gate is open"
