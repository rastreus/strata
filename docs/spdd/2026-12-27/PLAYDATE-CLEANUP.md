# One Strata on the Playdate · 27 December 2026

Russell saw two sideloaded copies and asked for one, once the [BloodKit port](BLOODKIT-PORT.md) was in.
The port is done: its record says so, and job 694 exited 0 at `dd931b7`. The console is PDU1-Y011515,
Playdate OS 3.1.2, reached over USB serial and data disk with `playdate/device.py`, as in phase 28.

## What was there

| In `/Games` | Launcher name, bundle | Built | `pdex.bin` |
| --- | --- | --- | --- |
| `Strata.pdx` | Strata Blood, `com.rastreus.strata.blood`, 0.23 (23) | 26 December, 16:23 | 636,421 B, `e14fdc0ca3d7814c9feffb10f5a6f76409d6ef21290555669608662af7656469` |
| `StrataRehearsal.pdx` | Strata Rehearsal, `com.rastreus.strata.rehearsal`, 0.23 (23) | 25 December, 08:34 | 653,464 B, `8d265442752165d9f2fba076bea118116472613f6413d17ace06fc35bc463bbe` |

No other `pdxinfo` under `/Games` names Strata. Build times are the `buildtime` in each `pdxinfo`, in Pacific time.
Both have the same picture in the launcher. The Rust game went in phase 28.

## Which is current

`Strata.pdx`. Its sum is the one `PLAN.md` gives for the phase 28 sideload from `de716b7`.

It is not the same file as a build of `dd931b7`, which is 644,740 B, `1b2e5b4a…`. The difference is the compiler.
`de716b7` built again with Blood 0.0.25 gives that same `1b2e5b4a…`, byte for byte, and the other
files but `pdxinfo`, which holds the build time, match what is installed. So the game has not changed since
the sideload, and nothing new was put on the console.

`StrataRehearsal.pdx` is the shell played by itself, for a test. It was left there on 25 December for a run
that never came. It had the game's own files, a recorded `journey.bin` and no save.

## What was done

1. Both games, both save directories and the crash log were copied to
   `~/Playdate-Backups/2026-12-27-PDU1-Y011515-1252/`, compared with the console and summed in `SHA256SUMS`.
2. `StrataRehearsal.pdx` and its `._` file were removed. Nothing else was.
3. `pdutil` ran `/Games/Strata.pdx`. The title came up, and Continue opened the saved battle. The captures are in
   the backup's `shots`.
4. Mounted again, `/Games` had one Strata. Its `pdex.bin` and `pdxinfo`, both saves and the crash log had the sums they had before.

## What to know next

- The rehearsal on the console is still owed from phase 23. `python3 blood/play/console.py rehearse` puts the
  cartridge there, runs it and takes it away. `play` alone no longer finds one.
- `console.py install` would make two again: it writes `StrataPlay.pdx` beside `Strata.pdx`, and both are now
  `com.rastreus.strata.blood`. It was not changed here.
- `/Data/com.rastreus.strata`, the old Rust game's save, is still there. No installed game reads it.
