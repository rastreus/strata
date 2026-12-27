# Strata on iPhone

A Swift app around the Blood game, for the simulator. `project.yml` makes the Xcode project
(`xcodegen generate` here after a change to it). `library.sh` builds the shared Blood shell with
`Blood/phone.blood` as its entry, and the game surface over [BloodKit](https://github.com/rastreus/bloodkit).
Swift gives the surface each frame and passes touches on.

| Lane | What it does |
| --- | --- |
| `bash ios/check.sh [max\|small]` | Display, touch and native surfaces on the 18 Pro Max and the 17 |
| `bash ios/saves.sh` | Every interruption history on the phone's own save code, no screen |
| `bash ios/saves-app.sh [max\|small]` | Saves in the app by touch, held to the other shells byte for byte |
| `bash ios/platform.sh [max\|small]` | Snapshot, companion, intents and the Clip, after a sweep |
| `bash ios/surfaces.sh [max\|small]` | The widget on the Home and Lock Screens, and Spotlight |

`blood/play/check-saves.sh` runs the second and then the interchange tests, which need its host.
All of it is simulator evidence. Attempts stay under `target/ios`.

## The game surface

The picture of the game is BloodKit's from the bytes of a finished frame to the display.

| Part | Work |
| --- | --- |
| `Blood/phone.blood`, `App/Bridge.m` | Make the frame, 400 by 240 with one bit to the pixel. BloodKit has no part in it. |
| `Surface/surface.blood` | The only source over BloodKit. Five calls on its `Picture`. |
| `App/Surface.swift` | The view that owns the Metal layer. Says how large it is and shows the last frame again when the view is new or back on the screen. |
| `App/Strata.swift`, `App/Session.swift` | Its place, shadow, gestures and words, and the clock that asks for a frame |

Everything else on the screen is SwiftUI, and so are the widget, the intents and the Clip. Keep it so.

`Surface/package.blood` pins a BloodKit commit and `package.lock` its content. To move to another,
change `rev`, run `blood pkg lock` in `ios/Surface`, commit both and run the sweep. Blood takes
the commit from GitHub. For one that is not there yet, name a clone when you build. The hash has to
match either way.

```sh
export BLOODKIT="$HOME/Developer/GitHub/bloodkit"
bash ios/check.sh
```

`blood pkg lock` needs the clone too. Lock with its `file://` URL in the manifest, then put the
GitHub URL back in both files. The content and its hash do not change with the URL.

A build of `Surface` is a library beside the game's, with its own copy of Blood's runtime under
other names. The [port's record](../docs/spdd/2026-12-27/BLOODKIT-PORT.md) has the reasons and the timings.

## Native surfaces

The book button and the paused menu open the same SwiftUI Bestiary. The title has no active
journey until Begin or Continue. Begin already has one sighting. The list and search use only
the current journey’s seen entries, including their befriended status. The shared in-world book
and dialogue still belong to Blood.

Opening the sheet stops the display clock and clears pending input. `phone_cards` copies a
snapshot from `Session.discoveries` into caller storage. The portraits use the same bundled
ink planes as the game. `Session.discovery_count` supplies the change signal for feedback.
Selection and page feedback follow the displayed cursor, section and leaf. Haptics, Still and
Sound are local preferences. Only hardware can establish how the feedback feels.

The touch lane keeps the original 17 captures and checks the pixel grid. In the same run,
look under `frames/` for 18 (empty), 19 (first sighting), 20 (detail), 21 (unseen number),
22 (matching number), 23 (later collection) and 24 (paused menu). Capture 02 shows Settings.
The lane compares the world’s command count, position, heading and page on return from
browsing during dialogue and battle. Keep captures local under `target/ios`.

## Display and touch

`check.sh` with no phone runs both side by side, about three minutes. It plays three tests, and
leaves `presentation` in the attempt with the scale, the margins, every control’s frame and the
steps each hold was heard as.

- `testHolds` measures the one upright screen: the largest whole scale, the picture centered, every
  control 44 points or more, apart from the others, and clear of the island and the home indicator.
  The phone is then laid on its side and nothing may move. A button is held, dragged off with the
  finger still down, and taken away by another app coming to the front. The last needs `check.sh`,
  which sees `INTERRUPT` in the log and opens the simulator’s Settings.
- `testJourney` is the play from the title to a battle and back, and the native sheets over it. The
  picture may not move under any of them, or under a keyboard.
- `testTrace` takes steps with looks, pages, taps, the native book and the menu between them, then
  saves. `trace.mjs` gives the steps alone to the web, the cartridge and the Rust Playdate shell.
  All four saves are the same to the byte, or something free was told to the game.

Captures 25 to 28 are the shore, the phone on its side, the return from the interruption and the
end of the trace.

## Saves

The protocol is `blood/play/store.blood`, unchanged and shared with the Playdate: the same three names
in the same order of calls. `App/Storage.c` is the disk under it, as `blood/play/host.c` is on the Mac.
The files are in the app's Application Support, under `Journey`. The contract is
[SAVE-RECOVERY-MODEL.md](../docs/spdd/2026-12-26/SAVE-RECOVERY-MODEL.md), and Storage.c makes up what
iOS does not give it:

| The contract takes for granted | On iOS | Storage.c |
| --- | --- | --- |
| Completed calls persist in order | A rename can outlive the bytes under it | A barrier before a scratch file is closed, a full flush after each change of a name |
| A failed probe means absence | Protected and failing files have errors of their own | Only "no such file" is absence. After any other error nothing is changed until the journey has been read |
| Repair fills an empty name | `rename` writes over a file | The repair is an exclusive rename |
| One writer | One scene, main thread | The same |

iOS renames over a file, so the app takes the Replace path. The lanes run Refuse as well, by exclusive
renames.

A journey is put away by Save on the paused title, by the game at its own moments, and when the app goes
to the background, since iOS may end it after that without a word. If a journey is there and cannot be
read, the title offers Continue and not Begin.

Debug builds take `-fresh`, `-seed N` (with `-replay`), `-refuse` and `-cut W7`, which ends the app
before the seventh call after a save opens its scratch file. Release builds have none of them.

## Release parity and frame budget

Run `bash ios/parity.sh [max|small]` with the same simulator and tool prerequisites
as the touch and save lanes. Keep the phones and shared build outputs exclusive
during the run. The dedicated `com.rastreus.strata.probe` container is scratch.
Only this simulator Release build defines STRATA_PROBE.

The [return-step oracle](../playdate/fixtures/post-move/README.md) drives the app
in a fresh process for every prefix. After Continue it finishes the map load before
dequeueing buttons. Still makes each look one update. Each leg must charge one
command. The same 36 save checks include the legacy input, all four neighbors and
returns, and exact equality to Wasm, Rust and the cartridge. The first leg’s
verified bytes feed the restart.

- On the final U, the armed graphics write must supply a fresh full country
  including figures, before any HUD drawing. All 12,480 bytes, including padding,
  are compared with the four pinned files. Inspect the numbered .bin and .xor.json
  files and, on failure, failures.json sorted by shortest checkpoint prefix.
- Before Save, the app also copies back the bytes in the buffer that the GPU reads
  (.composed), and stops if the GPU could not finish a frame. The
  portrait stays frozen for a simulator PNG. Check the HUD rule, unobscured
  country, every visible 3× pixel against that composition, and dark margins at
  the two independently measured touch-lane rectangles. The native sheets and
  paused menu have separate touch captures. No screenshot serves as a core oracle.
- A separate launch runs with motion, sound and feedback enabled. The display
  link drives normal 30 Hz ticks. Each trace repeats four times a right turn,
  four idle updates, a left turn, four idle updates, back, forward, book and
  return. One warm trace precedes five measured traces. Verify the button stream,
  changing frames, positions, book state and command counts. Measure from input
  dequeue through Blood update, rendering, copy, the wait for a drawable, encoding
  and the commit to Metal. This excludes the GPU’s own work, compositing, scanout
  and touch latency. Before BloodKit it ended when a CGImage was given to SwiftUI.
- Keep trace.tsv and summary.json. The report uses the existing Playdate
  profiler’s statistics function on phone samples only. Test nearest-rank p95
  independently for each replay. The proposed 16.67 ms allows half a game tick
  for other work. Missed refreshes estimate display-link gaps in nominal refresh
  intervals. Cold launch includes simctl startup through the first loaded country
  and file polling. Peak resident bytes cover the whole profile process.

## Sweep evidence

Run `bash ios/sweep.sh` to run touch, app saves and parity serially on Max and
then small. Use a clean checkout. Under `target/ios/<revision>/sweeps/` the plan,
revision, tree status, timestamped progress and individual logs survive a stop.
Each command also creates its own attempt at
`target/ios/<revision>/<phase>/<lane>/<run>/` with command trace, destination,
build products, logs, status and applicable result bundles and captures.
The first path printed by a lane identifies the attempt. A failed exit tries
to salvage attachments and the current screen. A hard kill can leave an incomplete
bundle or just a start record. Keep these attempts and rerun into a new directory.
Never publish this evidence or copy it over references.

## Around the game

Use the **Platform** scheme for the complete simulator app, including Companion and StrataClip.
It shares the Phone template and simulator bundle ID with Strata. The original Strata scheme
stays a single executable because the parity build overrides the bundle identifier of every
target. The Clip scheme supplies a local example URL. See
[Phase 5](../docs/spdd/2026-12-26/IOS-PLAN.md#phase-5--around-the-game) for disclosure and the
remaining store and domain work.

Run `bash ios/platform.sh [max|small]` after the sweep. It uses the sweep’s late journey by
Continue to change and restore a companion without advancing play. For a simulator without that
journey use `VISIT=0 bash ios/platform.sh` to omit only that check. The opening check begins
a simulator journey. Keep these lanes on the test phones. The Debug proof flag is confined to
the Platform scheme. The lane writes under the same revision and attempt hierarchy as the sweep.

- Install and launch the built Clip separately with the local scheme URL in `_XCAppClipURL`.
  The simulator Debug path parses this input directly because simctl launch supplies no web
  activity. A web activity uses the same parser. Compare all 16,384 source pixels at their centers
  on the plate in `card-1.png`. Check for no plate on `card-65.png`.
- Check the opening publication against the actual first sighting, three truncated copies,
  discovered and hidden intent lookups, both navigation requests and the news answer. Inspect
  `bestiary.png` after the card intent. The lane exercises intent implementations directly.
- The nine widget captures use SwiftUI ImageRenderer in the simulator with the extension’s view
  and provider logic. Widths 158, 338 and 160 correspond to Home small, Home medium and Lock
  Screen rectangular. `opening` uses the group. `noon` and `later` use an isolated distant-glass
  fixture three hours apart. Four entries alternate the pose over nine hours with the world
  unchanged. WidgetKit decides when to refresh after the last entry.

Run `bash ios/surfaces.sh [max|small]` for the surfaces themselves. It makes a simulator of its own,
since widgets outlive the app that brought them, gives it the web’s late journey, and deletes it
after. The two phones can run side by side.

- `home`, `home-clear` and `home-tinted` are the built extension on the Home Screen, small and
  medium. Clear and Tinted keep only the opacity of a view, so the lane measures the ink left in the
  middle of the medium plate. A plate that lost its drawing measures zero. A tap opens the card.
- `lock` is the rectangular widget placed in the Lock Screen editor.
- `spotlight` finds a creature the journey has met. `spotlight-unmet` finds nothing for one it has
  not. A new simulator’s index can take most of a minute.

Siri by voice, the Shortcuts app’s own listing, StandBy and a real Clip link are not exercised.

Run the [physical checklist](HARDWARE.md) only on Russell’s call.
