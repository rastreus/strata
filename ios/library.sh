#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.blood/bin:$PATH"
blood --version | grep '^blood 0\.0\.27 '
D=$(mktemp -d "$1/build.XXXXXX")
mkdir -p "$D/play"
echo 'Workspace { members: ["core", "picture", "play"] }' >"$D/workspace.blood"
cp -R blood/core blood/picture "$D/"
for name in draw hand held score shell store voices words; do cp "blood/play/$name.blood" "$D/play/"; done
cp ios/Blood/phone.blood "$D/play/"
sed '/name: "play"$/a\
    entry: "play.main"\
    ffi: Ffi { symbols: ["phone_*"] }
' blood/play/package.blood >"$D/play/package.blood"
node blood/laws.mjs picture "$(python3 -c 'import os,sys; print(os.path.relpath(sys.argv[1],"blood"))' "$D/play")"
(cd "$D/play" && blood pkg lock && blood build . --emit ir -o "$D/ir")
# Link the game as a library. Discard the CLI entry and desktop crash
# constructor in scratch IR only. Fail on drift in either compiler convention.
python3 - "$D/ir" <<'PY'
from pathlib import Path
import sys
main = ctor = 0
for path in Path(sys.argv[1]).glob('*.ll'):
    s = path.read_text()
    # Blood 0.0.25 emits the host triple on the runtime shard too.
    assert [line for line in s.splitlines() if line.startswith('target triple')] == [
        'target triple = "aarch64-apple-darwin"'
    ], path
    main += s.count('define i32 @main(')
    s = s.replace('define i32 @main(', 'define internal i32 @unused_main(')
    for line in s.splitlines():
        if line.startswith('@llvm.global_ctors'):
            assert '[1 x' in line and '@__blood_rt_init' in line
            ctor += 1
            s = s.replace(line, '')
    path.write_text(s)
assert (main, ctor) == (1, 1)
PY
export SDKROOT=$(xcrun --sdk iphonesimulator --show-sdk-path)
find "$D/ir" -name '*.ll' -print0 | xargs -0 -P 6 -I% xcrun clang -target arm64-apple-ios27.3-simulator -O1 -ffp-contract=off -Wno-override-module -c % -o %.o
xcrun libtool -static -o "$1/libStrata.a" "$D"/ir/*.o
xcrun nm -gU "$1/libStrata.a" >"$D/exports"
for fn in size start begin continue tick save leave display reading cards stop; do grep " T _phone_$fn$" "$D/exports"; done
mkdir -p "$1/Art"
node blood/playdate/art.mjs "$D/art"
cp -R "$D/art/maps" "$1/Art/"
node blood/play/art.mjs "$1/Art" --faces-only
# The surface the frame is shown on: BloodKit, by ios/Surface. A library of its own, so the game's is
# the same with it or without. BLOODKIT names a clone to take the pinned commit from, for a commit
# that is not on GitHub yet. The hash in the committed lock holds either to the same content.
cp -R ios/Surface "$D/Surface"
if test -n "${BLOODKIT:-}"; then
    sed -i '' "s#https://github.com/rastreus/bloodkit.git#file://$BLOODKIT#" "$D/Surface/package.blood" "$D/Surface/package.lock"
fi
(
    cd "$D/Surface"
    blood pkg fetch || { echo "BloodKit is not to be had. If its commit is not on GitHub, set BLOODKIT to a clone." >&2; exit 1; }
    blood --frozen check surface.blood
    blood --frozen build surface --release --target ios-sim-arm64 --emit staticlib --rt-prefix surface -o "$D/libSurface.a"
)
mv "$D/libSurface.a" "$1/libSurface.a"
xcrun nm -gU "$1/libSurface.a" >"$D/surface-exports"
for fn in open draw show read close; do grep " T _surface_$fn$" "$D/surface-exports"; done
if grep ' T ' "$D/surface-exports" | grep -v ' T _surface_'; then exit 1; fi
