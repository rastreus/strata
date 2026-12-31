# Strata

A 1-bit RPG written in Blood

You arrive by boat at a low shore with four countries behind it. Meet the
inhabitants, learn what each is made of, and carry your choices across twelve
maps. The ferryman will name the place you are bound for, and cannot tell you
what it is.

## The site

| Page | What it is |
| --- | --- |
| [`index.html`](index.html) | The game, at the front door, and under it the Playdate and iPhone versions |
| [`bestiary/`](bestiary/index.html) | All eighty creatures: a numbered index with a filter, a card for each, and a full-screen viewer |
| [`country/`](country/index.html) | The country, the five distinctives, and how to play |

The three share a masthead and a foot of Strata's own (`web/site.css`). Each is plain
HTML, so a change to either is made in all three. `tests/site.test.js` holds the copies
alike, every address relative, and the country page to its silence about the journey.
This file, `llms.txt` and `llms-full.txt` keep the same silence, and are held to it there too:
say that the crossing leads somewhere, never where, or how it can turn out.

## Play

Open [Strata](index.html) over HTTP. Use the arrow keys or WASD to turn,
walk and back up. Enter confirms, Esc goes back, M opens the menu and B
opens the Bestiary. In the book, Left and Right turn sections, Up and
Down choose entries, and Enter reads on or opens the actions. Save,
Sound, Still, Controller and Full Screen are in Settings, one turn left
from the Journal. Saves live in the browser on the same origin.

For a local preview, run `python3 -m http.server 8000 --directory ..` from
a checkout named `strata`, then open `localhost:8000/strata/`. GitHub Pages
can publish the root of main as a project under `rastreus.com/strata/`.
The static bundle is checked in. No package manager or build runs on page load.

## Project map

The browser and the Playdate cartridge play the same [Blood core](blood/README.md).
The Rust CLI and core supply the reference runs and the source tables.

- `blood/browser/` holds a session behind `web/strata-wasm.js`. The build puts
  the whole engine in `web/strata.wasm`.
- `Cargo.toml` and `Cargo.lock` govern `crates/strata-core` and `crates/strata-cli`.
- `index.html` loads the shell in `web/`, including `web/strata.css` and `web/strata.wasm`.
  The eighty SVGs stay at the root, one copy each: their filenames are the names the engine
  returns, and both Bestiaries, the country page and the views read the same files.
- `web/strata-intro.mp4` is the film under the game and `web/strata-intro.png` its still. Both are made from
  `promo/strata-intro/`, whose `BUILD.md` says how.
- `web/on-playdate.png` and `web/on-iphone.png` are the two screens under the game, 400×240. The first is
  a console's own frame. The second is the picture in `docs/spdd/2026-12-26/ios-boot.png`, from the simulator,
  at one pixel to one. The iPhone stays “Coming Soon” until it has run on a phone and is in the App Store.
- `web/badge-playdate.svg` and `web/badge-app-store.svg` are Panic's and Apple's own badges, unmodified. The
  Playdate one links to a release by its tag: after a new release, change the address in `index.html`,
  `llms.txt`, `llms-full.txt` and `tests/site.test.js`.
- `og-image.png` is the card a shared link to the game shows, 1200×630. It is the homepage's own, unmodified.
  Its address and the page's are written whole in the head of `index.html`, since a card needs them so.
- `bestiary/` holds its page, `bestiary.js` (the panel, addresses and viewer) and
  `bestiary.css`. `country/` is one page and uses `web/site.css` alone.
- A page in a directory of its own sets `data-root="../"` on `<html>`. `dex.js` and
  `web/strata-views.js` find the art and the strips by it.
- `pieces.mjs` reads species and distinctives to generate `pieces.js`, the index in
  `bestiary/index.html`, the distinctives in `country/index.html` and
  the reference lists. Run `node pieces.mjs` after a table change.
- [Design](DESIGN.md) covers play and presentation. [Agent notes](AGENTS.md)
  cover maintenance. [The ledger](perf/LEDGER.md) records measurements.
- [One country, two shells](PLAYDATE.md) has the seam between the game and what shows it,
  and what a Playdate would need.

## Verify

Use Node 24 and Chrome (set `CHROME` if needed), Rust, Blood 0.0.28 ([changelog](https://blood-lang.org/changelog)), Clang
with the Wasm target and `wasm-ld` (the build finds Rust’s bundled linker).

```sh
cargo test --locked
sh build-wasm.sh
node --test tests/*.test.js
cargo build --locked --release -p strata-cli
target/release/strata-cli --walkthrough --seed 42
target/release/strata-cli --matrix 42 7 1234
target/release/strata-cli --matrix 42 7 1234 --heed
```

The Chrome harness serves only the project prefix, `/strata/`. Run
`node --test tests/subpath.test.js tests/site.test.js` for a quick check of every
page. Set `SHOTS` to an existing directory for screenshots. The full suite checks
all 67 rest views.

## Maintenance

### Change what happens in Strata

The game's decisions are data: `crates/strata-core/assets/graph/*.graph`, one file per region, `creatures.graph`, and one for how a journey closes. The engine that reads them is `crates/strata-core/src/graph/`.

1. Edit a `.graph` file. Each hub is a floor mark, extra answers on an existing conversation, or a creature's Speak conversation.
2. Run `cargo test`. It proves everything in the graph can be reached, that no state is a dead end, and that the seed-42 walkthrough takes 1126 turns.
3. Look at the result: `cargo run -p strata-cli -- --census` counts the graph, `--graph` prints it for Graphviz, `--matrix 42 7 1234` plays every profile on each seed (add `--heed` for a player who swaps leads, rests, and trains), and `--world --seed N` lists what a seed decided.
4. Refresh the Blood tables with `sh blood/gate.sh cut`. Rebuild the browser copy with `sh build-wasm.sh` and commit `web/strata.wasm` with the change.

Outdoor roads live in `crates/strata-core/assets/maps/*.map`. Check the landing tile on the other side of every crossing. When coordinates become incompatible with published saves, increment `MAP_REVISION` in `crates/strata-core/src/graph/seed.rs`. Older outdoor saves resume at that map’s spawn and replant marks from the seed. Decisions stay with their hubs.

Anything random about a run must come from `mix(seed, name)` in `crates/strata-core/src/graph/seed.rs`, never from the game's own dice, or old seeds stop meaning the same world.

### Change what is said aloud

- The live words (`#strata-live`) and L stand in for the picture, and are held to it: no more, and no less. `StrataCountry.around` takes the picture all four ways and says what shows. Give anything new on the map a name in `nearby` in `web/strata-app.js`, by what is drawn of it.
- A board in a gateway is walked past unread. Give it a trace: a `T x,y id -> boardx,boardy "What it looks like"` line under its `S` in the map, a model of the same `id` in `web/strata-country.js`, and a tile beside the road that is already barred to marks, next to a sign or a way out. It shows within six tiles, is told a step before it is reached, and reads the board. Its name never says what the board does.
- `tests/fog.test.js` takes each thing out of the picture to see whether it was there, plays one whole journey, and walks every road by the words alone. When the walk changes on purpose, write the journey again: `cargo run --release -p strata-cli -- --run befriend --seed 42 --trace tests/journey.json`.

### Change what a controller does

- `web/strata-pad.js` holds all of it: button names and default buttons for each family, how an `id` is recognised, the stick's deadzone, and what each action means on each screen. It never touches the page. Run `node --test tests/*.test.js` after any change (Node only, nothing to install).
- `web/strata-pad-panel.js` is the Controller settings. If a drawing (`web/pad-*.svg`, 160×120) changes, its button positions in `SPOTS` must follow.
- Choices are kept in `localStorage["strata-pad-v1"]`, one map per family. Button names and defaults are also listed in `llms-full.txt`.
- The tests and a virtual pad cannot vouch for real hardware. Check by hand: connect each controller, open Controller, press every button, and see the right one ring on the drawing; then unplug it mid-step and carry on with the keyboard.

### Change the on-screen buttons

- `web/strata-touch.js` turns fingers into a Gamepad-shaped object, and `web/strata-pad.js` reads that like any other controller. A button's meaning on each screen is therefore decided once, in `commandFor`. Never dispatch a game command from the buttons directly. Run `node --test tests/*.test.js` after any change.
- The buttons are drawn inline in `index.html` (`#strata-deck`), three CSS pixels to one drawn pixel. Each has a face, a line, and a mark, and a pressed one swaps ink for paper.
- They show where the main pointer is a finger. Touch controls, under Controller, turns them on or off anywhere, and is kept in `localStorage["strata-pad-v1"]`.
- `web/strata.css` puts the screen and its buttons in one body (`.has-deck`), in two layouts: upright, with the buttons right under the picture, and sideways, with the picture between them. Check both, on a real phone if you can.

### Change a creature that turns

- Each entry in `MODELS` in `views.mjs` is one solid. Its parts live in `views/` by layer. Run `node views.mjs mola-strata` to cut one, pass several IDs to cut a batch, or omit the IDs to cut all of them.
- A solid can use distances to its parts (`views/shapes.mjs`) or horizontal sections (`views/sections.mjs`). For sections, the SVG fixes the outline. The profile supplies the depth, half thickness, rear paint, front marks and relief. Return several sections where parts cross, as in Rota. Both methods use the same lamp, pens and five tones. Prefer distances for anything with a body, a coil, or a cage: sections stretch the front round the sides, and serrate in profile. `drawn` in `views/build.mjs` lets such a solid be written in the drawing's own pixels; `worn` lays the drawn eyes on it, and `cutout` cuts a ragged thing such as a flame from the drawing as a sheet to bend.
- Take positions from the drawing. The first cut dissolves out of it. Check the printed overlap and look at the interior marks, holes and back. A perfect outline can still hide a missing eye.
- `tests/depth.test.js` fails if a strip is over its allowance, jumps, leaves its drawing in another outline, turns to a beat of its own, or is not what its model gives. Then watch it turn: "Faux depth" in `DESIGN.md` says what to look for.

### Add a Bestiary piece

1. Add the art at the root as a square 1-bit SVG, 64 or 128 pixels to a side: pure black on white, `shape-rendering="crispEdges"`, no text.
2. Add its row at the end of `GALLERY_ONLY` in `crates/strata-core/src/species.rs`: the slug is its address, `description` is the Bestiary's text, and `field_note` is the short form for `llms.txt`. Then run `node pieces.mjs`. The compiled game does not change.
3. If it has open eyes, add their boxes to `EYES` in `blink.js`, or it will never blink.
4. Run `node --test tests/*.test.js`. `art.test.js` measures it against every other piece; if it is too close to one, redraw it.

The set is eighty: the game's cast of sixty-four (`ALL_SPECIES`), then sixteen the game has not met (`GALLERY_ONLY`). The tests, the tool in `webmcp.js`, and the words on the pages count on that number, and the board on whole rows of eight. The kin is made of the first sixty-four and stays so. Moving a piece into the cast changes the game: its maps, its tests, and the seeded walkthrough.

`species.rs` is the only place a piece is described. After any change to it run `node pieces.mjs`, `sh blood/gate.sh cut` and `sh build-wasm.sh`. `tests/pieces.test.js` fails if a page, a list, or the compiled game is behind.

### Change the Bestiary

- There are two, made of the same index, card and data (`dex.js`, `pieces.js`), so a change to either file reaches both. `tests/bestiary.test.js` compares their cards.
- `bestiary/bestiary.js` is the page: the card beside the index or in a sheet, an address for each piece (`bestiary/#cetus-marl`), and the viewer behind the card's picture (whole-pixel zoom, pan, swipe, notes, the board and kin). `tests/bestiary-page.test.js` works it by mouse, keyboard and finger.
- `web/strata-dex.js` sets eight index entries at a time, the cards and the chart on the book’s paper. The rest of this list is about that one.
- Its chart, and what each card says of who strikes whom, come from the matrix in `crates/strata-core/src/distinctive.rs`, by way of `node pieces.mjs`. Change it there and nowhere else.
- It only reads the game's view. Opening, looking, and closing must never send a game command: `tests/bestiary.test.js` compares the whole save before and after, over every scene.
- The engine still has a Bestiary page of its own in the menu, since old traces step through it. Tab 2 opens the same book section. The browser turns the book locally and sends actions through the seam. See `tests/parity.test.js`.

### Change what is heard

- `web/strata-score.js` is the score: the tones of the accompaniment and how flat each begins, the signatures of the five distinctives, the accompaniment's phrases, and the notes for every effect. It takes the game's view and gives back notes, and never touches the page. `tests/audio.test.js` reads it in Node.
- `web/strata-audio.js` is the instrument, seven voices and a tide made of sines and noise, and the rules for when it may be heard. `tests/sound.test.js` works it in headless Chrome, and measures some of it from an `OfflineAudioContext`.
- The effects are read off the view before and after a command (`cues`), so the engine needs no change for a new one. Who strikes whom hard comes from `pieces.js`. Never write a match-up here.
- The AudioContext is made only inside a real touch, click, or key, and stopped when the page is hidden or the sound is hushed. The hush is `localStorage["strata-muted"]`; it is never part of a save.
- The tests describe an iPhone; they cannot be one. Check on a real one: the first tap with the silent switch off and then on, a call or Siri in the middle, locking and unlocking, headphones in and out, and music already playing in another app. Then listen, on its speaker and on headphones.

### Full screen

- Full Screen, on the title and in the game's menu, puts `.is-theatre` on the cabinet, which fills the viewport, and then asks for the screen with the Fullscreen API. If that is missing (iPhone Safari) or refused, theatre mode simply stays.
- Once full screen, it asks to lock the phone to landscape. Android's browsers allow it; the others refuse, silently.
- To play on a TV, mirror the phone (AirPlay Screen Mirroring, or Cast on Android) and turn it sideways. With a controller connected, set Touch controls to Off and the picture has the room.

## Licensing

[MIT](LICENSE) covers code and [CC BY 4.0](LICENSE-CONTENT.md) covers writing.
