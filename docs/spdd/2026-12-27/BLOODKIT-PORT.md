# Strata iOS on BloodKit · 27 December 2026

**Status: the gate is clear and phase 1 is done.** The first attempt stopped at the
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
| HUD, text, portraits and boxes go over it, in one 400 by 240 frame of one bit to the pixel, 52 bytes to the row | `pdb_graphics_*` in `ios/App/Bridge.m` | Same. This is still the game's picture being made, and the parity lane holds it to the other shells. |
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
