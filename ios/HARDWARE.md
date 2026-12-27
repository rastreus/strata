# Physical iPhone checklist · pending Russell’s call

Keep this phase closed until Russell asks for a run with his phone. All current
build scripts target simulators. A device build and signing setup remain work
for that phase.

## Before install

- [ ] Freeze a clean revision and both passing simulator attempts, including raw
  frames, timing series and save verification. Record hardware model, OS build,
  Xcode, power mode, brightness, starting battery and thermal state separately.
  Keep device evidence private under ignored target/ios, separate from simulator runs.
- [ ] With Russell, back up the phone app data and copy the existing Playdate save
  directory while the game is closed. Keep a read-only original and verify a second
  copy byte for byte. Preserve every slot. Never test against the live directory.
- [ ] Make a separate arm64 iphoneos build with matching SDK, deployment target,
  device Blood objects, app ID, team and provisioning. Inspect linked platform,
  signing and imports. Pair the intended phone, enable developer mode if needed,
  install locally from Xcode and launch disconnected. Check portrait, safe areas,
  audio and controls after a cold start. No distribution.

## Play and display

- [ ] Repeat the four return steps and all prefix and recovery checks in a test
  container. Compare unscaled country bytes before overlays. Check physical
  screenshot pixels, margins and HUD separately at the actual display size.
- [ ] Compare horizontal drags with the crank. Try short and long drags, release
  between headings, reverse, reach and take a step. Confirm only a step squares
  the view and no drag or page swipe spends a turn or confirms. Try both hands,
  edges, interruption mid-hold, Still, Reduce Motion, discrete controls and VoiceOver.
- [ ] Read HUD, dialogue, native collection, search, detail and Settings indoors,
  outside in shade and in direct daylight. Check thin strokes, glare, shimmer
  in motion, text size, reach, haptics and return to the unchanged game.
- [ ] Lock, background, force quit and relaunch around saves. Exercise first unlock
  and protected files, silent mode, audio route changes and incoming interruptions.
  Check paused input and sound. Try pad disconnect if supported.
- [ ] Repeat the Release trace warm-up and five runs on device, cold and after
  sustained play. Record each p50, p95, maximum, missed refreshes, peak memory,
  heat and battery change. Judge the proposed 16.67 ms p95 separately per run.
  Record touch latency separately. Obtain Russell’s readability and feel verdicts.

## Around the game

- [ ] Place the widget on the Home and Lock Screens and leave the phone in StandBy, by day and in
  its red night view. Check the companion is legible and that a locked phone set to hide widget
  content does. Ask Siri each of the three phrases and find them in the Shortcuts app.

## Interchange using copies

- [ ] Recover the copied Playdate slots through the normal reader. Keep the
  published journey opaque. Compare Continue and immediate Save against a separate
  cartridge round trip, including length and bytes after legacy normalization.
- [ ] Move copies only through the isolated device app container with the app closed.
  Continue, look, browse and save. Compare bytes before and after free actions.
  Play the same short charged inputs on both copies and compare each saved prefix.
- [ ] Open the phone result in an isolated Playdate test install, save again and
  return to iPhone. Check exact bytes and next command in both directions. Preserve
  the shortest discrepancy locally. Verify originals unchanged and remove only
  test copies with Russell’s agreement. No personal saves or screenshots in Git.
