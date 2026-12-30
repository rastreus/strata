# One country, two shells

Strata is one game with a shell around it. This is about a second shell, for a
[Playdate](https://play.date): what the core was still tied to, the seam that
now stands between them, and what is left to build. Line numbers in the audit are at
`076eddd`, the revision it was made at. Play and presentation are in
[DESIGN.md](DESIGN.md).

## The machine

A 400×240 screen of 1-bit pixels, a D-pad, A, B, a crank that may be folded away,
and a Cortex-M7 at 168 MHz with 16 MB of memory. Its floating point is single
precision in hardware, and double precision is done in software. The system calls the game
thirty times a second by default, on a stack of about 10 KB.

**Where Strata fits by nature.** It is black and white already, and shades by an
ordered screen. It is turn-based, so a slow turn is late and never lost. It plays
with four ways and two buttons. It keeps to one screen. It draws when something
changes, and a still picture may cost nothing.

**Where it does not.**

- The picture is 480×320 on the web, which is 3:2. This screen is 5:3 and has 62%
  of the pixels. It is the same country through another window, and not a scaled one.
- There is a third colour on the web: the terracotta of a door frame, a mark, a
  waiting word. Here those have to be told by shape.
- The web sets its type at twice the picture's grain in an outline font. This
  screen has one grain and bitmap fonts.
- The Journal, the Bestiary and the battle rows are web pages, or laid out like
  them. They want drawing again for 400×240, not converting.
- The country is a perspective picture, with a float of depth to every cell. It is
  made afresh in every frame of a step or a turn of the head.

## The coupling as found

The core reached for less than it might have. Nothing in it drew to a page, read a
key, played a sound or looked at a clock. What it did hold:

| What | Where, in `crates/strata-core/src` unless said | What it was tied to | Now |
| --- | --- | --- | --- |
| Drawing | `view.rs:1103` `render_ascii`, `lib.rs:63` | The CLI's map, drawn in the core | Moved to `strata-cli` |
| | `world.rs:53` `to_char` | The map file's own letters, which the web reads as its tiles | Stays. It is data |
| | `species.rs:60`, `view.rs:21, 87, 134`, `888`, `918` | Creatures named by the web's SVG file | Debt 1 |
| Input | `step.rs:17-36` `Command` | Nothing. It says what is meant and not what was pressed | Stays |
| | `step.rs:22` `Interact` | Nothing. The shell says which way. The core keeps only the way of the last step | Stays |
| | `view.rs:233`, `953` `available_actions` | A list in English of what may be done, made in every view. No shell reads it | Debt 2 |
| Sound | `step.rs:38-42` `StepResult`, 48 sounds and 13 events pushed in `step.rs` and nowhere else | Names as loose strings. A wrong one would be silence | Typed: `Cue` and `Event` |
| | `web/strata-score.js:302` `cues` | The music is not in the core. The web works it out from two whole views | Debt 3 |
| Saves | `lib.rs:67`, `lib.rs:71`, `save.rs` | Text in and text out, with no path and no key | Stays, behind `save` and `open` |
| | `web/strata-app.js:827`, `2750` | The web opens the save to read `run.walked` and `run.familiar` | Debt 4 |
| | `web/strata-app.js:824`, `830`, `1541`, `2927`, and the CLI's journal | Shells know some flags by name | Debt 5 |
| Timing | `folk.rs:16` `HOUR` | Nothing. An hour is a hundred steps | Stays |
| | `world.rs:522`, `graph/mod.rs:39`, `graph/engine.rs:51, 220`, `graph/seed.rs:32, 214` | The first use of each table pays for reading all of it | Stays lazy. A shell may pay at its title |
| Text | `view.rs` and every line of dialogue | English, cut for a 480×320 page: 215 characters a line, 56 an answer | Stays, and fits: see below |
| Views | `view.rs:686-850` `ViewWriter` | What is new since last time, worked out inside a JSON writer | Split: `Kept` and `ViewWriter` |
| System | `std` in eleven files, `OnceLock` in four of them | An operating system | Gone: `no_std` with `alloc` |
| Reach | `strata-wasm/src/lib.rs:17, 77`, `strata-cli/src/main.rs:473-503` | Both shells held the `Game` and read its state | Both hold a `Session` |

The web shell keeps everything that is the web's: keys and pads in `strata-pad.js`,
storage in `strata-app.js:735-880`, clocks from `requestAnimationFrame`, sound in
`strata-audio.js`. The picture is there too, in `strata-lens.js` and
`strata-country.js`. A Playdate cannot run those files, and the core never knew
them. That is the largest thing a second shell has to write.

## The laws of the seam

The seam is `crates/strata-core/src/seam.rs`, and it is one type, `Session`.

1. **The game calls nobody.** It has no screen, speaker, disk or clock to call, and
   no trait for a shell to fill in. The shell asks and the game answers.
2. **There is one way in.** A shell tells it a `Command`. A command is what is
   meant, and which button meant it is the shell's own business.
3. **There is one view, whole or by the part.** `view` is all of it. `glance` is
   where things stand, and the rest is asked for a part at a time.
4. **What is new is asked and never guessed.** A shell holds a `Kept` for what it
   has shown, and `changed` says which parts to show again.
5. **What is heard is named and never performed.** A turn gives back its `Cue`s and
   `Event`s, and the shell makes of them what it can.
6. **The save is text, and the shell's to keep.** Where, when and under what name
   are not the game's to know. The shell does not read it.
7. **There is no clock.** Time is turns. A glide or a breath belongs to the shell,
   and the game cannot tell whether there was one.
8. **The heading is the shell's.** Looking about is free and is never told.
9. **A creature is a slug.** What it looks like is the shell's to find.
10. **It needs memory and nothing else.** No threads, no system, no files.
11. **An instrument may look inside, and a shell may not.** The pilot, the
    walkthrough and the tests open the `Game`. A shell names nothing but
    `strata_core::seam`, and `tests/seam.rs` holds it to that.

The first law is why this is small. A seam of traits would have each shell implement
drawing and storage for a game that has never asked for either.

## Known debt

Each would change what the web is given, or what the game does, so each is left.

1. **`svg_file` and its cousins.** The web finds its pictures by them and they are in
   the view's bytes. A shell on the console ignores them and uses the slug.
2. **`available_actions`.** No shell reads it, but it is in the view's bytes, and one
   test does. It costs a few strings a turn, and a shell that takes `glance` pays too.
3. **The music needs two whole views.** `strata-score.js` compares the last view with this
   one. To name its cues in the core would move the score there, with 11 cues
   becoming about 30. A Playdate shell can compare two glances, or play the 11.
4. **The web reads its save** in two places. The view has no field for either, and a new
   one would change every view.
5. **Flags known by name.** The journal's hum waits on `called_to_adventure`, and the map
   on whichever flag stands for each road. The same reason.
6. **When to save is written twice**, once in each shell. It belongs to a shell by law
   6, but a third will copy the rule again: a new map, a new beat, the end of a battle.
7. **Finding out who has something to say.** In phase 12, previewing whole
   conversations for the map worked out the threads again for each speaker and
   cost over half the journey. Phase 13 shortened the preview because the map
   needs only a yes or no. It follows the same opening, checks the graph by
   dialogue id and skips news that can only change the words. The coupling left
   is that the map still asks the conversation code. The test in `tests/folk.rs`
   holds its answer to the full preview.
8. **The save goes through `serde_json`,** and so does the graph's own index. It is the
   deepest stack in the core. A flat save would be another format, and old
   journeys have to open.

## The buttons

| | In the country | In a list, a page or a battle |
| --- | --- | --- |
| Up, Down | A step ahead, a step back | Move the choice |
| Left, Right | A quarter-turn of the head, which floats short of square until a step | Move across, or turn the page |
| A | Reach ahead | Choose |
| B | Open the Journal | Back |
| Crank | Turn the head, freely | Turn the pages |

Save, sound and reduced motion go in the system menu, which has room for three items.

**The crank earns one use, which is looking.** A turn of the head is already free, is
never told to the game, and is held to four ways by a cross of buttons and nothing
else. The crank gives it back its circle. Let go of, it rests where it is, between two ways or on one, and a
step brings it round to the nearest of the four. In the Journal and the Bestiary it turns pages, for the same reason: that too is only
looking. It never walks, answers, strikes or passes an hour. Nothing needs
it, so a folded crank loses nothing. The web's law stands: the heading is not in the
save.

## Words on the screen

Every line spoken in eighteen whole journeys was set in the SDK's fonts, 376 pixels
wide. There were 1,018 lines and 1,653 answers.

| Font | Lines it takes | Answers too long for one line |
| --- | --- | --- |
| Roobert 10 Bold | 2 for most, 5 at worst | 0 |
| Roobert 11 Medium | 3 for most, 6 at worst | 28 |
| Newsleak Serif | 2 for most, 4 at worst | 0 |

So no line has to be written again. Roobert 10 Bold at five lines is 80 of 240 rows. The
fonts lack `×`, `·` and `→`, and some lack the dash. Four glyphs have to be
added to whichever is chosen.

## The budgets

These were set before anything was measured. A frame at 30 a second is 33.3 ms, or 5.6
million cycles. A shell must meet all of them.

| | Budget | Why |
| --- | --- | --- |
| The country, in a moving frame | 20 ms, 3.36 M cycles | Leaves 13 ms for type, sound and the system's own copy to the screen |
| A turn: `tell`, `changed`, and the parts that are new | 5 ms, 0.84 M cycles | It lands in the first frame of a glide |
| Stack, the core at its deepest | 6 KB of about 10 KB | The rest is the shell's and the system's |
| Stack, any one function | 2,000 bytes | The mark `playdate-blood` warns at |
| Heap, a journey | 64 KB | Alive for all of play |
| Heap, the core with its world and graph | 2 MB | An eighth of the memory |
| Heap, pictures kept to hand | 8 MB | Half of the memory |
| A step along a road | 64 allocations, 16 KB, and nothing kept | A heap asked every turn for hours must not break up |
| Saving | 100 ms | Three frames, at a gate |
| Starting | 1 s | Behind a title |

Instructions are counted and not cycles, so a time needs a rate. This machine can at
best finish two at once, and waits on its memory. **Every budget is judged at two
cycles an instruction**, and the time at one is given beside it.

### iPhone frame proposals

These iOS-only rows are separate from the eleven shared limits and Decision 18.
At 30 game ticks per second, allow half a tick for changed-frame work from
dequeue through the commit to Metal. Judge each of five warmed Release replays
separately. [Method and limits](ios/README.md#release-parity-and-frame-budget).
The simulator rows are from before [the port to BloodKit](docs/spdd/2026-12-27/BLOODKIT-PORT.md#frame-times),
which has the later times, and ended at SwiftUI’s image instead.

| Destination | Proposed changed-frame p95 | Evidence |
| --- | ---: | --- |
| iPhone 18 Pro Max simulator, iOS 27.3 | 16.67 ms | Simulator model, worst p95 2.002 ms |
| iPhone 17 simulator, iOS 27.3 | 16.67 ms | Simulator model, worst p95 2.302 ms |
| Physical iPhone 18 Pro Max | 16.67 ms | Unverified, [hardware phase pending](ios/HARDWARE.md) |

The [five replays per simulator](perf/LEDGER.md#ios-phase-4--27-december-2026)
all passed p95. Both had a single measured frame over 43 ms and a warm-up
frame over 150 ms. These results make no claim about device pacing.

## The risks

In the order they are likely to hurt.

1. **The picture in a moving frame.** A step is a glide of 150 ms and a turn of the head
   165 ms, and every frame of either is a new picture of the whole screen. Nothing
   of the last one can be kept.
2. **What the web keeps in memory.** It keeps a drawing of 4,369 bytes for every distinct tile of
   ground, cuts every model from sixteen sides with a float of depth to each cell, and gives
   each creature 48 views. None of that was made to fit in 16 MB.
3. **The stack.** Rust's `serde` and the long matches of dialogue were written for a
   stack of a megabyte.
4. **Making the view.** Every turn makes its lists and strings afresh, on a heap that has to last for hours.
5. **Double precision.** Every number in the web's lens is a double. All of it has to be
   single here, and look the same.
6. **The crawl of the screen.** The dither is fixed to the glass. On the web it slides by whole
   squares when the head turns. On a reflective screen at 30 frames that wants looking
   at on the real thing.

Reaction time, frame pacing in play and running out of flash are not among them.

## As measured

`python3 perf/playdate.py` builds the core for the console's processor and plays the
whole journey of `tests/journey.json` on it, through the seam, in an emulator that counts
instructions. All 4,315 commands end on the same save as the browser's, byte for byte.
It takes the country's picture at 400×240 from 71 places on that journey, three ways each.
`perf/playdate/src/picture.rs` draws it as the web does, in single precision. Against the
web's own renderer at that size, half the pictures differ by 8 pixels of 96,000 or fewer,
and the worst by 0.3%.

| | Budget | Worst | | |
| --- | ---: | ---: | --- | --- |
| The country, in a moving frame | 20 ms | 68.9 ms | **Missed** | 32.1 ms at the median. All 213 are over |
| A turn | 5 ms | 30.8 ms | **Missed** | 0.8 ms at the median. 449 of 4,315 are over |
| Stack, the core at its deepest | 6,144 B | 7,680 B | **Missed** | Opening a save. A turn takes 6,728 |
| Stack, any one function | 2,000 B | 4,144 B | **Missed** | A sort's own scratch, in `graph/threads.rs` |
| Heap, a journey | 65,536 B | 84,560 B | **Missed** | 39,168 is the game, 45,912 the view a shell keeps |
| Heap, the core with world and graph | 2 MB | 1.05 MB | Met | |
| Pictures kept to hand | 8 MB | 6.1 MB | Met | The Grown Country, packed tighter than the web has it |
| A step's allocations | 64 | 443 | **Missed** | 12 at the median. 174 of 3,365 steps are over |
| A step's bytes | 16 KB | 31.7 KB | **Missed** | 336 at the median. Steps keep nothing in the end |
| Saving | 100 ms | 5.6 ms | Met | 25,645 bytes, before the disk |
| Starting | 1 s | 164 ms | Met | |

Four of eleven are met. What the misses mean:

- **The picture is the port's real problem.** At one cycle an instruction, the best that
  could be hoped for, 182 of the 213 would fit. At two, none does. The ground, the
  outlines and what stands in the country take most of it, about a quarter each or less. The worst
  pictures are the ones with a creature close to, which cost up to 40.6 ms alone. With
  no creatures the worst is 46.7 ms. As it is, a glide would run at about half the rate
  asked for.
- **The turn is not.** The game's own work, `tell`, is 3% of it. Most turns are done in
  under a millisecond, and the worst is one frame late in a game that waits. `entities`
  is 53% of the whole, and debt 7 says why.
- **The stack is close.** 7.7 KB of about 10 would leave a shell 2.3. It wants
  the sort and the reading of a save seen to first. Rust has no guard there, so an overflow is a
  crash and not a warning.
- **Memory is comfortable.** Code, heap, pictures and the drawing's own tables
  come to about 8.4 MB of 16 on the heaviest map.

What this does not say: there was no console. Nothing here knows its caches, its flash, its
own heap, or what type and sound cost. The rate of two cycles is a guess made in advance, and
only the hardware can correct it. The creatures are weighed from bits, since the web's
tables for that are 66 KB a view.

## What a shell still needs

1. **A toolchain that packs.** The core links against the SDK's `link_map.ld` and
   `setup.c`, 545 KB of it, with Rust's own linker. The SDK's `pdc` 2.6.2 then crashes on the
   result, and does so for ten lines of C linked that way too. It wants the ELF that
   `arm-none-eabi-gcc` writes. No `.pdx` of Strata has been made yet.
2. **SDK 3.1.2** for Blood's library, which is written against it. The Rust route needs nothing
   newer than 2.6.2 has: the frame, the buttons, the crank, files, fonts, sound
   and the menu. Take 3.1.2 anyway, so that the first measurement on a console is
   made with the tools it will ship with.
3. **The picture**, faster than it is here, and the glide that moves it.
4. **Art as tables.** Cuts, ground and creature views made ahead by a script and read from
   flash a map at a time. `perf/playdate/scenes.mjs` is a sketch of that script.
5. **The pages**: talk, battle, Journal and Bestiary, laid out for 400×240, with four
   glyphs added to a font.
6. **Sound** for the 11 cues, and then the score.
7. **The save on disk**, and debt 6's rule for when.

### Rust or Blood

**Decision 17 — settled by Russell, 2026-12-24:**

> "I want it all in Blood. Use playdate-blood. And then I also want the Playdate
> design considerations to be folded back into the WASM web implementation. It
> should be the same game experience across the different deployment platforms
> in that regard."

- **Target architecture:** Strata moves completely to Blood — on Playdate via
  Jakub Kozłowski's `kubukoz/playdate-blood` (pinned at
  `f46b99d8e744077fa4fadec8e605097d991db24d`, Apache License 2.0), and on the web
  via Blood's `wasm32-unknown-unknown` target behind the existing plain
  HTML/CSS/JS shell.
- **New standing of the Rust implementation:** `crates/` and Phase 15's Rust
  Playdate shell (`playdate/src/`) are now the **reference oracle and hardware
  baseline** — the byte-identical battery, the seed-42 journey (1,126 turns,
  12 beats, victory), the matrices (all 5 endings), and the browser save format
  are the specification every Blood slice must match. No further Rust-shell
  effort is spent.
- **The route forward:** Phases 17–26 in [PLAN.md](PLAN.md) — Blood core I–V
  against the Rust oracle, Playdate Blood shell I–II over `playdate-blood`,
  Blood to WASM behind the web shell (retiring `crates/strata-wasm` only once
  the full battery passes whole), design-parity folding Playdate's one-frame
  and page-turned rules back into the web shell (fixing Phase 15's dialogue
  defect and the web shell's scrolling DOM overlays), and shared console
  budgets with cross-platform save interchange.

Earlier audit note (kept for context): `playdate-blood`'s habits — the
2,000-byte stack mark, a flat `@repr(C)` state of known size, and an `update`
that returns `false` when nothing was drawn — now govern the Blood shell
directly. Decisions 18 (moving frame rate / picture cost) and 19 (crank uses)
remain Russell's.

## Phase 14 · From source to a cartridge

On 24 December 2026 the active SDK at `~/Developer/PlaydateSDK` is 3.1.2.
It ships no GCC. Both the old compiler in /usr/local/playdate and the one
on PATH in /usr/local/bin were x86_64. On Apple silicon
`brew install arm-none-eabi-gcc` installed arm64 GCC 16.2.0, binutils 2.47,
isl 0.28, mpfr 4.2.2 and libmpc 1.4.1. The bottle has no newlib.
We take only headers and target archives from the existing
gcc-arm-none-eabi-9-2019-q4-major tree (override with NEWLIB).

Run `sh playdate/proof.sh` from the root. With the SDK's setup.c and
link_map.ld and GNU ld retaining relocations, the little C entry took
63 bytes of text and 5 of BSS. ld warns about a writable executable LOAD
segment in that layout. SDK 3.1.2 pdc packed it into a 125-byte pdex.bin
in target/proof/Proof.pdx. No change to the SDK or the game.

The compiler is `/opt/homebrew/bin/arm-none-eabi-gcc`. Repeating the
same C proof with Rust's bundled `rust-lld -flavor gnu`, the SDK script
and `--emit-relocs` also packs (127 bytes). This clears the 2.6.2 packer
failure on that input. The device build uses GNU ld.

### The picture

Run `sh playdate/build.sh bench` and open
`target/playdate/bench/Strata.pdx` in the 3.1.2 Simulator. Wait for a fresh
`ns.txt` there beside the bundle, then run `python3 playdate/report.py`.
The Apple M3 Max took 0.206 ms at the median and 2.577 ms at worst for
213 pictures through the SDK frame buffer. Every byte matched the Arm
probe. See [the ledger](perf/LEDGER.md) for the bounds of the clock.
The host draws much faster. This leaves the hardware question open.

### Play

`sh playdate/build.sh sim` builds the playable opening bundle at
`target/playdate/sim/Strata.pdx`. `playdate/src/game.rs` and
`playdate/src/land.rs` reach the core through `strata_core::seam` alone.
The shell implements the mapping above:

- **Title:** `Continue` (when `journey.json` exists) and `Begin`.
- **Country (Doorstep):** Up and Down step ahead and back, Left and Right
  turn a quarter, A reaches ahead, B opens the book (Journal, Company,
  Bestiary) without sending a command to the core, and the crank turns the
  head freely. Since phase 28 a turned head floats and nothing settles by itself:
  see [below](#phase-28--the-window-and-the-float). `Still` is initialized from
  `getReduceFlashing()`.
- **Dialogue and battle:** D-pad moves through choices or battle actions
  (`Speak` and `Flee` when legal), A confirms, B goes back. Since phase 28
  dialogue is in a window over the country and not on a page of its own.
- **Book:** Left, Right, or crank turns of ±45° switch between Journal,
  Company and Bestiary; Up, Down and A cycle entries; B returns.
- **System menu:** `Save` and `Still`.
- **Saves:** atomic JSON write (`new.tmp` renamed to `journey.json`) and
  read (`kFileReadData`) in the browser save's own format, auto-saved when
  the map changes, a beat advances, or a battle ends.

`sh playdate/build.sh smoke` builds an isolated bundle (`com.rastreus.strata.smoke`)
with `playdate/smoke.h` driving scripted frames (77 then, 87 since phase 28) through title, the crossing,
movement and turns, Lophius Geode's conversation, the Hippocampus Fern battle
(befriend), the book pages via crank, free crank head turning and settle, and a
manual save. In Playdate Simulator 3.1.2 (with `ShowPerfWarning=0` in
`~/Library/Preferences/com.panic.Playdate Simulator.ini` to clear the first-run
speed-tip modal), it captured 77 frames (`screens.bin`, 960,960 bytes) and wrote
`saved.json`. `node playdate/check.mjs` verified that all 3,512 bytes match
`web/strata.wasm` after the first 35 commands of `tests/journey.json` and that
screen transitions occurred across title/dialogue, walk, turn, battle, crank
page turns, free crank head turn, and settle.

`playdate/src/game.rs` and `playdate/src/land.rs` are not yet added to
`crates/strata-core/tests/seam.rs` because core files were held unchanged in
this phase. Still missing: maps beyond the Doorstep (art tables stop at the
opening), the four glyphs absent from Roobert 10 Bold (substituted with `-`,
`x`, `.`, `>` for now), sound cues, and hardware verification of the crank
and dither crawl.

### The device build

`sh playdate/build.sh device` builds `libstrata_playdate.a` for
`thumbv7em-none-eabihf` (`no_std` with `playdate/src/sys.rs` routing the
global allocator to `playdate->system->realloc`, handling >8-byte alignment,
and routing panics to `playdate->system->error`), links it with `playdate/shim.c`
through `playdate/link.sh`, and packs `target/playdate/device/Strata.pdx` with
SDK 3.1.2 `pdc`.

- `pdex.elf`: `.text` 921,624 B, `.data` 2,989,816 B (includes 2,989,112 B
  `opening.bin`), `.bss` 157,176 B, total 4,068,616 B.
- `Strata.pdx`: `pdex.bin` 885,838 B (`Playdate PDX\0\0\0\0`),
  `Roobert-10-Bold.pft` 9,990 B, `pdxinfo` 126 B, 895,954 B total.
- `.stack_sizes` (572 entries): largest single function is 1,704 B
  (`serde_json` `GameState` deserialize visitor; budget 2,000 B met). In
  `playdate/`, the largest are `draw_figures` (1,048 B), `update` (952 B),
  `Game::refresh` (776 B), and `load` (744 B).
- Relocations in `pdex.elf`: 14,035 `R_ARM_ABS32`, 8,069 `R_ARM_THM_CALL`,
  2,015 `R_ARM_NONE`, 613 `R_ARM_PREL31`, 112 `R_ARM_THM_JUMP24`, and 66
  `R_ARM_THM_MOVW_ABS_NC` / `R_ARM_THM_MOVT_ABS` pairs referencing `core`,
  `alloc`, `itoa`, and `serde_json` symbols (`rustc` warns that `no-movt` is
  an unknown/unstable `-Ctarget-feature` flag). SDK 3.1.2 `pdc` packs the ELF
  without error, and `ld` emits the expected RWX LOAD segment and missing
  `.note.GNU-stack` warnings.

There is no Playdate console here to run `pdex.bin`. Hardware execution of the
device bundle—including the 66 `MOVW`/`MOVT` relocation pairs, `pdex.bin` load
and heap headroom, frame rate, and screen crawl—remains untested.

## Phase 15 · On the console

Real hardware runs on 24 December 2026 against `39a16eb`. Hardware numbers are
a third kind of evidence, kept strictly separate from Unicorn instruction
counts and Simulator host wall times.

### Device as found

| Field | Value |
| --- | --- |
| Serial port | `/dev/cu.usbmodemPDU1_Y0115151` |
| Serial number (`serial#` / `serialread`) | `PDU1-Y011515` |
| Target / PCB revision | `dvt1` / `0x01` |
| OS build | `1a63be33-3.1.2-release.213590-gitlab-runner-260916` |
| SDK / `pdxversion` | `3.1.2` / `30101` |
| Battery (`batpct`) | `46.67%` (`RAWPCT=48.56%`) |
| Launcher idle memory (`stats`) | `mem alloced` 3,983,816 B, `mem reserved` 4,101,504 B, `mem total` 16,416,308 B (before mounting; earlier read 1,857,456 B alloced) |
| Data partition (`/dev/disk14s1`) | `3.4 Gi` total (3,570,864 KiB), `1.1 Gi` used (1,114,428 KiB), `2.3 Gi` free (2,456,436 KiB, 32% used) |
| Pre-existing logs | `crashlog.txt` (1,463 B, 14 Jan 2024), `errorlog.txt` (1,775 B, 11 Mar 2023) |
| Existing Strata data | `/Data/com.rastreus.strata` absent |

### Install

`sh playdate/build.sh device` rebuilt `target/playdate/device/Strata.pdx`
cleanly at `39a16eb` with identical sizes to phase 14: `pdex.elf` `.text`
921,624 B, `.data` 2,989,816 B, `.bss` 157,176 B (4,068,616 B total);
`pdex.bin` 885,838 B; `Roobert-10-Bold.pft` 9,990 B; `pdxinfo` 126 B
(895,954 B total). Using `playdate/device.py` (`pdutil <dev> datadisk`), the
bundle was copied to `/Games/Strata.pdx` with macOS AppleDouble `._*` files
removed, and `/Volumes/PLAYDATE` was ejected cleanly (`diskutil eject`). The
unit re-enumerated on `/dev/cu.usbmodemPDU1_Y0115151` and answered `version`.

### Boot and load (crashed on launch)

`pdutil /dev/cu.usbmodemPDU1_Y0115151 run /Games/Strata.pdx` loaded `pdex.bin`
into RAM (4,688,960 B heap allocated) and began executing `Strata.pdx`, then
immediately crashed and rebooted (`version` reported `crashed=1`). The serial
`stats` after reboot reported `frame count: 0`.

Pulled from `/Volumes/PLAYDATE/crashlog.txt` (new entry; `errorlog.txt` was
unchanged from 11 Mar 2023):

```text
--- crash at 2026/12/25 06:08:08---
build:1a63be33-3.1.2-release.213590-gitlab-runner
   r0:00000000    r1:0007f8ac     r2:6007eab5    r3: 200093d8
  r12:0000000f    lr:6000c125     pc:6000c304   psr: 210f0000
 cfsr:00000082  hfsr:00000000  mmfar:0007f8b8  bfar: 0007f8b8
rcccsr:00000000
heap allocated: 4688960
Lua totalbytes=0 GCdebt=0 GCestimate=0 stacksize=0
```

**Exact failure shape:** Phase 14's open question answered itself immediately.
Playdate OS 3.1.2's dynamic loader does **not** relocate
`R_ARM_THM_MOVW_ABS_NC` / `R_ARM_THM_MOVT_ABS` pairs.

- Caller (`lr = 0x6000c125`, offset `0xc112`–`0xc120` in
  `alloc::fmt::format::format_inner`):
  ```asm
  c112: f64f 01ac  movw r1, #63660  @ 0xf8ac   (R_ARM_THM_MOVW_ABS_NC -> 0x0007f8ac)
  c118: f2c0 0107  movt r1, #7                 (R_ARM_THM_MOVT_ABS    -> 0x0007f8ac)
  c120: f000 f8e2  bl   c2e8 <core::fmt::write>
  ```
- Fault (`pc = 0x6000c304`, offset `0xc304` in `core::fmt::write`):
  `ldr.w r9, [sl, #12]` with `sl = r1 = 0x0007f8ac` (unrelocated, missing the
  `0x60000000` load base).
- `cfsr = 0x00000082` (`DACCVIOL | MMARVALID`), `mmfar = bfar = 0x0007f8b8`
  (`0x0007f8ac + 0x0c`).
- All 66 `MOVW`/`MOVT` pairs (132 relocations) in `pdex.elf` come from
  `core`, `alloc`, `compiler_builtins`, `itoa`, and `serde_json` symbols
  (`.Lanon.*`, `itoa::DECIMAL_PAIRS`, `WHITESPACE_MAP`, `atan2f` switch tables,
  `HEX_DIGITS`, etc.). `rust-src` is already installed alongside Rust 1.100.0,
  and `no-movt` is listed by `rustc --print target-features --target thumbv7em-none-eabihf`.

**Fix and clean boot.** Adding `-Zbuild-std=core,alloc` to the
`thumbv7em-none-eabihf` build in `playdate/build.sh` rebuilds `core`, `alloc`
and `compiler_builtins` with `+no-movt`, eliminating all 66 `MOVW`/`MOVT` pairs
(now guarded in `playdate/build.sh` to fail if any `R_ARM_THM_MOV[WT]`
relocation remains). No core or game file changed.

- `pdex.elf`: `.text` 908,176 B, `.data` 2,989,816 B, `.bss` 157,176 B
  (4,055,168 B total).
- `Strata.pdx`: `pdex.bin` 876,794 B, `Roobert-10-Bold.pft` 9,990 B,
  `pdxinfo` 126 B (886,910 B total).
- Relocations in `pdex.elf`: 7,265 `R_ARM_THM_CALL`, 4,830 `R_ARM_ABS32`,
  582 `R_ARM_PREL31`, 110 `R_ARM_THM_JUMP24`, **0 `MOVW`/`MOVT`**.
- `.stack_sizes` (582 entries): largest single function remains 1,704 B
  (`serde_json` `GameState` deserialize; 2,000 B budget met). Largest in
  `playdate/`: `draw_figures` 1,048 B, `update` 952 B, `load` 744 B,
  `Game::refresh` 736 B.

Reinstalled cleanly to `/Games/Strata.pdx` and launched with
`pdutil /dev/cu.usbmodemPDU1_Y0115151 run /Games/Strata.pdx`. It booted
cleanly with no `crashed=1` flag (`frame count: 174`, `frame time: 0.000041`,
`GC: 0.0%`, `mem alloced: 921,244`, `mem reserved: 5,034,752`,
`mem total: 16,416,308`). Serial `screen` captured the title screen
(`Strata`, rule, Lophius Geode portrait, `> Begin`, 5,159 ink pixels,
sha256 `14e9b5a59556bc0eb284f966979611fed68eaab02a83623d6a6f531577374bcb`).

### Hardware findings

Two further Playdate-OS-only bugs appeared once the title screen ran into play:

1. **Single-precision FPU (`fpv5-sp-d16`).** Both `Strata.pdx` and
   `StrataMeasure.pdx` hit `UNDEFINSTR` (`cfsr=0x00010000`, `hfsr=0x40000000`)
   on arriving at Doorstep `(5, 17)`, faulting at `vcvt.f64.f32 d1, s0` inside
   `compiler_builtins::math::partial_availability::sinf` (`lr` in `land::show`
   / `land::prepare`). Playdate's STM32F746 Cortex-M7 implements `fpv5-sp-d16`
   (no hardware `f64`, only `d0..d15`), while `-C target-cpu=cortex-m7` emitted
   234 `.f64` instructions (`playdate/link.sh` already passed
   `-mfpu=fpv5-sp-d16` to GCC, `RUSTFLAGS` did not). Fixed by changing
   `RUSTFLAGS` in `playdate/build.sh` to
   `-C target-cpu=cortex-m7 -C target-feature=+no-movt,-fp64,-d32 -Zemit-stack-sizes`
   and adding a post-link guard rejecting any `.f64` or `d16..d31` VFP
   instruction in `pdex.elf`. Updated `Strata.pdx` sizes (with `store()` fix):
   `pdex.elf` `.text` 913,936 B, `.data` 2,989,816 B, `.bss` 157,176 B
   (4,060,928 B total); `pdex.bin` 881,485 B; max `.stack_sizes` frame 1,704 B
   (600 entries).
2. **File overwrite via `pd->file->rename`.** On Playdate OS hardware,
   `rename("new.tmp", "journey.json")` does not overwrite an existing
   `journey.json` (unlike POSIX `rename()` in the macOS Simulator). The first
   `NewGame` auto-save (4,317 B) succeeded, while subsequent saves after battle
   (23.5 ms) and manual `Save` (23.0 ms) left the earlier file untouched.
   Fixed in `playdate/shim.c` (`store()`) with a backup-and-rename fallback
   (`journey.json` -> `old.tmp`, `new.tmp` -> `journey.json`, unlink `old.tmp`).
   The SDK's own notes for 3.1.2 say that `rename` overwrites. The console's 4,317
   bytes of `NewGame` after two later saves say that it does not. Power that goes
   between the two renames leaves the journey as `old.tmp` alone, so `restore()`
   looks there too (since the review of 25 December). `sh playdate/build.sh save`
   cuts a save off at each of its steps, on both kinds of disk.

### Hardware measures (Playdate OS 3.1.2, Cortex-M7, 168 MHz)

Measured via `playdate/build.sh measure` (`StrataMeasure.pdx`, isolated
`com.rastreus.strata.measure` bundle, `pdex.bin` 934,176 B, 611 `.stack_sizes`
entries, max 1,720 B, 0 `MOVW`/`MOVT`, 0 `.f64`/`d16..d31`) using the device's
own `getElapsedTime()` microsecond timer and atomic allocator counters (all log
formatting in C so Rust heap metrics are unperturbed). **These are real console
hardware measures — a third kind of evidence, never blended with Unicorn
instruction counts or Simulator host wall times.**

**Frame times (vs 20 ms picture budget; 33.3 ms = 30 fps):**

| Surface | Frames | min ms | median ms | p99 ms | worst ms | Over 20 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Opening country, `render` | 19 | 36.916 | **49.026** | 62.362 | **62.362** | 19 of 19 |
| Opening country, `draw` (prep + render) | 19 | 37.488 | 49.372 | 62.765 | 62.765 | 19 of 19 |
| Opening country, `update` (input + draw) | 19 | 39.949 | 52.374 | 67.857 | 67.857 | 19 of 19 |
| Moving Doorstep sweep, `render` | 95 | 24.912 | **44.795** | 60.903 | **62.016** | 95 of 95 |
| Moving Doorstep sweep, `draw` | 95 | 25.942 | 45.153 | 61.990 | 62.563 | 95 of 95 |
| Moving Doorstep sweep, `update` | 95 | 25.967 | 45.187 | 61.990 | 62.586 | 95 of 95 |
| Opening turns (`input`) | 63 | 0.051 | 2.263 | 23.544 | 60.842 | 3 of 63 |

The 3 turns over 20 ms were `NewGame` (60.842 ms), post-battle auto-save
(23.544 ms), and manual `Save` (23.010 ms).

**Exact Doorstep benchmark poses (single hardware draw each):**

| Pose | Coords / angle | `prep` ms | `render` ms | `draw` ms |
| --- | --- | ---: | ---: | ---: |
| `bench_rest` | `(5.0, 17.0, 0°)` | 1.180 | 36.103 | 37.283 |
| `bench_step` | `(5.0, 17.5, 0°)` | 1.252 | 39.070 | 40.322 |
| `bench_turn` | `(5.0, 17.0, 315°)` | 1.463 | 38.589 | 40.052 |

**Per-pass breakdown (98 Doorstep sweep frames, ms):**

| Pass | min ms | median ms | p99 ms | worst ms | Over 20 ms alone |
| --- | ---: | ---: | ---: | ---: | ---: |
| `ground` | 11.483 | 15.288 | 27.873 | 28.415 | 18 of 98 |
| `stands` | 0.579 | 14.627 | 29.128 | 29.355 | 15 of 98 |
| `outline` | 1.410 | 4.985 | 7.917 | 8.149 | 0 |
| `blocks` | 2.590 | 3.457 | 5.362 | 5.708 | 0 |
| `develop` | 2.840 | 3.002 | 3.229 | 3.245 | 0 |
| `figures` | 0.029 | 1.316 | 7.381 | 17.478 | 0 |
| `prep` | 0.328 | 1.008 | 1.463 | 1.560 | 0 |
| `present` | 0.572 | 0.606 | 0.677 | 0.819 | 0 |
| `mix` | 0.196 | 0.243 | 0.806 | 0.817 | 0 |

**Boot and heap headroom (vs 1 s start, 2 MB core, 64 KB journey budgets):**

Boot (`Game::new()`) took **1,688.4 ms** (`1,688,444 µs`, over the 1 s start
budget). Across boot, opening (77-frame script + save), and the 98-frame
Doorstep sweep:

| Moment | Rust live B | Rust peak B | `+8-hdr` live B | `+8-hdr` peak B | Allocs | OS `mem alloced` B | OS `mem reserved` B | Unreserved free B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| After boot | 777,495 | 783,172 | 899,664 | 904,112 | 13,673 | 921,324 | 5,260,480 | 11,155,828 |
| After opening | 780,751 | 789,107 | 903,504 | 911,896 | 16,013 | 925,736 | 5,267,168 | 11,149,140 |
| After sweep | 780,751 | 789,107 | 903,504 | 911,896 | 16,013 | 925,736 | 5,267,168 | 11,149,140 |

OS `mem total` is 16,416,308 B; 11.15 MB remained unreserved after boot and
after the opening, with zero bytes leaked across the 98-frame sweep. Against
the core's measured heap (`perf/pd13-final.json`: 911,160 B permanent world and
graph, 995,928 B core heap peak, 63,144 B journey peak), the opening fits
within ~912 KB (`+8-hdr` peak) and ~3.3 KB live growth above boot (+7.8 KB
peak).

**Save on device (first check):** `/Data/com.rastreus.strata.measure/journey.json`
(4,317 B) matched `web/strata.wasm` byte-for-byte after command 1 (`NewRun`).
The full 35-command overwrite save and `Continue` reload are verified below on
`/Games/Strata.pdx` with the fixed `store()`.

`StrataMeasure.pdx` and `/Data/com.rastreus.strata.measure` were removed from
the console after pulling the save.

### Opening on the console

The final unmodified `/Games/Strata.pdx` (`pdex.bin` 881,485 B, 0 `MOVW`/`MOVT`,
0 `.f64`/`d16..d31`, backup-and-rename `store()`) was installed cleanly with no
prior `/Data/com.rastreus.strata` directory, launched via `pdutil run`, and
played over Playdate OS serial `btn` commands through the first 35 commands of
`tests/journey.json` plus Journal, Company, and Bestiary inspection
(`python3 playdate/device.py play-opening target/playdate/hw`).

All 12 captured hardware screenshots (`target/playdate/hw/01-title.png` through
`12-resumed.png`, 400×240 1-bit framebuffer dumps) were inspected visually:

- `01-title.png` (5,159 ink px): `Strata`, rule, Lophius Geode, `> Begin`.
- `02-crossing.png` (3,208 ink px): Portitor Lignite crossing line 1.
- `03-doorstep.png` (16,933 ink px): Doorstep country view at arrival.
- `04-walked.png` (4,129 ink px): Lophius Geode opening line after walk/turn.
- `05-dialogue.png` (4,280 ink px): Lophius Geode dialogue after meeting.
- `06-battle.png` (9,132 ink px): Hippocampus Fern battle (`HP 26 / 26`,
  `Trust 0 / 100`, actions and portrait).
- `07-post-battle.png` (36,960 ink px, sha256 `ff2ae0f921ac1824`): Doorstep
  overworld after befriending Hippocampus Fern (auto-save overwrote
  `journey.json`; no `Save failed` banner).
- `08-journal.png` (1,412 ink px): Journal (`The Doorstep`, `< 1 / 3 >`).
- `09-company.png` (5,626 ink px): Company (`Hippocampus Fern`, `Silentium`,
  `HP 26 / 26`, portrait).
- `10-bestiary.png` (3,787 ink px): Bestiary (`Mola Strata` field note).
- Post-play OS `stats`: `frame count: 1134`, `frame time: 0.000053`,
  `GC: 0.0%`, `mem alloced: 925,656`, `mem reserved: 5,047,104`,
  `mem total: 16,416,308`.

**Save overwrite and `Continue` round-trip:** Pulled off the data disk,
`/Data/com.rastreus.strata/` contained only `journey.json` (no leftover
`new.tmp` or `old.tmp`). All **3,512 bytes** matched `web/strata.wasm` after
the first 35 commands of `tests/journey.json` byte for byte. Relaunching
`/Games/Strata.pdx` with `pdutil run` showed `> Continue` above `Begin`
(`11-title-continue.png`, 5,445 ink px), and pressing `A` resumed directly to
the post-battle Doorstep (`12-resumed.png`, 36,960 ink px, sha256
`ff2ae0f921ac1824` — pixel-exact with `07-post-battle.png`).

**Left for Russell's hands (no tool can judge these):**

1. **Crank feel** — physical resistance and free turning on the real crank. The
   4-frame settle that was to be judged here went in phase 28.
2. **Dither crawl on the real screen** — how the fixed ordered screen reads
   during turns and glides on the reflective LCD at 16–40 fps.

## Phase 16 · Slice 1 — The launcher card

Runtime-independent 1-bit launcher art generated deterministically by
`playdate/card.mjs` (pure Node, zero packages, zero browser/font dependency)
and wired into `playdate/pdxinfo` (`imagePath=launcher`) and `playdate/build.sh`
(all non-`bench` builds: `sim`, `smoke`, `device`, `measure`).

Adapts the `rastreus.com` OG share card (`../rastreus.github.io/og-image.mjs`):
one centred stack — `Strata` (Cormorant Garamond Medium, SIL OFL), `rastreus.com`
(Cormorant Garamond Medium Italic) at the exact same ink width beneath it, Mola
Strata asleep (eye shut, pixels read from `avatar.svg`) in a circular medallion
below, and the four chime layers in 4×4 Bayer dither (`[2, 5, 8, 13]` of 16)
under all, with the four right-edge chime bars in solid ink inside a 1-block
paper halo. No other words.

| Source PNG (`node playdate/card.mjs`) | Size | Dimensions | Packed `.pdx` asset (`pdc`) | Packed size |
| --- | ---: | --- | --- | ---: |
| `launcher/card.png` | 1,741 B | 350×155 | `launcher/card.pdi` | 1,341 B |
| `launcher/launchImage.png` | 2,467 B | 400×240 | `launcher/launchImage.pdi` | 1,839 B |
| `launcher/icon.png` | 228 B | 32×32 | `launcher/icon.pdi` | 175 B |
| **Total launcher art** | **4,436 B** | — | — | **3,355 B** |

Device `Strata.pdx` contents: `pdex.bin` 881,485 B (unchanged from phase 15),
`Roobert-10-Bold.pft` 9,990 B, `pdxinfo` 145 B, `launcher/{card,icon,launchImage}.pdi`
3,355 B (894,975 B total).

- **Hardware launcher verification (`PDU1-Y011515`, OS 3.1.2):** Installed to
  `/Games/Strata.pdx` with `._*` AppleDouble files removed. Serial `screen`
  captured the live `SIDELOADED` launcher card (`target/playdate/hw-card/launcher-0.png`,
  46,799 ink px, sha256 `3f00daac1a90e9f7`): `Strata`, italic `rastreus.com` at
  equal width, Mola Strata asleep in the medallion, four Bayer layers, and the
  four right-edge chime bars rendered sharply in 1-bit. Launching via `pdutil run`
  booted cleanly with no `crashed=1` flag (`target/playdate/hw-card/booted.png`,
  5,445 ink px, sha256 `c62cc20541888192`, `Continue` title screen; OS `stats`:
  `mem alloced` 921,244 B, `mem reserved` 5,040,512 B, `mem total` 16,416,308 B).
- **Simulator launcher verification:** `sh playdate/build.sh sim` packed the
  identical `launcher/{card,icon,launchImage}.pdi` assets (3,355 B) into
  `target/playdate/sim/Strata.pdx`, copied to `~/Developer/PlaydateSDK/Disk/Games/`
  and launched in Simulator 3.1.2 (note: headless `screencapture` is blocked by
  macOS Screen Recording permission and `osascript` System Events timed out in
  this session, so no Simulator launcher PNG was captured; Simulator copy was
  removed cleanly afterward and Simulator closed so it does not hold the USB
  serial port).

- **Card fix (Russell, 24 December 2026):** the `rastreus.com` line is gone and the stack
  re-centred; `card.pdi` 1,109 B, `launchImage.pdi` 1,500 B, `icon.pdi` 175 B (2,784 B;
  PNGs 1,440 + 2,090 + 228 = 3,758 B), `Strata.pdx` 894,404 B, `pdex.bin` byte-identical.
  On `PDU1-Y011515` the captured launcher card matches `card.png` in all 54,250 pixels
  (`target/playdate/hw-card2/launcher-0.png`, 46,622 ink px, sha256 `a7dd72c63fb90a2a`).
  The table and captures above are the first card's.

## Phase 16 · Slice 2 — The `playdate-blood` spike

Pinned Jakub Kozłowski's
[`kubukoz/playdate-blood`](https://github.com/kubukoz/playdate-blood) at commit
`f46b99d8e744077fa4fadec8e605097d991db24d` (**Apache License 2.0**), verified
via `blood/playdate-spike/fetch.sh` and `blood pkg lock` / `package.lock`
(`blake3:42fa11042ed7c324cab0a0f11eac93b57e55a6f81211fee936d4d73382906335`).
Rebuild with Blood `0.0.27` ([changelog](https://blood-lang.org/changelog)). The original measurements used Blood build #609f4152, Playdate SDK `3.1.2`, Apple Clang `21.0.0`
(`thumbv7em-none-eabihf`, `-mcpu=cortex-m7 -mfloat-abi=hard -mfpu=fpv5-sp-d16
-mno-movt`), and `blood/playdate-spike/arm-gcc.sh` (supplying newlib
9-2019-q4-major headers/archives to Homebrew arm64 `arm-none-eabi-gcc`).

### `examples/bloodstream` (reference example)

- **Static device build:** `pdex.elf` `.text` 25,320 B, `.data` 512 B, `.bss`
  1,160 B (26,992 B total); `Bloodstream.pdx/pdex.bin` **15,784 B** (~180 KB
  total `.pdx` with animated launcher cards). Relocations: 0 `R_ARM_THM_MOV[WT]`,
  0 `.f64`/`d16..d31` VFP (`R_ARM_ABS32` 182, `R_ARM_PREL31` 115,
  `R_ARM_THM_CALL` 469, `R_ARM_THM_JUMP24` 12). Largest `.su` stack frames:
  `std.rt.print_f64` 1,816 B, `std.validate_utf8_nonascii` 1,808 B,
  `bloodstream.main` 792 B (never runs), `start` 720 B, `update` 368 B. Zero
  stack warnings.
- **Simulator build:** built cleanly (`build/sim/libgame.a` -> `pdex.dylib`)
  and launched with zero stderr/stdout errors in `target/playdate/bloodstream-sim.log`.
- **Hardware boot (`PDU1-Y011515`, OS 3.1.2):** Installed to
  `/Games/Bloodstream.pdx` and launched via `pdutil run`. Zero crash (`version`
  clean). OS `stats`: `frame count: 367`, `frame time: 0.010318` s (~10.3 ms at
  50 fps), `gc time: 0.003839` s, `mem alloced: 114,072` B, `mem reserved:
  141,344` B, `mem total: 16,416,308` B, `game: 42.0%`, `audio: 6.2%`. Live
  hardware screen captured and visually inspected
  (`target/playdate/hw-bloodstream/screen.png`, 72,536 ink px, sha256
  `5cb72cb3e2a42aaa`). Removed cleanly afterward.

### `blood/playdate-spike/` (`StrataSpike`, shape proof)

Standalone Blood package (outside `blood/workspace.blood`) loading a Doorstep
`200×120` tone fixture (`Source/shore.bin`, 24,064 B, cut deterministically from
`web/strata.wasm` + `web/strata-lens.js` + `web/strata-country.js` at `(5, 17,
0°)`), developing Strata's 4×4 Bayer ordered screen into a `52×240` 1-bit frame,
writing through `playdate.Graphics.write_frame`, drawing the seated 1-bit top
bar (`THE DOORSTEP`, `HP 42/42 SP 18/18`) through `Graphics` rect/line/font/text
calls, and idling (`return false`) when still. **Scope note:** this shape proof
does **not** include the raycaster, ground/stand/outline passes, creature
sprites, or the game core.

- **Static device build (`sh blood/playdate-spike/build.sh all`):**
  - `pdex.elf`: `.text` 21,820 B, `.data` 528 B, `.bss` 1,176 B (23,524 B total).
  - `StrataSpike.pdx` (device-only, excluding Simulator `pdex.dylib`):
    `pdex.bin` **16,153 B**, `shore.bin` 24,064 B, `Roobert-10-Bold.pft` 9,990 B,
    `launcher/*.pdi` 3,355 B, `pdxinfo` 157 B (**53,719 B total**).
  - Flat `@repr(C)` `Game` size: **36,816 B**.
  - Relocations: 0 `R_ARM_THM_MOV[WT]`, 0 `.f64`/`d16..d31` VFP (`R_ARM_ABS32`
    386, `R_ARM_PREL31` 94, `R_ARM_REL32` 1, `R_ARM_THM_CALL` 264,
    `R_ARM_THM_JUMP24` 13).
  - `.su` stack frames: `strata_spike.main` 36,832 B (never runs on device;
    only roots exports for dead-stripping), largest reachable frame
    `std.rt.print_f64` **1,816 B**, `std.validate_utf8_nonascii` 1,808 B,
    `strata_spike.update` **768 B**. Zero stack warnings.
- **Hardware run (`PDU1-Y011515`, OS 3.1.2 — real console timing):**
  - Booted cleanly with zero crash (`mem alloced: 80,160` B, `mem reserved:
    143,392` B, `mem total: 16,416,308` B, `game: 0.2%` idle after the 65-frame
    burst, `frame time: 0.000075` s).
  - `spike-report.txt` (1 warmup + 64 measured frames of naive per-cell Bayer
    `develop_shore` + `write_frame` + `draw_bar` + `mark_updated_rows`):
    **min 4.528 ms · median 4.621 ms · max 4.855 ms**.
  - Hardware screen (`target/playdate/hw-spike/screen.png`, 18,163 ink px,
    sha256 `de1920b169867a5e`) inspected visually: Doorstep road, trees, horizon
    fade, and `Roobert-10-Bold` top bar rendered crisply.
  - Pixel-exact check: `frame.bin` (12,480 B) matched `target/playdate/spike-ref.bin`
    with **0 diffs across all 12,000 visible bytes** (400×240); all 480 diffs
    are the 2 trailing row-stride padding bytes (`0x00` vs `0xff` in cols 50–51).
  - Removed `/Games/StrataSpike.pdx` and `/Data/com.rastreus.strata.spike`
    cleanly afterward so `/Games/Strata.pdx` remains the only installed Strata
    bundle.
- **Simulator run note:** `pdex.dylib` built cleanly, but launching
  `StrataSpike.pdx` in Simulator 3.1.2 in this headless session did not emit
  `spike-report.txt` under `~/Developer/PlaydateSDK/Disk/Data/com.rastreus.strata.spike`
  (no Simulator crash log; Simulator closed cleanly so USB serial stays free).

### Side-by-side vs Phase 14/15 Rust shell (evidence kinds kept separate)

| Metric | Rust oracle (Phase 14/15, full core + `opening.bin`) | `Bloodstream` (Blood example) | `StrataSpike` (Blood shape proof, no core/raycaster) |
| --- | ---: | ---: | ---: |
| Device `pdex.bin` (static) | 885,838 B (P14) / 881,485 B (P15) | 15,784 B | 16,153 B |
| Device `pdex.elf` total (static) | 4,068,616 B (P14) / 4,060,928 B (P15) | 26,992 B | 23,524 B |
| Max reachable `.stack_sizes`/`.su` frame | 1,704 B (`GameState` deser) | 1,816 B (`std.rt.print_f64`) | 1,816 B (`std.rt.print_f64`; `update` 768 B) |
| `MOVW`/`MOVT` relocs / `.f64` VFP | 0 / 0 (P15) | 0 / 0 | 0 / 0 |
| Hardware `mem alloced` / `reserved` | 921,324 / 5,260,480 B (boot) | 114,072 / 141,344 B | 80,160 / 143,392 B |
| Hardware `develop` + `present` (ms, med / max) | 3.608 / 4.064 ms (`draw_develop` 3.002 + `present` 0.606, P15) | n/a | 4.621 / 4.855 ms (naive Bayer + `write_frame` + `draw_bar`) |

### Route forward (Slice 3)

See [PLAN.md](PLAN.md) Phases 17–26 for the full Blood arc, oracle gates, and
the Phase 16 web-shell mode-by-mode audit. One non-negotiable UI rule from
Russell's console play (2026-12-24 22:15): **talking must stay seated beneath
the picture on the same screen, never becoming a separate navigation page**, and
all long prose/lists/menus page-turn in frame instead of scrolling or shrinking.

## Phase 22 · Blood's picture on the console

Real console, `PDU1-Y011515`, 25 December 2026. Blood's country takes 32 to 98 ms at rest
over the twelve maps, 56 at the median, and 1.17 to 1.29 times what Rust's takes from
the same places on the Doorstep. Neither meets 20 ms on any frame. All 311 frames are the
Rust renderer's, by their hashes. The tables are in [perf/LEDGER.md](perf/LEDGER.md) and
what the review of phases 14 to 22 found in [PLAN.md](PLAN.md), under phase 22.

`python3 blood/playdate/profile.py run` does it again and leaves the console as it was. If
it breaks off, `fetch` takes the times off and clears up. Two builds with the same renderer
can differ by a tenth, so time a change against its parent on the same day.

The review changed this shell in two places: figures are drawn where the game has them
now, and not where the opening first put them, and `restore()` as above. The console still
has phase 15's build. The new one is 881,595 B (`pdex.bin`), with 0 `MOVW`/`MOVT` and 0
double precision.

## Phase 23 · The whole game in Blood

`StrataPlay.pdx`, "Strata Blood" in the launcher, is the whole of the game over the Blood core. It
has its own bundle, `com.rastreus.strata.blood`, so it neither replaces phase 15's
`Strata.pdx` nor shares its save.

**One frame.** The country stays up while anyone talks. The box was seated under it at row 152, four
lines to a page, until phase 28 made it a window, and the picture stands 46 rows higher for as long as the box is there, or
who is speaking would be behind it. A battle has its stage above, three lines of the log and
a strip of actions, and Act, Item and Swap open in that same strip. An ending is seated like talk.
Only the book has the whole screen, and it is opened and shut. Nothing scrolls.

**The buttons** are the table above. In the book, Left, Right and the crank turn its sections:
Journal, Company, Bag and Bestiary. Up and Down turn an entry, and A turns the page of a long one or
opens what can be done there. A page is 45° of the crank. Let go of, the head settled in four
updates, until phase 28. With Still on, a turn of the crank is only shown where it comes to rest.

**The disk.** The browser's own save, written to `new.tmp` and renamed. Where a rename will not write
over a file, as on the console, the last save steps aside as `old.tmp` and is looked for there. It is
put away at a new map, a new beat, the end of a battle and an ending, from the menu, and when the
console locks, runs low or leaves the game.

**The stack.** Opening a save is still the deepest way in: 6,384 B by the call graph, and 5,744 B
seen over the whole journey in the emulator, of about 10,000.

**Not adopted.** A step draws one picture. Nothing of decision 18 is settled here.

## Phase 28 · The window and the float

Both Playdate shells, and the web after the same drawing.

**The window.** Whoever speaks does it over the country, or over the stage of the battle. The frame
is two rows of ink from row 157 to row 237, three columns in from the sides, with two rows of
paper outside it, so the weave never touches the line. The name stands on its upper edge at the
left, cut out of ink, where the scene gives one. The page stands at the right, `1/3 ▸`, and `◦` when there
is no more. There are four lines of 16 rows to a page. Answers are on the last of the pages, in the same
window. The picture stands 46 rows higher while the window is up, as it did under phase 23's box.

**Nothing is drawn twice for a talk.** The country is held in the picture there was. A line, a page or an
answer lays the window over it again and leaves the renderer alone. The country is drawn for a talk
only where whoever is met was not in the picture yet, or has only now been put there.

**The float.** Left and Right turn the head a quarter and leave it 30° short of the new way, which is
still the way it is nearest to. It comes there in three pictures: half of what is left, half
again, and the rest. The crank leaves it exactly where it was let go of. No clock brings
it round. A step does, ahead or back, and so does a step that is refused. A, B, the book, a talk
and a save leave it. With Still on, a turn is one picture, already at rest between the two.

The heading is still the shell's. The game is not told, and no save has it.
