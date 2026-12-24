# Phase 2 measure

Run `target/release/strata-cli --threads` and repeat with `--heed`.
The default seeds are 42, 7 and 1234. Each gets the five deliberate profiles.
The random player remains in the ending matrices only.

Each command belongs to the act and chime count just before it. Turns use the
game clock. A decision is an answer added to the run, including one later
unpicked. A hook is the opening, first turn or tying of one question, counted
when the answer is taken. Unpicking can undo the result in the save without
erasing the activity from the route. Counts are means per run. Rates divide
the total events by the total turns, in hundreds. The two sets of rows are
different divisions of the same journeys.

The design survey counted flags. These tables count authored questions.
For comparison with later phases, the mean of the two hook rates by act is
1.21, 0.41 and 0.30 to two places.

## Ordinary routes

15 runs, seeds [42, 7, 1234], heed false

| Stage | Turns | Opened | Turned | Tied | Hooks/100 | Decisions | Decisions/100 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Act I | 595.5 | 6.87 | 0.00 | 0.60 | 1.25 | 24.87 | 4.18 |
| Act II | 2877.5 | 6.00 | 0.87 | 5.13 | 0.42 | 95.80 | 3.33 |
| Act III | 756.5 | 0.40 | 0.00 | 1.87 | 0.30 | 25.20 | 3.33 |
| Heard 0 | 1118.5 | 8.40 | 0.27 | 1.00 | 0.86 | 43.80 | 3.92 |
| Heard 1 | 572.2 | 1.13 | 0.20 | 0.87 | 0.38 | 18.33 | 3.20 |
| Heard 2 | 542.8 | 1.47 | 0.07 | 1.27 | 0.52 | 16.87 | 3.11 |
| Heard 3 | 572.4 | 1.87 | 0.13 | 1.33 | 0.58 | 19.13 | 3.34 |
| Heard 4 | 1423.7 | 0.40 | 0.20 | 3.13 | 0.26 | 47.73 | 3.35 |

## Heeding routes

15 runs, seeds [42, 7, 1234], heed true

| Stage | Turns | Opened | Turned | Tied | Hooks/100 | Decisions | Decisions/100 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Act I | 644.3 | 6.87 | 0.00 | 0.60 | 1.16 | 25.27 | 3.92 |
| Act II | 3030.0 | 6.00 | 0.87 | 5.13 | 0.40 | 97.67 | 3.22 |
| Act III | 768.5 | 0.40 | 0.00 | 1.87 | 0.29 | 25.60 | 3.33 |
| Heard 0 | 1187.6 | 8.40 | 0.27 | 1.00 | 0.81 | 43.80 | 3.69 |
| Heard 1 | 612.9 | 1.13 | 0.20 | 0.87 | 0.36 | 18.87 | 3.08 |
| Heard 2 | 585.7 | 1.47 | 0.07 | 1.27 | 0.48 | 18.47 | 3.15 |
| Heard 3 | 590.2 | 1.87 | 0.13 | 1.33 | 0.56 | 19.27 | 3.26 |
| Heard 4 | 1466.5 | 0.40 | 0.20 | 3.13 | 0.25 | 48.13 | 3.28 |

## Crossings with requirements

```text
doorstep -> doorstep_pier  Silentium
doorstep_pier -> shallows  door_journal
quiet_rim -> shallows  mola_awake
shallows -> grown  Vigilia + threshold_crossed
shallows -> stone  Sonus + threshold_crossed
shallows -> deep  Somnus + threshold_crossed
shallows -> sky  Gravitas + threshold_crossed
sky -> quiet_rim  Silentium + threshold_crossed + excubitor_open (four chimes and the traded key)
```

## Keepers who can be passed early

An earlier conversation stays spent. The question can still turn up and
be answered elsewhere, without adding a choice or repeating a reward.

| Earlier hub | Later opportunity |
|---|---|
| `radix_parley` | `verdict` for the vote and `cetus_parley` for the draught |
| `chorus_parley` | `bell_answer` for the bell and `her_eye` for the quarry |
| `baiulus_strap` | `waking` |
| `libra_scale` | `bloom_due` |
| `mentor_lesson` | `mentor_leave` |

When the deal omits `iron_rain` or `grus_wing`, the other answers are
at `cervus_glass` and `custos_parley` respectively. The graph proof takes
each opening separately in Grown, Stone, Deep, Sky order with return visits.
It checks the existence of a route for each question. A single journey can
still pass an answer by or spend it on something else.
