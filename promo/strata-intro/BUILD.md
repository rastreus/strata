# Strata intro

27 seconds at 1080p60. The cut uses the console frame in `web/on-playdate.png`,
19 inverted portraits from the cartridge pack and 12 turn frames from
`web/views/mola-strata.png`. The portrait indices use the sorted 80-strip
set at Strata revision `96fc671`. The 120 BPM pulse and tones are synthesized
in the film. Keep the single shutter sample for crisp pixel steps.

Run from the Strata root on Apple Silicon with Xcode command line tools,
Node 24 and FFmpeg on PATH. The checkout commands assume a fresh directory.
Bloodshot installs its own Blood 0.0.23 locally.

```sh
strata="$PWD"
git clone --branch dev https://github.com/anomalyco/bloodshot "$HOME/bloodshot"
cd "$HOME/bloodshot"
git checkout --detach 35ae2de2d11e8ca1621f56d4cba624ed9b488836
./scripts/bloodshot setup
# This revision ships a 750-line file against a <750 limit. Drop its empty doc line.
sed -i '' '2{/^\/\/\/$/d;}' src/host/encode/movie_cli.blood
mkdir -p src/examples/flagship/strata target "$HOME/strata-release"
cp "$strata"/promo/strata-intro/*.blood src/examples/flagship/strata/
node "$strata/blood/play/art.mjs" target --faces-only
cp "$strata/web/on-playdate.png" target/game.png
cp "$strata/web/views/mola-strata.png" target/mola.png

./scripts/bloodshot verify strata
./target/strata --stills target/look --at f45,f150,f305,f1090,f1203,f1212,f1380
./scripts/bloodshot strip strata target/strip.png
./scripts/bloodshot check
```

Inspect the stills and strip before rendering. Expect CLEAN and a zero check exit.

```sh
./scripts/bloodshot render strata target/strata.mp4 --preset social-x --shutter-samples 1 --shutter-deg 0
./scripts/bloodshot qa --video target/strata.mp4 --check-audio --hold 20.2..27
ffmpeg -i target/strata.mp4 -c copy -movflags +faststart "$HOME/strata-release/strata-intro.mp4"
```
