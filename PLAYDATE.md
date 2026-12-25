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
| | `step.rs:22` `Interact` | Nothing. The shell says which way, and the core has no heading | Stays |
| | `view.rs:233`, `953` `available_actions` | Strings for the web's row of buttons, made in every view | Debt 2 |
| Sound | `step.rs:38-42` `StepResult`, pushed at 44 places in `step.rs`, `dialogue.rs:670`, `folk.rs:663` and the modules they call | Names as loose strings. A wrong one would be silence | Typed: `Cue` and `Event` |
| | `web/strata-score.js:302` `cues` | The music is not in the core. The web works it out from two whole views | Debt 3 |
| Saves | `lib.rs:67`, `lib.rs:71`, `save.rs` | Text in and text out, with no path and no key | Stays, behind `save` and `open` |
| | `web/strata-app.js:827`, `2750` | The web opens the save to read `run.walked` and `run.familiar` | Debt 4 |
| | `web/strata-app.js:824`, `830`, `1541`, `2927`, and the CLI's journal | Shells know some flags by name | Debt 5 |
| Timing | `folk.rs:16` `HOUR` | Nothing. An hour is a hundred steps | Stays |
| | `world.rs:522`, `graph/mod.rs:39`, `graph/engine.rs:51, 220`, `graph/seed.rs:32, 214` | The first use of each table pays for reading all of it | Stays lazy. A shell may pay at its title |
| Text | `view.rs` and every line of dialogue | English, cut for a 480×320 page: 215 characters a line, 56 an answer | Stays, and fits: see below |
| Views | `view.rs:686-850` `ViewWriter` | What is new since last time, worked out inside a JSON writer | Split: `Kept` and `ViewWriter` |
| System | `use std` in seven files, `OnceLock` in four | An operating system | Gone: `no_std` with `alloc` |
| Reach | `strata-wasm/src/lib.rs:16, 105`, `strata-cli/src/main.rs:473-503` | Both shells held the `Game` and read its state | Both hold a `Session` |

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
2. **`available_actions`.** The same. It costs a few strings a turn. A shell that
   takes `glance` pays for it too.
3. **The music needs two whole views.** `strata-score.js` compares the last view with this
   one. To name its cues in the core would move the score there, with 11 cues
   becoming about 30. A Playdate shell can compare two glances, or play the 11.
4. **The web reads its save** in two places. The view has no field for either, and a new
   one would change every view.
5. **Flags known by name.** The journal's hum waits on `called_to_adventure`, and the map
   on whichever flag stands for each road. The same reason.
6. **When to save is written twice**, once in each shell. It belongs to a shell by law
   6, but a third will copy the rule again: a new map, a new beat, the end of a battle.
7. **The view is made of new strings.** `entities` previews a conversation for
   everybody on the map, to know who has something to say. It is the dearest part of a
   turn. Whether that matters is measured below.
8. **The save goes through `serde_json`,** and so does the graph's own index. It is the
   deepest stack in the core. A flat save would be another format, and old
   journeys have to open.

## The buttons

| | In the country | In a list, a page or a battle |
| --- | --- | --- |
| Up, Down | A step ahead, a step back | Move the choice |
| Left, Right | A quarter-turn of the head | Move across, or turn the page |
| A | Reach ahead | Choose |
| B | Open the Journal | Back |
| Crank | Turn the head, freely | Turn the pages |

Save, sound and reduced motion go in the system menu, which has room for three items.

**The crank earns one use, which is looking.** A turn of the head is already free, is
never told to the game, and is held to four ways by a cross of buttons and nothing
else. The crank gives it back its circle. Letting go settles to the nearest of the four, as does a
step. In the Journal and the Bestiary it turns pages, for the same reason: that too is only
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

## The risks

In the order they are likely to hurt.

1. **The picture in a moving frame.** A step is a glide of 150 ms and a turn of the head
   165 ms, and every frame of either is a new picture of the whole screen. Nothing
   of the last one can be kept.
2. **What the web keeps in memory.** It keeps a drawing of 5,440 bytes for every distinct tile of
   ground, cuts every model from sixteen sides with a float of depth to each cell, and gives
   each creature 48 views. None of that was made to fit in 16 MB.
3. **The stack.** Rust's `serde` and the long matches of dialogue were written for a
   stack of a megabyte.
4. **Making the view.** A turn makes strings for a page of buttons that is not there.
5. **Double precision.** Every number in the web's lens is a double. All of it has to be
   single here, and look the same.
6. **The crawl of the screen.** The dither is fixed to the glass. On the web it slides by whole
   squares when the head turns. On a reflective screen at 30 frames that wants looking
   at on the real thing.

Reaction time, frame pacing in play and running out of flash are not among them.
