# Strata on PDU1-Y011515 · 27 December 2026

Built `b10e490` with Blood 0.0.25 and `sh blood/play/build.sh cartridge device`.
The executable differed from [the phase 28 copy](PLAYDATE-CLEANUP.md).

| `pdex.bin` | Bytes | SHA-256 |
| --- | ---: | --- |
| Before | 636,421 | `e14fdc0ca3d7814c9feffb10f5a6f76409d6ef21290555669608662af7656469` |
| Build and installed readback | 644,740 | `1b2e5b4ae380fa6a4e2f0c2b123652ca996fb3eb5005e29c418246b2b790e659` |

Before writing, I copied Strata, both Strata save directories and the crash log to
`~/Playdate-Backups/2026-12-27-PDU1-Y011515-1544/` and verified all 22 files.
Over USB data disk I replaced only `pdex.bin` and `pdxinfo` in `/Games/Strata.pdx`.
The bundle ID stayed `com.rastreus.strata.blood`.

On Playdate OS 3.1.2, `pdutil run` reached the title and Continue reopened Russell’s
Hippocampus Fern battle. Both captures in the backup’s `shots/` matched the earlier
captures pixel for pixel. After remounting, all 19 game files matched the build,
both journeys and the crash log were byte-identical to the backup, and the only
Strata under `/Games` was `Strata.pdx`.
