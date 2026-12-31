# Strata intro

35.5 seconds at 1080p60, black on white, 120 BPM. Every picture comes out of the game:

- `capture.cjs` works the real page in Chrome on a clock of its own (`clock.js`): the pier, the
  bridge, the wood, a cottage door, a fight with Strix Burl near and far, and the page at a phone's
  width with its buttons. It leaves this film out of that last one.
- `console.c` works the Playdate cartridge: Lophius met on the road, and the walk to Hippocampus.
- `art.cjs` takes the eighty drawings from their SVGs, the turns from `web/views`, and the sound
  cues from the game's own score and instrument.
- `playdate.cjs` puts the cartridge's screen into a photograph of the console, under the
  photograph's own shading. The photograph is Panic's and is not in this repository.

All of it is light as the game ships it. Nothing is inverted and nothing is redrawn. The
film adds a beat (`sound.blood`), the cutting, and type in the wordmark's face, Cormorant
Garamond italic 500, from `web/fonts`.

The game is held on fives. At sixty a second, planks and dither moving underfoot fail the
flash check. Keep the single shutter sample, for crisp pixel steps.

Run from the Strata root on Apple Silicon with Xcode command line tools, Chrome, uv, Node 24
and FFmpeg 9.1 on PATH. The checkout commands assume a fresh directory. Bloodshot installs
its own Blood 0.0.23 locally.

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
mkdir -p src/examples/flagship/strata target/s739 "$HOME/strata-release"
cp "$strata"/promo/strata-intro/*.blood src/examples/flagship/strata/
```

The plates. `PHOTO` is the console photograph, a WebP with a clear ground.

```sh
cd "$strata"
out="$HOME/bloodshot/target/s739"
ink="format=rgb24,lutrgb=r='if(gt(val,127),252,22)':g='if(gt(val,127),252,22)':b='if(gt(val,127),250,19)'"
node promo/strata-intro/capture.cjs "$out"
node promo/strata-intro/art.cjs "$out"
sh blood/play/build.sh cartridge sim
clang -O1 promo/strata-intro/console.c blood/cartridge/build/sim/libgame.a -o target/strata-console
target/strata-console target/blood/play/cartridge-assets "$out"
node promo/strata-intro/playdate.cjs "$PHOTO" "$out/road.pbm" "$out"
ffmpeg -y -framerate 30 -f pbm_pipe -i "$out/meet.pbm" -vf "scale=1600:960:flags=neighbor,$ink" -c:v png -pix_fmt rgb24 "$out/meet.mov"
ffmpeg -y -i web/on-playdate.png -vf "scale=1600:960:flags=neighbor,$ink" -frames:v 1 -update 1 "$out/talk.png"
uvx --from 'fonttools[woff]' fonttools varLib.instancer web/fonts/cormorantgaramond-italic.woff2 wght=500 -o target/title.woff2
uvx --from 'fonttools[woff]' python -c "from fontTools.ttLib import TTFont; f = TTFont('target/title.woff2'); f.flavor = None; f.save('$out/CormorantGaramond-MediumItalic.ttf')"
```

The film. Expect CLEAN, a zero check exit, and PASS three times from `qa`.

```sh
cd "$HOME/bloodshot"
./scripts/bloodshot verify strata
# Use FFmpeg 8.1.4 for the MOV metadata tests. Keep 9.1 for the film.
brew install ffmpeg@8
ff8="$(brew --prefix ffmpeg@8)"
PATH="$ff8/bin:$PATH" PKG_CONFIG_PATH="$ff8/lib/pkgconfig:${PKG_CONFIG_PATH:-}" ./scripts/bloodshot check
./scripts/bloodshot render strata target/strata.mp4 --preset social-x --shutter-samples 1 --shutter-deg 0
./scripts/bloodshot qa --video target/strata.mp4 --check-audio
ffmpeg -y -i target/strata.mp4 -c copy -movflags +faststart "$HOME/strata-release/strata-intro.mp4"
```

The copy for the page, and its still, which is the film's own plate of the eighty.

```sh
ffmpeg -y -i target/strata.mp4 -i target/s739/strata.wav -map 0:v -map 1:a \
  -c:v libx264 -preset veryslow -tune animation -crf 26 -refs 4 -level 4.2 -profile:v high -pix_fmt yuv420p -g 600 \
  -c:a aac -b:a 128k -movflags +faststart "$strata/web/strata-intro.mp4"
ffmpeg -y -i target/s739/plate-29.png -filter_complex \
  "pad=1920:1080:320:28:color=0xfcfcfa,format=rgb24,split[a][b];[a]palettegen=max_colors=2:reserve_transparent=0[p];[b][p]paletteuse=dither=none" \
  -frames:v 1 -update 1 "$strata/web/strata-intro.png"
```
