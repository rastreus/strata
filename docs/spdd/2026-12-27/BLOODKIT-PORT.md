# Strata iOS on BloodKit · 27 December 2026

**Status: stopped at the entry gate. Nothing has been ported.** BloodKit's
verification left one defect unresolved, and the brief for this work says to stop
in that case. The defect is cosmetic and confined to two macOS examples. The iOS
route matches its documentation. Russell decides whether the port may start.

Strata was at `b24523d` and BloodKit at `3a3e0cd`, both with clean trees.

## The gate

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

## To resume

Either of these clears the gate:

1. Russell accepts the defect as outside the port's foundation.
2. BloodKit fixes the two examples and records a new visible check.

Then start at phase 1. The map, the choice between a package dependency and a
vendored copy, the port, Strata's gates and its before and after timings have all
not been started.

Two facts from this check matter to phase 1. Neither has been judged against
Strata's frame model.

- BloodKit's last four commits, `b233c2c` to `3a3e0cd`, are not on GitHub, where
  `main` is `80a93ee`. They hold only documentation and pictures. A git dependency
  can pin `80a93ee` today and get the same code.
- `ios/host.blood` is a whole app that owns `UIApplicationMain`, its window and its
  render thread. `open_layer` in `kit/gpu.blood:119`, which draws into a layer the
  caller supplies, is not `pub`. The public `Gpu.open` creates its own layer.
