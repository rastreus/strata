#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.blood/bin:$PATH"
blood --version | grep '^blood 0.0.22 '
D=$(mktemp -d "$1/build.XXXXXX")
mkdir -p "$D/play"
echo 'Workspace { members: ["core", "picture", "play"] }' >"$D/workspace.blood"
cp -R blood/core blood/picture "$D/"
for name in draw hand held score shell voices words; do cp "blood/play/$name.blood" "$D/play/"; done
cp ios/Blood/phone.blood "$D/play/"
# Leave the automatic publication trigger out until the phone has a writer.
grep -q 'if (gate || ended) && !h.put_away()' "$D/play/hand.blood"
sed -i '' '/if (gate || ended) && !h.put_away()/d' "$D/play/hand.blood"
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
    if path.name.endswith('-rt.ll'):
        assert 'target triple' not in s
    else:
        assert 'target triple = "aarch64-apple-darwin"' in s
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
for fn in size start tick display stop; do grep " T _phone_$fn$" "$D/exports"; done
mkdir -p "$1/Art"
node blood/playdate/art.mjs "$D/art"
cp -R "$D/art/maps" "$1/Art/"
node blood/play/art.mjs "$1/Art" --faces-only
