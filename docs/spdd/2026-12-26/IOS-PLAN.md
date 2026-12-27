# Strata on iPhone · assessment and proposed plan

26 December 2026 · audit of main at `83a5a91` · original proposal, amended below

## Amendment · 26 December 2026

Russell approved this plan with the following directions, which supersede the proposal below.

- **Portrait only.** Lock the phone upright. Center the integer-scaled landscape frame above the touch deck within the safe area. Omit landscape layouts and rotation lanes.
- **Native and idiomatic.** Use iPhone UI around the unchanged 1-bit world. Keep dialogue in the rendered world per the phase 28 decision.
- Phase 1 covers display and touch input, including horizontal drag for looking and page swipes alongside discrete controls. Saves follow in Phase 2, native Bestiary in Phase 3 and parity and budgets in Phase 4. Hardware waits for Russell’s explicit call. Decision 18 stands.

**Phases 1–5 are built** for the simulator. [ios/README.md](../../../ios/README.md) covers the lanes,
save layer, native surfaces, Release replay and the platform layer. See the [budget record](../../../PLAYDATE.md#iphone-frame-proposals)
and [physical checklist](../../../ios/HARDWARE.md). Nothing has run on a phone. The original phase numbering below
predates the amendment.

### Phase 1 · Completion record

27 December 2026 · shell at `31c817c` · **every number here is a simulator model number**

The run that built Phase 1 stopped before it was verified. Its work was committed in `8bd0c87` and
this is the proof it lacked. The lane passed on `3dc374c` as it stood, and then on `31c817c` with the
cases it had not covered. Run it with `bash ios/check.sh`, or with `max` or `small` for one phone.

| Presentation as built | iPhone 18 Pro Max | iPhone 17 |
| --- | --- | --- |
| Screen, pixels | 1320 × 2868 | 1206 × 2622 |
| Scale | 3×, nearest, every block of nine pixels alike | the same |
| Picture, pixels | 1200 × 720 at (60, 570) | 1200 × 720 at (3, 555) |
| Dark margin each side | 60 px | 3 px |
| Controls | Four ways at 54 pt, A and B at 68 pt, all under the picture in the lower half | the same |

| Asked for | Verdict | Evidence, by capture number or test |
| --- | --- | --- |
| Xcode project in `ios/`, Swift host, Blood as a static library | Pass | The lane checks arm64, the simulator platform and the imports of a clean build. `library.sh` checks the laws and the exports |
| Portrait only | Pass | One orientation in the built app. 26: laid on its side, no frame changes |
| Whole scale, nearest, safe areas, deck below | Pass | The table above, `testHolds` and `frames.swift`. 25 |
| The picture stays put under native sheets | **Failed, fixed** | The Bestiary’s keyboard moved it up on both phones and cut it to 2× on the 17. Fixed in `925bd86`. Every capture now compares its frame |
| Move, turn, open and advance dialogue in the real game | Pass | 10, 11, 13, 14. A blocked step 06, a battle 16, the return 17 |
| Drag to look, swipe for pages, buttons enough alone | Pass | 07, 09. An up or down drag and a tap on the picture do nothing |
| No look or page is a command | Pass | `testTrace`. Steps with looks, pages, the native book and the menu between them leave the same 3,267 bytes as the steps alone on the web, the cartridge and the Rust |
| A step squares the view | Pass | Every step of `testTrace`, from a heading let go between two ways |
| No duplicate input. Holds and cancelled touches | Pass | 1.2 s held is 5 steps and a held turn is one. Dragged on to another button, one step and nothing from the other. Taken away by another app, a hold of 6 s, which would be 27 steps, stops at 11. 27 |
| Everything reached without scrolling, clipping or an accessory | Pass | Each control is hittable, 44 pt or more and apart from the others |
| Still changed in play, leaving and coming back | Pass | Both settings rest at the same headings and cost no turn. 15 |
| Transcript | Pass | The words drawn are the picture’s accessibility label, and change with each page |
| Native title, menu and settings, dialogue in the world | Pass after a fix | 01, 02, 24. The sheets had the system’s blue and not the game’s brass. Fixed in `0683e83`. 13 and 14 are the core’s own drawing |
| Repeatable lane on both phones, evidence kept | Pass | `target/ios/31c817c/phase1/{max,small}`, ignored by Git |
| Same cases on the web and the cartridge | Pass | Cancelled touches in `tests/touch.test.js`. Looks and pages untold in `blood/play/host.c` |

**Not shown by this lane.** Sound is scheduled in every parity profile, but nobody has listened to it.
VoiceOver has not been run, though each control answers its activation. Reduce Motion turns the same
switch as Still, and the lane turns only Still. Touch latency, the feel of the deck and
reading in daylight need [the phone](../../../ios/HARDWARE.md).

**Findings for Russell, left as they are.**

- **Phones a little narrower than the 17 get 2×.** Three times 400 is 1200 pixels. By the same rule a phone
  1179 or 1170 pixels wide shows a picture of 800, about two thirds of its width. Worked out, not run.
  The two phones of the lanes both clear 1200. A crop, a fractional scale or a smaller picture is a decision.
- **No game controller.** Section 4 recommends touch and a pad. The approved Phase 1 names touch alone, so
  there is no pad to lose and no test of it.
- **Begin asks nothing when a journey is kept.** It is beside Continue, and the next save replaces that journey.
  The other shells do the same. It is a question about saves and the title for all of them.

### Phase 5 · Around the game

Russell’s direction of 26 December adds a quiet presence on the phone. Play, decisions and the
world stay in Strata. The player can choose a creature already met from the native Bestiary and
change that choice there. A new journey’s first sighting is the first companion. There is nothing to
feed, collect or keep up with. No notifications, penalties or counters on display.

**One writer.** The phone publishes on Begin, Continue, return to the foreground, a new discovery,
a change of hour, a sound of the hour or a companion choice. The separate phone reading uses the
shell’s existing Glance. Only a match to one of the six public hour messages becomes a sound code.
The other text never crosses. The group holds a single versioned JSON file with discovered numbers
and names, the chosen number, name and ink, the arrival and current hour labels, sound code and a
visit count. The main thread encodes the entire value before an atomic replacement in the same
container. A reader can see the old or new file. A missing or undecodable file gives a neutral
view. The portrait cannot arrive separately. Widget reload and Spotlight replacement follow
publication. Those system caches can lag. This file has no role in recovery or gameplay, and
nothing outside the game opens a save.

**What “away” means here.** The player can be elsewhere when the glass rings. The world reports
only what can be heard from where they stand. The wedding can pass without attendance. Its distant
sound gives away neither the place nor the people. The hour is absent before landing. After landing
there are three hours per day and no season. The clock counts walking. The phone cannot honestly
report an event during suspension. It reports the last heard sound of the current hour, a turn
since arrival or a still hour. Time on the phone changes the pose alone. A visit or an evening
can change it too.

**Disclosure audit, surface by surface.** All pass.

| Surface | What it can show | What holds it there |
| --- | --- | --- |
| Widget | One creature already met, the hour the game shows, one of six sounds of the hour in short form | Written only from the live discoveries and an exact match to the game’s own six lines, each heard only where the player stands. No other toast, place, person or outcome is exported. `privacySensitive` lets a locked phone hide it |
| Shortcuts and Siri | Continue, the same short report, a card from the met list | A lookup for an unmet number returns nothing and opens nothing. The app checks the live list again after its ordinary Continue |
| Spotlight | Names already met, “Strata · Bestiary” | The whole set is replaced on each visit, so an older journey’s names go. Searched in the simulator for one met and one unmet |
| Clip | Number, name, drawing and caption of one of the 64 | The same text and picture as the public Bestiary, compared entry by entry. No group access, game library, map, status, field note or route. Any other number gets a plain invitation |
| Shared card | A link with a public number in it | No name, status or progress in the link. Only a met creature has a Share button |

The Clip carries the pictures of all eighty public pieces and the captions of the sixty-four, so
someone who unpacks it finds what the public Bestiary already shows.

**Russell’s later gate.** The simulator uses the reserved host `strata.example`. Before external
invocation Russell must choose a controlled HTTPS host and final identifiers, provision parent,
Clip, widget and App Group, configure associated domains including the Clip’s `appclips:` service,
serve the matching apple-app-site-association file, and configure the Clip experience, invocation
URL and full-game destination in App Store Connect. Test real invocation and the installed-app
path then. No domain, account, store record, signing service or distribution work is part of this
phase. Hardware still waits for Russell. See the [simulator lane](../../../ios/README.md#around-the-game).

**Evidence, all from simulators.** Phase 5 is complete against the brief for the simulator.
`ios/platform.sh` proves the publication, three torn copies, the companion choice, intent answers
and the Clip by a local URL. `ios/surfaces.sh` puts the built extension on the Home Screen, small
and medium, and in the Lock Screen editor, taps through to the card and searches Spotlight. That lane found one fault. In the Clear
and Tinted looks the system keeps only opacity, and the companion was a blank disc. Its plate now
stays in full color there. Not exercised: Siri by voice, the listing inside the Shortcuts app,
the StandBy view (the small widget allows its background to be removed for it), and the Clip from
a real link. These wait with the store gate and the [physical checklist](../../../ios/HARDWARE.md).

## The original assessment

**Can an iPhone show the same Blood game?** Yes on the arm64 simulator. A Swift app started the existing
cartridge and showed the opening country. No change to the core was required. The next test is whether a
player can start, look, walk, read and return to play on either phone without scrolling the screen or
losing a turn.

Decision 17 puts play in Blood. Keep the Rust CLI as oracle. Keep Swift responsible for iOS services. The
smallest useful first change would be an isolated Blood entry and a narrow host interface beside the
existing packages. The spike found no reason to change `strata.seam`.

## 1 · Where a shell begins

[The seam](../../../blood/core/seam.blood) has **no framebuffer, present callback, input poll or audio
device**. Those belong above it. A port of the Wasm exports alone would give Swift text. A port of the
cartridge exports alone would require much of a Playdate. Here is what each actually does.

| Boundary | Browser | Playdate |
| --- | --- | --- |
| Entry | `web/strata-wasm.js` instantiates an import-free module. `blood/browser/{browser.blood,abi.c}` keep a session and reply buffers. `game_init(lo,hi)` splits a 64-bit seed. `game_step` and `game_load` consume allocated UTF-8 spans. Free inputs, copy events and view from pointer/length exports before the next mutation, save from `game_save_prepare` and `game_save_ptr` before the next save. | The pinned playdate-blood C runtime (playdate/c/runtime.c, eventHandler → start and update) allocates zeroed storage of `pd_game_size`. `blood/cartridge/src/main.blood` exports `pd_game_start`, `pd_game_update`, `pd_game_event`. Start sets 30 Hz, installs menu items and calls `play.make`. First update paints once. Later updates return whether drawn. `blood/rehearsal` drives the same shell for tests. |
| Present | `index.html`, `web/strata-app.js` and `strata-country.js` draw a 480 × 320 logical Canvas 2D picture, ink and paper in browser pixels, with a separate text canvas resized for device scale. JS draws on state changes and requests animation frames for motion. The browser composites. No packed bits cross Wasm. | `blood/picture` renders 400 × 240, one bit, MSB first, 1 white. 52 bytes per row, 50 visible, 12,480 bytes total. `blood/play/draw.blood` writes the country (sometimes offset for a reading window), then uses graphics calls for paper, type, sprites and indicators. It marks rows 0–239. The C update callback returns the redraw flag to the SDK. The raw country alone is incomplete UI. |
| Hand | Keyboard, touch deck and polled gamepad (web/strata-pad.js) feed JS actions. Left/right turn, up/down walk or back up, confirm reaches, back/menu and book controls depend on the screen. `web/strata-lens.js` and the app's heading, leaning and glide give the floating rest and page buttons stand in for cranking. No physical crank stream. | `play.Hand` carries pushed and held masks, crank delta, menu save/sound/still and milliseconds. Sample even across screens, zero when docked. `hand.blood` handles repeat, eases button turns to 30° short, lets crank yaw rest freely and waits four quiet updates in Still. A step squares even on refusal. Reach uses nearest direction. Accumulate 45° for book sections or reading leaves, ignore at title. |
| Time and sound | `strata-score.js` compares views for cues and accompaniment. `strata-audio.js` schedules Web Audio after user activation, respecting visibility and mute. Animation, repeat and gamepad polls use shell time. | `shell.blood` finishes crossings before taking input and accompanies even without repaint. `voices.blood` interprets turn feedback, `score.blood` schedules music through SDK synths on a 44,100-sample/s clock. The system menu controls sound and Still. Neither 30 Hz nor the sound clock counts turns. |
| Storage | `strata-app.js` uses one origin-local `strata-save-v1` string. Successful setItem replaces it. No backup protocol or implied disk durability. Preferences and history stay separate. | `store.blood` uses the three journey names below, a 131,072-byte read cap and separate small notes. Menu Save is latched for update. Lock, low power and termination call `play.leave`, which saves after commands. |

Both offer manual Save and automatically save outside title on a map change, beat increase, battle end or
victory (compare `strata-app.js` shouldSave with `Held.tell`). These are duplicated shell policies. Test
the triggers together.

### Contract for a third shell

- Own one long-lived Session per journey context, serialize access and supply memory and seed. Use only
  the seam and its permitted value types. Begin or open through it. A refused open leaves the current game
  intact. Issue one `tell(Command)` per intended game action. Consume the returned events and cues. Never
  inspect GameState, run a second rules engine, or infer outcomes in Swift.
- Read `view` or maintain `Kept`, ask `changed`, `glance` and the indicated parts. Ask for tile and
  walkability. Resolve art by slug. Provide presentation, accessible reading order and transcript,
  controls, sound, monotonic timing, lifecycle and storage. Never call into a mutating session from
  drawing or audio. No host calls, clocks, threads or I/O in core.
- Keep camera yaw distinct from the game's facing. Looking, browsing the Bestiary, changing page, pausing
  and redrawing must leave the entire save unchanged. Never persist heading. Only explicit actions from a
  book may issue commands. No crank gesture may walk, answer or pass time.
- Preserve opaque save bytes and older loads. No parse/re-encode, even to change one field. Keep settings
  outside. Serialize writes through recovery, including on resume. Never show success before publication.

**Most consequential gap in the view.** The web has to read inside a save to reconstruct information
missing from the view. See `JSON.parse(engine.save()).run.walked` and `.run.familiar` in
`web/strata-app.js`. This defeats opacity and tempts another host to round 64-bit values or expose
undiscovered information. If iOS needs those readings, first propose narrow read-only Blood queries with
disclosure tests and stable legacy bytes. Never copy those reads into Swift.

**Phase 3 implementation.** The browser now asks `Session.walked` and `Session.familiarity` about
one place at a time. The latter returns only a depth from zero through three. The native list uses
`Session.discoveries` and `Session.discovery_count`. None of these queries needs a mutable session.
The original full catalogue remains available to the existing shells under their existing rules.

Other couplings found against [the seam laws and debt](../../../PLAYDATE.md#known-debt) in the current
Blood path:

- The strongest platform assumption **inside core** is browser artwork filenames in `species.blood`,
  `cast.blood`, `view.blood` and `writer.blood` (including speaker and enemy SVGs). Ignore filenames on
  iOS. The glance also builds English `available_actions` with legacy command labels and menu indices.
  Never use that prose to determine legality.
- `command.blood`, `told.blood`, `writer.blood` and `save.blood` preserve browser/Rust JSON conventions,
  string tags and exact text spelling. Keep them compatible. The split seed, Wasm pointers and global
  buffer lifetime are adapter details. Blood has its own reader and writer. The historical Rust serde
  stack concern is separate.
- The 11 named cues leave richer transitions to view comparison. Journal and road visibility still depend
  on named flags. The map's speaker preview depends on conversation logic inside the game. Keep that query
  there. Never reconstruct it from flag names in the host.
- Fixed dimensions, row padding, big map scratch space, SDK font metrics, graphics primitives and
  update-count easing are **shell** assumptions. Reusing the picture requires an explicit choice for each.
  No evidence that the core requires a screen size, device clock or 32-bit pointers.

### Publication is a separate interface

[Recovery model](SAVE-RECOVERY-MODEL.md) and [Dafny L1–L5](SaveRecovery.dfy) govern file hosts. One writer
starts empty or with one complete J. Completed operations persist in order. Rename and unlink are atomic.
Writes can tear.

1. **L1** A cut forgets handles and work, retaining disk and publication history. Only N (`new.tmp`) may
   be partial, even zero length. Never recover from N, even complete.
2. **L2** Truncate, write and close N. Only successful N → J (`journey.json`) publishes. Replace is
   atomic. Refuse leaves both unchanged. On collision unlink stale O (`old.tmp`), move J → O, retry N → J,
   then remove O. O governs the gap. J immediately wins over stale O, even before acknowledgement. Attempt
   rollback on second install failure with a backup, an extra fault outside the model.
3. **L3** Before retry, probe J. Only on absence repair O → J and re-probe on success. Continue reads J in
   full. Leave N untouched. Recovery changes no publication. Return exactly the last published length and
   bytes, absent iff none. A cut either side of repair is safe.
4. **L4–L5** From ready, uninterrupted Save or retry publishes its complete candidate under either policy.
   After any finite history of cuts and operations uninterrupted recovery satisfies L3. No progress
   promised during continuing cuts. Proof of the model and checks of each implementation are both
   required.

## 2 · Native spike

[Boot capture · unedited 1320 × 2868 PNG](ios-boot.png) · iPhone 18 Pro Max simulator, iOS 27.3, UDID
`8EC08E6C-8033-4D8B-B1AE-02B220088DED`. Apple silicon, Xcode 27.3 (27C47), Blood build #609f4152. Rebuild with Blood 0.0.25.
**Booted.** Only the screenshot and this account are retained in Git. Throwaway Swift, C, objects, assets
and app lived outside the tree under `/tmp/strata-ios.NFlhMn`. No dependency on them in builds or gates.

### How the frame reached Swift

1. Use the same cartridge assets as `sh blood/play/build.sh cartridge sim`. From `blood/cartridge`, run
   `blood build . --emit ir -o "$D/ir"` with D a scratch directory. The native path emitted 54 LLVM IR
   shards for `aarch64-apple-darwin`, including the game, runtime, picture and cartridge. The package-name
   invocation for IR failed with “expected exactly one build entry: cartridge”. The directory succeeded.
   Avoid the macOS simulator archive and the console's 32-bit Wasm-to-Thumb path.
2. Rename the scratch IR definition of `@main(` in `0004-entry.ll` to `@cartridge_unused_main(` so Swift
   owns main. Recompile that shard in place of its original object. Compile each .ll with
   `xcrun --sdk iphonesimulator clang -target arm64-apple-ios27.3-simulator -O1 -ffp-contract=off -Wno-override-module -c`.
   No change to Blood source or pointer width. Check with nm for pd_game_size/start/update/event and with
   `xcrun vtool -show-build` on the linked executable. Observed IOSSIMULATOR, minimum and SDK 27.3.
3. Compile a scratch C bridge with the same target and `-DCARTRIDGE`. Adapt the beginning of
   `blood/play/host.c` through press(), omitting recovery instrumentation and test programs. Supply its
   pdb_* calls, bundled art root, font widths, empty memory disk and deterministic clock. Export
   `const uint8_t *spike(const char *root)`. Inside, calloc the size returned by Blood, start, settle,
   require Begin, press A and require a country write. Advance opening leaves with A while paper starts at
   row 155 (limit 40). Require country and HP text, return the static frame. The host clock seeds Begin.
   This is separate from the seed-42 gate.
4. Set SDKROOT with `xcrun --sdk iphonesimulator --show-sdk-path`. Link with
   `xcrun swiftc -sdk "$SDKROOT" -target arm64-apple-ios27.3-simulator -parse-as-library -import-objc-header bridge.h Boot.swift *.o -Xlinker -dead_strip -o Spike.app/Spike`.
   UIKit calls the bridge once, expands bit `128 >> (x % 8)` of byte `52*y + x/8` into 0 or 255, copies
   into a grayscale CGImage and centers a nearest-filtered UIImageView. No web view, captured fixture or
   Rust game linked.
5. Supply an iPhone app plist and launch screen, sign ad hoc, use `xcrun simctl` boot, install, launch and
   io screenshot on the explicit UDID. The first legacy window attempt trapped in startup (SIGTRAP) and
   captured SpringBoard. A scene manifest, scene configuration and UIWindow(windowScene:) succeeded. Only
   the second capture is evidence.

The image is the country after scripted Begin. The headless host measures text and records drawing calls
without rasterizing the HUD, title or dialogue. Its sound and disk are doubles. This proves native
execution through a real frame write. It leaves sustained play, composition, input, persistence,
performance and device ABI untested. The host IR contains a desktop runtime including crash handling.
Audit its imports, initialization, signal handling and lifetime before adoption. Prefer a library entry
without the synthetic main if the compiler permits it. Make unexpected triples, entry counts or missing
symbols fail early.

## 3 · Proposed phases for Russell

Use SoccerBoard's `docs/spdd/2026-12-26/IPHONE-UX-PLAN.md` phone pair. Run **Max** (18 Pro Max) and
**small** (17) on 27.3, both orientations. Check the real safe rectangle even on a regular-width landscape
phone. Following Jpad's `scripts/check-app-destination.sh`, resolve one arm64 simulator UDID before
building, reject generic or x86_64 destinations, verify SDK and linked platform. As in Jpad’s
`scripts/build-jpad-ffi.sh`, keep simulator and eventual device libraries distinct even on arm64. Separate
derived data and preserve each attempt under ignored `target/ios/<revision>/<phase>/<lane>/<run>/` with
tool versions, destination, inputs, logs, xcresult, screenshots and relevant raw bytes or traces. Keep
failures beside reruns. Never publish save data or promote failures to references.

Keep the same Rust trace, Blood compiler pin and [audit](SDLC-AUDIT.md) distinction between modeled and
measured evidence. Extend `blood/laws.mjs` to check the new Blood shell. Limit its Swift bridge to the
agreed exports. Require clean builds from source and a separate link check before UI tests.

### 1 · Display and input

- **Scope.** Replace the test host with a small Blood shell over the seam and picture. Isolate reusable
  drawing, camera and command mapping from playdate.Api behind explicit services. Avoid importing the test
  disk or emulating an SDK in production. Propose opaque instance create/update/destroy exports, queued
  button edges, holds, look delta and monotonic time, and a redraw result. On redraw return a borrowed
  address, byte count and stride valid until the next call. No Swift ownership of Blood objects. Keep 30
  Hz update counts independent of display refresh while testing existing easing and repeat. Swift copies a
  complete presented frame before another update, owns UIKit, controls, accessibility and playback. Blood
  chooses commands, layout, words and cue intent. Resolve distributable font and metrics before relying on
  SDK art. Pause audio and clear held input on interruption.
- **Lanes.** Max and small replay title to movement, blocked step, reach, reading, menus, battle and
  return. Rotate mid-hold, cancel touches, change motion setting, background and resume. Compare command
  traces to Blood and Rust, save bytes around free looks and browsing, inspect transcript and sound
  events. Include pad disconnect if approved.
- **Done.** On both phones all actions are reachable without scrolling, clipping, duplicate input or an
  accessory. A step squares the view. No free look or page turn consumes a command. Reuse the same action,
  cancellation and free-look cases against web and cartridge, preserving their own presentation.

### 2 · Saves and interchange

- **Scope.** Add one serialized writer/reader in the app's private Application Support directory, using
  same-directory operations and the publication rules above. Keep the opaque Blood payload, legacy loads,
  manual Save and shared triggers. Finish or recover across lifecycle cuts. Distinguish genuine absence
  from protected files, capacity errors or failed reads. Surface errors without overwriting the last good
  journey.
- **Lanes.** Join `blood/play/check-saves.sh` as the third file implementation beside shim and cartridge.
  Exercise the actual iOS writer through injectable file operations against `playdate/recovery.h`
  schedules, both rename policies and all slot mirrors. Cut before each call including failures, halfway
  through writing and before return. Restart with fresh handles on the same disk, cut in recovery or a
  distinct retry, then recover and write again. Compare every slot at cuts and returns, including lengths,
  and independently serialize the loaded game to catch a false Continue. Run the model verifier unchanged.
  On Max and small also kill and relaunch against real simulator files at publication and repair
  boundaries. Preserve shortest failing histories. A missing app runner must fail the required iOS lane.
- **Done.** Each file implementation passes 241 Refuse and 143 Replace histories including 352 double
  cuts, exact mirrors, Continue and fresh retry. Separately extend `tests/interchange.test.js` to every
  directed pair of web Wasm, Blood cartridge and iOS, plus cyclic trips in both directions. Compare
  lengths and bytes after open/save and equal command prefixes to Rust, including large seeds, older
  inputs normalized by Blood and refusal preserving live state. Feed any minimized failure to both
  existing suites. Keep browser keys untouched.

### 3 · Parity and budgets

- **Scope.** Extend [four return steps](../../../playdate/fixtures/post-move/README.md). From seed 42
  checkpoint 35, replay ALRD/ALRU, ARD/ARU, ARRD/ARRU, ALD/ALU. Slash means save and fresh restart. Verify
  neighbors, both charged moves, return to (9,10), every prefix save and the checkpoint-11 legacy case.
  Capture the full country layer at the present boundary after figures on the last U before Save. Check
  the composed UI independently so a HUD cannot mask a failed comparison. Compare to `27.bin`, `33.bin`,
  `39.bin` and `45.bin` respectively, every byte including padding, unscaled and without overlays.
  Existing check.mjs takes the frame from Rust and checks cartridge saves. Add the actual iOS frame
  independently.
- **Lanes.** Max and small archive raw buffers, XOR counts and bounds, separate screenshots of scaled
  output and repeated release traces. Proposed iOS-only target pending approval is **16.67 ms p95 per
  changed frame at 60 Hz**, input dequeue through render, copy and submission. Warm one replay, then run
  five identical movement, turn and menu traces per lane. Report each p50/p95/max, missed refreshes, cold
  start and peak memory separately. Do not average away a failing lane.
- **Done.** Zero differing bits on all four views on each lane and no regressions on the existing 67
  browser rests. Each measured run meets the approved simulator target or returns for review. Preserve
  shared prefix and pixel diagnostics for Playdate and web. Keep platform timing series separate.

### 4 · Hardware only on Russell's call

- **Scope and lanes.** Freeze passing Max and small bundles first. Only when requested, build and sign a
  separate device slice, then repeat on Russell's physical 18 Pro Max. Keep device evidence alongside that
  exact revision. Check long-session heat and pacing, display shimmer, reach, touch latency, pad behavior,
  lock, storage protection, interruptions, silent mode and audio routes.
- **Done.** Pass parity, recovery and the approved device frame criterion on hardware. Russell signs off
  on feel and readability. Send reproducible interaction and lifecycle cases back to both other shells. No
  console work or budget revision implied.

## 4 · Open decisions for Russell

| Choice | Recommendation for trial | Cost to judge |
| --- | --- | --- |
| What replaces the crank? | Optional horizontal drag across the picture for relative yaw, retaining the release angle. Page by a deliberate swipe on reading surfaces. Keep discrete turns and paging fully sufficient. As in [Decision 19](../../../PLAN.md), looking and pages only. The existing cartridge demonstrates a behavior without closing that decision. | Must disambiguate taps, swipes, edge gestures and VoiceOver. Tune thresholds and Still behavior on glass. Test that release never confirms or moves. |
| How does a tall phone show the picture? | Preserve 400 × 240. Subtract safe areas and the control deck in physical pixels, then take the floor of the smaller of width/400 and height/240. Center on whole pixels with nearest sampling and letterbox in paper. Put controls below in portrait and beside in landscape. On the captured 1320-pixel width, 3× takes 1200 × 720 before insets. Recompute on rotation. If even 1× fails, revisit layout before cropping. | Empty space and jumps in scale, especially on the small phone. Text and touch targets need separate checks. The spike's centered image says nothing about usable deck space. |
| Touch, gamepad or both? | Both, with touch complete first. A handheld D-pad, A/B and explicit menu/book access feed the same Blood action mapping as a GameController adapter. Keep controls recoverable on disconnect. | More state to test for repeat, controller focus, remapping, simultaneous inputs and cancellation. Touch alone is cheaper if pad support is deferred. |

## 5 · Risks and limits of evidence

- **Proven here** is one simulator boot using native Darwin IR retargeted to the simulator. The screenshot
  dimensions, 3× example and any later simulator timing describe a model. The proposed 16.67 ms is a
  target with no measurement yet. A matching CPU name does not establish device linking, memory pressure,
  thermal stability, battery use, frame pacing or input-to-photon latency.
- **Portability risk.** Check a clean build for runtime dependencies and repeat initialization. Keep
  `Stage` and its 6,553,600-byte map buffer off the Swift stack. Guard the copy boundary and buffer
  lifetime. Verify floating-point output against all fixtures before optimizing. The SDK-derived font in
  `blood/play/art.mjs` needs a distribution decision or replacement. Reflow could affect every page.
- **Storage risk.** Process termination models lost volatile state. It cannot prove flash ordering. Check
  file protection, directory persistence, short writes, and interrupted background work separately. Do not
  assume a generic atomic-write helper follows the named-slot trace. Avoid parallel scenes writing one
  journey.
- **Decision 18 remains closed.** [Ledger](../../../perf/LEDGER.md#decision-18-closed--25-december-2026)
  records 20 of 22 met. Preserve the Playdate 20 ms frame limit and Wasm 65,536-byte journey heap limit
  and both accepted misses. Neither was remeasured here. No simulator result changes either verdict.

Every phase retains the full existing verification floor. Keep the public site unchanged, keep disclosure
checks and old saves intact, and never record over a failing reference.

## Assessment checks · 26 December

- Cargo locked suite passed (153). Release CLI seed 42 reached victory in 1,126 turns with 12 beats.
  Both matrices on 42, 7 and 1234 covered all five outcomes.
- Rebuilt Wasm matched. Node 24 with Chrome under the project prefix passed 256/256 serially,
  including 67 exact rest views. The parallel run timed out. All nine affected files also passed
  serially on an archive of 83a5a91 (108/108). Reviewed desktop and phone captures of all three pages
  in both themes. Overflow, console, theme persistence and reduced motion checks passed.
- Blood test, check, lint, core gate, both diffs, play and picture gates passed. Lint advised on a
  large Copy struct in the Playdate dependency. Picture A and B each matched 213 poses exactly.
  C passed 213 live and 98 sweep cases. Its separate comparison to frozen browser-eye staging counted
  210/213 identical. Existing single versus double precision eye checks and same-eye pixel checks
  passed unchanged.
- `verify-recovery.sh` passed with Dafny 4.11.0 (9 verified, zero errors) and `check-saves.sh`.
  Both existing file implementations passed all histories and mirrors. Four post-move frames were
  exact, 36 save prefixes agreed and all four interchange tests passed. These are existing-shell
  results. iOS has only the boot evidence above.
