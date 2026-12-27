# Strata on iPhone

A Swift app around the Blood game, for the simulator. `project.yml` makes the Xcode project
(`xcodegen generate` here after a change to it). `library.sh` builds the shared Blood shell with
`Blood/phone.blood` as its entry. Swift draws the frame it is given and passes touches on.

| Lane | What it does |
| --- | --- |
| `bash ios/check.sh [max\|small]` | Display and touch, on the 18 Pro Max and the 17 |
| `bash ios/saves.sh` | Every interruption history on the phone's own save code, no screen |
| `bash ios/saves-app.sh [max\|small]` | Saves in the app by touch, held to the other shells byte for byte |

`blood/play/check-saves.sh` runs the second and then the interchange tests, which need its host.
All of it is simulator evidence. Attempts stay under `target/ios`.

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
