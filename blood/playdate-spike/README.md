# playdate-blood Spike (`strata_spike`)

Shape proof for Phase 16 (Slice 2), pinning Jakub Kozłowski's
[`kubukoz/playdate-blood`](https://github.com/kubukoz/playdate-blood) at commit
`f46b99d8e744077fa4fadec8e605097d991db24d` (**Apache License 2.0**).

This is **not** the Strata port. It proves two things with Blood `0.0.27` ([changelog](https://blood-lang.org/changelog)) and
Playdate SDK `3.1.2`:

1. `playdate-blood`'s build pipeline (`wasm32` IR → `retarget.awk` → Apple Clang
   21 `thumbv7em-none-eabihf` → `arm-gcc.sh` with newlib 9-2019-q4-major) builds
   and boots both `examples/bloodstream` and a Strata-shaped bundle with 0
   `MOVW`/`MOVT` relocations, 0 `.f64`/`d16..d31` VFP instructions, and ≤ 2,000 B
   per stack frame.
2. A flat `@repr(C)` Blood `Game` state can load a Doorstep fixture cut from
   `web/strata.wasm` + `web/strata-lens.js` + `web/strata-country.js` (`200×120`
   tone buffer at `(5, 17, 0°)`), develop Strata's 4×4 Bayer ordered screen in
   Blood, push the `52×240` 1-bit framebuffer via `playdate.Graphics.write_frame`,
   draw the seated 1-bit top bar via `Graphics` text/rect/line calls, and go idle
   (`return false`) when nothing changes.

## What is **not** inside this timing

The spike loads a pre-rendered `200×120` tone buffer (`shore.bin`, 24,064 B) and
times **develop + `write_frame` + top bar + `mark_updated_rows`**. It does **not**
run the perspective raycaster, ground/stand/outline passes, creature sprites, or
the game core. Compare numbers in `PLAYDATE.md` and `perf/LEDGER.md` by kind only.

## Build and run

```sh
sh blood/playdate-spike/fetch.sh          # clones playdate-blood at pinned commit
sh blood/playdate-spike/build.sh all      # builds sim and device StrataSpike.pdx
```

## Layout

- `fetch.sh` — clones and verifies `target/playdate-blood` at `f46b99d8...`.
- `arm-gcc.sh` — supplies newlib headers/archives to Homebrew arm64 `arm-none-eabi-gcc`.
- `fixture.mjs` — cuts `Source/shore.bin` and reference `target/playdate/spike-ref.bin`
  from `web/strata.wasm` + `web/strata-lens.js` + `web/strata-country.js`, copies
  `Roobert-10-Bold`, and runs `node playdate/card.mjs` into `Source/`.
- `src/main.blood` — the flat Blood shape proof.
- `build.sh` — runs `fixture.mjs`, invokes `playdate-blood`'s `build.sh`, and checks
  for 0 `MOVW`/`MOVT` and 0 `.f64`/`d16..d31` VFP instructions.
