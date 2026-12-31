# Strata intro

27 seconds at 1080p60. The cut uses the console frame in `web/on-playdate.png`,
19 inverted portraits from the cartridge pack and 12 turn frames from
`web/views/mola-strata.png`. The portrait indices use the sorted 80-strip
set at Strata revision `96fc671`. The 120 BPM pulse and tones are synthesized
in the film. Keep the single shutter sample for crisp pixel steps.

Run from the Strata root on Apple Silicon with Xcode command line tools,
Node 24 and FFmpeg 9.1 on PATH. The checkout commands assume a fresh directory.
Bloodshot installs its own Blood 0.0.23 locally.

```sh
strata="$PWD"
git clone --branch dev https://github.com/anomalyco/bloodshot "$HOME/bloodshot"
cd "$HOME/bloodshot"
git checkout --detach 3b4d35c3ca3c7fcf1c099f20fd7a50a3be2b67b4
./scripts/bloodshot setup
# Upstream fix for transparent PNG samples on macOS.
fix=1a264236a4e699fa09b93a2c033a57856266ca1d
git fetch origin "$fix"
git diff "$fix^" "$fix" | git apply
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
# Use FFmpeg 8.1.4 for the MOV metadata tests. Keep 9.1 for the film.
brew install ffmpeg@8
ff8="$(brew --prefix ffmpeg@8)"
PATH="$ff8/bin:$PATH" PKG_CONFIG_PATH="$ff8/lib/pkgconfig:${PKG_CONFIG_PATH:-}" ./scripts/bloodshot check
```

Inspect the stills and strip before rendering. Expect CLEAN and a zero check exit.

```sh
./scripts/bloodshot render strata target/strata.mp4 --preset social-x --shutter-samples 1 --shutter-deg 0
./scripts/bloodshot qa --video target/strata.mp4 --check-audio --hold 20.2..27
ffmpeg -i target/strata.mp4 -c copy -movflags +faststart "$HOME/strata-release/strata-intro.mp4"
```
