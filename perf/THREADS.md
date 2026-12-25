# The thread measure

**Two ways of counting are in this file.** Phases 2, 8 and 9 were counted the old way, and their
tables are kept as they were written. A hook was every thread an answer touched, so one answer that
tied nine threads was nine. Every answer was a decision, even where all the ways of a fork did the
same. From phase 11 a hook is an answer that touches a thread, however many it touches, and a
decision is an answer at a fork whose ways differ. The tool prints both, so the old tables can still
be reproduced. Go to *Phase 11 measure* for the figures to judge by.

## Phase 2 measure (counted the old way)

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

### Ordinary routes (Phase 2)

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

### Heeding routes (Phase 2)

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

## Phase 8 measure (counted the old way)

Re-run after Phase 8 rework (zero new `@mark` hubs, zero Act I changes,
reworking existing Act II and Act III hubs, threads, and creatures).
For comparison with Phase 2, the mean of both routes by act:

- Hooks/100: `1.21, 0.41, 0.30` -> `1.21, 1.23, 1.78`
- Decisions/100: `4.05, 3.28, 3.33` -> `4.05, 4.15, 4.33`

### Ordinary routes (Phase 8)

15 runs, seeds [42, 7, 1234], heed false

| Stage | Turns | Opened | Turned | Tied | Hooks/100 | Decisions | Decisions/100 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Act I | 595.6 | 6.87 | 0.00 | 0.60 | 1.25 | 24.87 | 4.18 |
| Act II | 2916.6 | 20.67 | 8.73 | 7.27 | 1.26 | 123.20 | 4.22 |
| Act III | 767.1 | 1.20 | 3.13 | 9.40 | 1.79 | 33.27 | 4.34 |
| Heard 0 | 1125.4 | 11.33 | 1.07 | 1.00 | 1.19 | 48.87 | 4.34 |
| Heard 1 | 579.4 | 4.13 | 1.33 | 1.07 | 1.13 | 23.53 | 4.06 |
| Heard 2 | 550.7 | 4.00 | 0.80 | 1.40 | 1.13 | 21.93 | 3.98 |
| Heard 3 | 581.3 | 4.27 | 0.93 | 1.40 | 1.14 | 24.47 | 4.21 |
| Heard 4 | 1442.5 | 5.00 | 7.73 | 12.40 | 1.74 | 62.53 | 4.33 |

### Heeding routes (Phase 8)

15 runs, seeds [42, 7, 1234], heed true

| Stage | Turns | Opened | Turned | Tied | Hooks/100 | Decisions | Decisions/100 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Act I | 644.4 | 6.87 | 0.00 | 0.60 | 1.16 | 25.27 | 3.92 |
| Act II | 3070.7 | 20.73 | 8.73 | 7.27 | 1.20 | 124.87 | 4.07 |
| Act III | 779.1 | 1.20 | 3.13 | 9.40 | 1.76 | 33.67 | 4.32 |
| Heard 0 | 1194.8 | 11.33 | 1.07 | 1.00 | 1.12 | 48.87 | 4.09 |
| Heard 1 | 620.3 | 4.13 | 1.33 | 1.07 | 1.05 | 24.07 | 3.88 |
| Heard 2 | 594.1 | 4.07 | 0.80 | 1.40 | 1.05 | 23.60 | 3.97 |
| Heard 3 | 599.6 | 4.27 | 0.93 | 1.40 | 1.10 | 24.47 | 4.08 |
| Heard 4 | 1485.3 | 5.00 | 7.73 | 12.40 | 1.69 | 62.80 | 4.23 |

## Phase 9 measure (counted the old way)

Phase 9 added no thread and moved no answer. `--threads` and `--threads --heed` were byte-identical
to phase 8 (`ef6a890`), so the two phase 8 tables above are phase 9's as well. The review of the arc
ran them again at `5975068` and got all sixteen rows.

## Phase 11 measure

The review found that the rise in phase 8 came from the counting. Phase 11 mended the counter, and
then tied each thread where its finding is shown or cut it. No scene, tie or answer was added to
bring a figure back up. Per 100 turns, Act I / II / III:

| | Ordinary | Heeding |
|---|---|---|
| Hooks, old way, phases 8 and 9 | 1.25 / 1.26 / 1.79 | 1.16 / 1.20 / 1.76 |
| Hooks, old way, phase 11 | 1.25 / 0.86 / 0.51 | 1.16 / 0.82 / 0.50 |
| Hooks, new way, phases 8 and 9 | 1.25 / 0.97 / 0.70 | 1.16 / 0.93 / 0.69 |
| **Hooks, new way, phase 11** | **1.25 / 0.79 / 0.46** | **1.16 / 0.75 / 0.45** |
| Decisions, old way, phases 8, 9 and 11 | 4.18 / 4.22 / 4.34 | 3.92 / 4.07 / 4.32 |
| **Decisions, new way, phases 8, 9 and 11** | **4.18 / 3.30 / 3.28** | **3.92 / 3.18 / 3.29** |

**Hooks fall across the acts, and decisions fall from Act I to Act II and then hold.** DESIGN.md
asks that neither fall. It is not met. Whether this density is enough is for Russell to decide.

### Ordinary routes (Phase 11)

15 runs, seeds [42, 7, 1234], heed false

| Stage | Turns | Opening | Turning | Tying | Hooks | Hooks/100 | Decisions | Decisions/100 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Act I | 595.6 | 6.87 | 0.00 | 0.60 | 7.47 | 1.25 | 24.87 | 4.18 |
| Act II | 2916.6 | 14.33 | 4.80 | 6.00 | 23.07 | 0.79 | 96.13 | 3.30 |
| Act III | 767.1 | 0.40 | 0.40 | 3.13 | 3.53 | 0.46 | 25.20 | 3.28 |
| Heard 0 | 1125.4 | 9.73 | 0.73 | 1.00 | 11.27 | 1.00 | 43.73 | 3.89 |
| Heard 1 | 579.4 | 2.47 | 0.93 | 0.87 | 3.93 | 0.68 | 18.33 | 3.16 |
| Heard 2 | 550.7 | 2.67 | 0.47 | 1.27 | 4.13 | 0.75 | 16.87 | 3.06 |
| Heard 3 | 581.3 | 3.13 | 0.47 | 1.33 | 4.67 | 0.80 | 19.27 | 3.31 |
| Heard 4 | 1442.5 | 3.60 | 2.60 | 5.27 | 10.07 | 0.70 | 48.00 | 3.33 |

Counted the old way:

| Stage | Hooks/100 | Decisions/100 |
|---|---:|---:|
| Act I | 1.25 | 4.18 |
| Act II | 0.86 | 4.22 |
| Act III | 0.51 | 4.34 |
| Heard 0 | 1.02 | 4.34 |
| Heard 1 | 0.74 | 4.06 |
| Heard 2 | 0.80 | 3.98 |
| Heard 3 | 0.85 | 4.21 |
| Heard 4 | 0.80 | 4.33 |

### Heeding routes (Phase 11)

15 runs, seeds [42, 7, 1234], heed true

| Stage | Turns | Opening | Turning | Tying | Hooks | Hooks/100 | Decisions | Decisions/100 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Act I | 644.4 | 6.87 | 0.00 | 0.60 | 7.47 | 1.16 | 25.27 | 3.92 |
| Act II | 3070.7 | 14.40 | 4.80 | 6.00 | 23.13 | 0.75 | 97.73 | 3.18 |
| Act III | 779.1 | 0.40 | 0.40 | 3.13 | 3.53 | 0.45 | 25.60 | 3.29 |
| Heard 0 | 1194.8 | 9.73 | 0.73 | 1.00 | 11.27 | 0.94 | 43.73 | 3.66 |
| Heard 1 | 620.3 | 2.47 | 0.93 | 0.87 | 3.93 | 0.63 | 18.87 | 3.04 |
| Heard 2 | 594.1 | 2.73 | 0.47 | 1.27 | 4.20 | 0.71 | 18.47 | 3.11 |
| Heard 3 | 599.6 | 3.13 | 0.47 | 1.33 | 4.67 | 0.78 | 19.27 | 3.21 |
| Heard 4 | 1485.3 | 3.60 | 2.60 | 5.27 | 10.07 | 0.68 | 48.27 | 3.25 |

Counted the old way:

| Stage | Hooks/100 | Decisions/100 |
|---|---:|---:|
| Act I | 1.16 | 3.92 |
| Act II | 0.82 | 4.07 |
| Act III | 0.50 | 4.32 |
| Heard 0 | 0.96 | 4.09 |
| Heard 1 | 0.69 | 3.88 |
| Heard 2 | 0.75 | 3.97 |
| Heard 3 | 0.82 | 4.08 |
| Heard 4 | 0.78 | 4.23 |

### Phase 9's graph, counted the new way

Ordinary:

| Stage | Turns | Opening | Turning | Tying | Hooks | Hooks/100 | Decisions | Decisions/100 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Act I | 595.6 | 6.87 | 0.00 | 0.60 | 7.47 | 1.25 | 24.87 | 4.18 |
| Act II | 2916.6 | 20.67 | 6.40 | 7.13 | 28.40 | 0.97 | 96.13 | 3.30 |
| Act III | 767.1 | 1.20 | 1.53 | 4.87 | 5.40 | 0.70 | 25.20 | 3.28 |
| Heard 0 | 1125.4 | 11.33 | 0.80 | 1.00 | 12.60 | 1.12 | 43.73 | 3.89 |
| Heard 1 | 579.4 | 4.13 | 1.13 | 1.07 | 5.20 | 0.90 | 18.33 | 3.16 |
| Heard 2 | 550.7 | 4.00 | 0.67 | 1.40 | 5.33 | 0.97 | 16.87 | 3.06 |
| Heard 3 | 581.3 | 4.27 | 0.87 | 1.40 | 5.73 | 0.99 | 19.27 | 3.31 |
| Heard 4 | 1442.5 | 5.00 | 4.47 | 7.73 | 12.40 | 0.86 | 48.00 | 3.33 |

Heeding:

| Stage | Turns | Opening | Turning | Tying | Hooks | Hooks/100 | Decisions | Decisions/100 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Act I | 644.4 | 6.87 | 0.00 | 0.60 | 7.47 | 1.16 | 25.27 | 3.92 |
| Act II | 3070.7 | 20.73 | 6.40 | 7.13 | 28.47 | 0.93 | 97.73 | 3.18 |
| Act III | 779.1 | 1.20 | 1.53 | 4.87 | 5.40 | 0.69 | 25.60 | 3.29 |
| Heard 0 | 1194.8 | 11.33 | 0.80 | 1.00 | 12.60 | 1.05 | 43.73 | 3.66 |
| Heard 1 | 620.3 | 4.13 | 1.13 | 1.07 | 5.20 | 0.84 | 18.87 | 3.04 |
| Heard 2 | 594.1 | 4.07 | 0.67 | 1.40 | 5.40 | 0.91 | 18.47 | 3.11 |
| Heard 3 | 599.6 | 4.27 | 0.87 | 1.40 | 5.73 | 0.96 | 19.27 | 3.21 |
| Heard 4 | 1485.3 | 5.00 | 4.47 | 7.73 | 12.40 | 0.83 | 48.27 | 3.25 |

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
| `chorus_parley` | `bell_answer` for the bell |
| `baiulus_strap` | `waking` |
| `libra_scale` | `bloom_due` |
| `mentor_lesson` | `mentor_leave` |

The weather is answered at `cervus_glass`, which every deal holds, and `iron_rain` can turn it.
When the deal omits `grus_wing`, the star's other answer is at `custos_parley`. The graph proof takes
each opening separately in Grown, Stone, Deep, Sky order with return visits.
It checks the existence of a route for each question. A single journey can
still pass an answer by or spend it on something else.
