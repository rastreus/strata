# Strata iOS on BloodKit · 27 December 2026

**Status: done.** The iPhone's game surface is BloodKit's. The first attempt stopped at the
[entry gate](#the-first-gate), with Strata at `b24523d` and BloodKit at `3a3e0cd`.
Russell chose to have the defect fixed first.

## The gate, checked again

| Condition | Result |
| --- | --- |
| No unresolved defect | Met. BloodKit's `f8c5e95` reports the title bar's room to every scene. |
| Fix seen, not only reasoned | Met. `docs/window-buttons-clear.png` there shows both HUDs about 30 points below the buttons. Two separate visible passes are recorded, with zero GPU errors. |
| iOS route as documented | Met. The same record has fresh runs on an iPhone and an iPad simulator. |
| The host surface flagged below | Unchanged. `open_layer` is still unmarked. BloodKit's new `docs/embedding.md` adds the finding that matters more: the kit could not show a finished picture unaltered. |

The fix is on BloodKit's local branch `strata-foldback`. GitHub has `main` at `3a3e0cd`.

## Phase 1: the map

### How a frame got to the screen

| Step | Where | After the port |
| --- | --- | --- |
| The game draws the country | `blood/play`, `blood/picture` | Same |
| HUD, text, portraits and boxes go over it, in one 400 by 240 frame of one bit to the pixel, 52 bytes to the row | `pdb_graphics_*` in `ios/App/Bridge.m` | Same. This is still the game's picture being made. The parity lane holds the country in it to the other shells. |
| The 12,480 bytes are copied into a `CGImage` | `present` in `ios/App/Session.swift` | **BloodKit.** Copied once, into a buffer the GPU reads |
| SwiftUI publishes the image, scales it with `interpolation(.none)` and composites it | `Image` in `ios/App/Strata.swift` | **BloodKit.** One Metal pass into a `CAMetalLayer`, each pixel of the game a whole number of the screen's |

### What the kit had for it

| BloodKit | Fit |
| --- | --- |
| Metal declarations, pipelines, shared buffers, the full-screen triangle, render passes, three frames in flight | Used as they are |
| `Gpu.open`, `open_layer`, `Gpu.draw` | No. Every frame goes through a 16-bit float scene, blur, bloom, a vignette, grading and dither. Black and white would not come out as black and white, and it would be five passes for one. |
| `ios/host.blood` | No. It is a whole app with its own `UIApplicationMain`, window and thread. SwiftUI is Strata's host and stays so. |
| Panels, atlas, game instruments | Nothing to draw. The HUD is part of the picture, and must be to stay the same as the other shells. |

This is a gap and not a mismatch. The kit already had every part that a plain picture needs,
and lacked a public way to put them together in a host's layer. `open_layer` would not have
been that way even if marked `pub`, so it is left as it is.

BloodKit's `b6719d0` adds `kit/picture.blood`. `Picture.open` takes a layer from the host. `write`
copies the bytes, `resize` sets a whole-number scale and `show` presents. Its test reads each
pixel back from the GPU. The size, the bits and the scale are the host's. Nothing about Strata is in it.

### How Strata has the kit

A Git dependency through Blood's package system, in `ios/Surface/package.blood`, pinned by commit
and locked by content hash. No copy of BloodKit is in this repository.

The surface is a static library of its own, beside the game's. Blood's `--rt-prefix` gives it a
runtime under other names, so the two link into one app. The game's library is built exactly as
before, from the same sources by the same steps, so the port cannot change what the core puts out.

`b6719d0` is not on GitHub until Russell pushes it, and Blood refuses a redirected remote. Until then
`BLOODKIT=/path/to/bloodkit` tells `ios/library.sh` to take the same commit from a clone. The
committed hash still has to match, so what is tested here is what GitHub will serve.

### The boundary

| BloodKit, by `ios/Surface` | Swift and SwiftUI, not ported |
| --- | --- |
| The bytes of a finished frame, from `journey_frame` to the display | The place and size of the picture, its shadow and its gestures |
| The layer's device, format and drawable size, and frames in flight | The view that owns the layer, the 30 Hz clock, pausing and the keys |
| Whole-number scaling, black and white exactly | What VoiceOver is told, haptics, title, menu, Settings, Bestiary, widget, intents, Clip, publication and saves |

Small still pictures of creatures in the Bestiary, the widget and the Clip stay `CGImage`s. An
extension has no Metal layer to draw in, and a list of buttons is SwiftUI's own work.

## Phase 2: the port

`384565d`, over BloodKit's `b6719d0`.

- `ios/Surface/surface.blood` is the whole of the Blood side: open, draw, show, read and close.
- `ios/App/Surface.swift` is a `UIView` over a `CAMetalLayer`. It is made with the first frame, so
  a title with no journey begun needs no Metal. It is kept while the menu is up, and shows the last
  frame again when it comes back to a window or the app comes back to the front.
- `Session.image` is gone. `Session.frames` counts frames, and each one still tells SwiftUI
  to read the words again.
- The shadow is cast by a black rectangle behind the picture, since the picture is no longer an `Image`.
- `ios/library.sh` builds both libraries. It fails if the surface exports any name that is not its own.

No source under `ios/Blood`, `ios/Shared`, `ios/Widget`, `ios/Clip`, `ios/Platform` or `blood/` changed,
nor did `Bestiary.swift`, `Intents.swift`, `Publication.swift`, `Storage.c` or any test or lane but
`library.sh`. In the Release build all 55 object files of the game's library are the same bytes as before.

## Phase 3: proof

No test, lane, reference or limit was changed. Every lane ran with `BLOODKIT` naming the local clone.

| Gate | iPhone 18 Pro Max | iPhone 17 |
| --- | --- | --- |
| `parity.sh`: four countries of 12,480 bytes, 36 save prefixes, every visible pixel of four screens, five replays | Pass | Pass |
| `check.sh`: 3 tests, 28 captures, the trace held to the web, the cartridge and the Rust | Pass | Pass |
| `saves-app.sh`: 13 comparisons by touch, across cuts and repairs | Pass | Pass |
| `platform.sh`: publication, companion, intents, Clip, nine widget pictures | Pass | Pass |
| `surfaces.sh`: the widget on Home and Lock Screens, Spotlight | Pass | Pass |

`check-saves.sh` passed: 768 interruption histories of the phone's saves, the browser's Wasm rebuilt
to the same file, and all 7 interchange cases, every way between web, Playdate and phone.

The Cargo suite passed. Seed 42 ends in victory after 12 beats and 1,126 turns, and both matrices reach all
five endings. The Node suite passed, 260 of 260 with none skipped, with its files run one at a time (`--test-concurrency=1`). Run
all at once, it failed twice on suites that reached their time limits, both times with the simulators
or their leavings on the same Mac. Nothing it tests was changed by the port.

BloodKit passed its own: check, lint, 29 tests, clean builds, five examples offscreen, the main app in
a visible window, and its two scenes on a new iPhone and a new iPad simulator, with zero GPU errors.

### The same picture

The parity lane used to compare the screen with the bytes given to SwiftUI. It now compares it with the
bytes in the buffer the GPU read, and stops if the GPU could not finish a frame. All four composed
frames on both phones are the same bytes as before the port.

The 28 captures of each phone were also compared with the same captures before the port, all but the
status bar:

- The game's picture is the same to the pixel in every one.
- The title, Settings, the menu and the Bestiary are the same to the pixel. The exception is a system
  button in the search field, caught at another moment of its fade.
- The shadow around the picture differs by one level in 255. On the 17, capture 27 has differences of
  up to four levels below the picture too.

A video of `testTrace` shows the picture area go from the title straight to the whole picture, at
Begin and at Resume. No black frame comes between, in the old build or the new one.

### Frame times

Release builds of `63a9a9f` (before) and of the port (after), by turns on the same simulator, with
sound and motion on. Each row is 360 changed frames in ten replays. The frame depends on the Mac as
well as the build, so the rounds are kept apart: the first came straight after heavy work, with
its cores still at speed, and the second on a quiet machine. **Simulator numbers only.**

| Simulator | Round | Build | Mean | p50 | p95 | p99 | Worst |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 18 Pro Max | Busy | Before | 0.894 ms | 0.729 ms | 0.941 ms | 1.603 ms | 40.772 ms |
| 18 Pro Max | Busy | After | 1.005 ms | 0.836 ms | 1.066 ms | 2.082 ms | 43.186 ms |
| 18 Pro Max | Quiet | Before | 1.348 ms | 1.091 ms | 2.021 ms | 2.434 ms | 44.112 ms |
| 18 Pro Max | Quiet | After | 1.532 ms | 1.339 ms | 2.205 ms | 2.889 ms | 45.128 ms |
| 17 | Busy | Before | 0.925 ms | 0.729 ms | 1.197 ms | 2.041 ms | 39.707 ms |
| 17 | Busy | After | 0.993 ms | 0.829 ms | 1.062 ms | 1.781 ms | 42.825 ms |
| 17 | Quiet | Before | 1.348 ms | 1.143 ms | 1.949 ms | 2.319 ms | 43.881 ms |
| 17 | Quiet | After | 1.611 ms | 1.492 ms | 2.418 ms | 2.686 ms | 41.440 ms |

| Simulator | Build | Cold launch, four each | Peak memory | Missed refreshes, all rounds |
| --- | --- | ---: | ---: | ---: |
| 18 Pro Max | Before | 437 to 495 ms | 247 MB | 12 |
| 18 Pro Max | After | 469 to 510 ms | 252 MB | 12 |
| 17 | Before | 433 to 494 ms | 247 MB | 12 |
| 17 | After | 456 to 514 ms | 252 MB | 12 |

- **A frame costs 0.1 to 0.35 ms more at the median**, and at p95 between 0.14 ms less and 0.47 ms more.
  The budget is 16.67 ms at p95. The worst p95 of any single replay after the port was 3.95 ms, and
  2.69 ms before it.
- A cold launch is about 20 to 30 ms slower, peak memory is 5 MB more and the program is 250 KB larger.
- The two do not end in the same place. Before, the clock stopped when SwiftUI had the image, and
  its scaling and upload came later, uncounted. After, it stops when Metal has the finished pass.
- Each profile has one frame near 40 ms, in the third replay, and three missed refreshes with it.
  The build before the port has the same one.

## What is left

- **Push BloodKit first.** `b6719d0` is on its local branch `strata-foldback`. Until that commit is on
  GitHub, a build of the phone needs `BLOODKIT`. If the branch is squashed or rebased, the pin
  and the lock here have to follow the new commit.
- Nothing has run on a phone. The [physical checklist](../../../ios/HARDWARE.md) still waits for Russell.
  A device build needs an `ios-arm64` library of both halves, and neither is made today.
- The surface draws on the main thread, and `nextDrawable` can wait there. At 30 frames a second no
  such wait showed in the simulator. A phone should be measured for it.

## The first gate

The brief stops the port if BloodKit's verification (job 690) "found an unresolved
defect", or if "the iOS route is not in the shape its docs claim".

| Condition | Result |
| --- | --- |
| No unresolved defect | **Not met.** One is recorded and still open. |
| iOS route as documented | Met |

### The open defect

BloodKit's `docs/verification-2026-12-27.md` reports that the macOS window buttons
touch the top-left instrument in the Arena and Racing examples. It names a top
inset as the likely fix and says "It is not applied here."

It is still open at `3a3e0cd`. `examples/arena.blood:7` and
`examples/racing.blood:7` still pass an empty `Insets {}`, and no code changed
between the verified revision `80a93ee` and `3a3e0cd`.

The iOS route does not share it:

- The overlap needs the macOS title bar. That window is opened by `run_window` in
  `kit/window.blood`, which nothing under `ios/` calls.
- `ios/host.blood` passes the view's real safe-area insets. Fresh Arena and Racing
  captures on an iPhone 17 and an iPad Pro 11-inch showed every instrument clear
  of the edges and of each other.

### The iOS route

Checked in a scratch clone of `3a3e0cd` with Blood 0.0.25 and two new iOS 27.3
simulators, since deleted. BloodKit's own tree was not touched.

- `sh ios/build.sh clean` passed, with check and lint clean.
- `BLOOD_NO_VERDICT_CACHE=1 blood test` executed 25 tests and passed 25.
- `sh ios/measure.sh UDID --landscape` passed on both simulators.

| Simulator | Scene | Frame rate | HUD CPU per frame | GPU errors |
| --- | --- | ---: | ---: | ---: |
| iPhone 17 | Arena | 60.01 fps | 0.0056 ms | 0 |
| iPhone 17 | Racing | 60.00 fps | 0.0050 ms | 0 |
| iPad Pro 11-inch (M5) | Arena | 60.00 fps | 0.0044 ms | 0 |
| iPad Pro 11-inch (M5) | Racing | 59.99 fps | 0.0047 ms | 0 |

The Mac was heavily loaded, with a load average near 110. These are BloodKit's
scenes, not Strata's, so they are not a "before" timing for the port.

### What it left for phase 1

- BloodKit's last four commits, `b233c2c` to `3a3e0cd`, are not on GitHub, where
  `main` is `80a93ee`. They hold only documentation and pictures. A git dependency
  can pin `80a93ee` today and get the same code.
- `ios/host.blood` is a whole app that owns `UIApplicationMain`, its window and its
  render thread. `open_layer` in `kit/gpu.blood:119`, which draws into a layer the
  caller supplies, is not `pub`. The public `Gpu.open` creates its own layer.
