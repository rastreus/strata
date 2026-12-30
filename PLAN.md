# The unknown, in phases

How the game gets to the law under *The unknown* in [DESIGN.md](DESIGN.md). Phases 1 through 9 are
built, phase 10 reviewed them, and phase 11 mended what the review found. What remains is
Russell's word on the later acts' density, and then the three fresh players below. Each phase is one job, leaves the game whole, and can ship alone.
Russell's decisions are at the end, and each phase names the ones it waits for. He took all
sixteen as recommended on 2026-12-24.

This file follows DESIGN.md's rule. It names hubs and characters where a job needs them
and never says what a question means.

## Where the game stands

Read from the code and measured on 2026-12-24, at `f568180`.

- **The pieces are there. The Journal does not hold them.** The graph has 139 hubs and 77
  flags. Every flag is set somewhere and read somewhere else, so nearly every oddity
  already pays off. Nothing tells the player that a question is open.
- **A run leaves 4 to 12 flags unread,** and carries 9 to 14 at once at its fullest.
- **Mystery and activity fall as the game goes on.** This is the reverse of the direction. Averages over
  the five pilot profiles on seeds 42, 7 and 1234:

  | | Act I | Act II | Act III |
  |---|---|---|---|
  | Turns | 596 | 2877 | 756 |
  | Flags opened | 7.6 | 8.5 | 0.4 |
  | Flags first read | 0.6 | 5.9 | 2.7 |
  | Opened or read, per 100 turns | 1.37 | 0.50 | 0.41 |
  | Decisions, per 100 turns | 4.17 | 3.33 | 3.33 |

  A flag stands in for a thread here. Phase 2 replaces it with the real thing.
- **Answers come early.** The Roundel names the sleeper and the four notes at beat 2.
  Nautilus says why at beat 4. A beat's summary shows as soon as the beat opens.
- **Standing is earned at 14 answers and read by none.**
- **Some oddities cannot be resolved in some seeds.** `glass_weather` can appear without
  `iron_rain`, and `star_gap` without `grus_wing`, in about a quarter and a fifth of all seeds.
- **The ear outruns the eye.** L reads out everything on the map at any distance, with the
  name of every place behind a gate and the title of every mark. The picture shows a sigil and
  a stack of stones.
- **The map is already right.** Places and roads appear only when walked. It needs no fix.

## What every phase protects

A phase is not done until all of these hold.

- **The route is determined.** The same seed and the same inputs give the same journey.
  Anything new that varies comes from `mix(seed, name)`, never from `state.rng`.
- **The seed is received, never an input.** It is shown with the ending. No thread, hint or
  Journal line mentions it, and no page asks for one.
- **The boat says its ten lines and no more.** On the Doorstep, one concept at a time, by
  doing. The question the Journal keeps from the crossing is one Portitor already leaves.
- **The public pages keep quiet.** `country/`, `README.md`, `llms.txt` and `llms-full.txt`
  say nothing of threads or fog, not even that they exist. The word list in
  `tests/site.test.js` grows with each phase that adds a word worth guarding.
- **The spine holds.** Seed 42 wins in 1,126 turns and 12 beats. Both matrices reach all
  five endings. No gate counts a thread.
- **Old saves open.** New fields have serde defaults, threads are worked out from what a save
  already holds, and storage keys stay as they are.
- **The world stays where it was planted.** A new mark is always present and goes in a
  graph file read after `roads.graph`. A new `sometimes` mark re-deals its map for
  every seed, so there are none.
- **The endings keep their balance.** `supply()` weighs every tallied answer in the graph. A
  new answer carries no tally unless the job means it to and shows the matrices.
- **The picture is untouched.** All 67 rest views, every one of the country, stay pixel-exact.
  Text fits the box: 215 characters a line, 56 an answer, 44 a title.
- **The usual finish.** AGENTS.md's, whole. A new pin is recorded with its reason and
  Russell's word. It is never quietly changed to match.

## The phases

### 1. The fog, closed at its edges

The shell stops saying what the picture does not. Web only. Waits for decisions 1 and 2.

- L and the live words tell what the eye could see from here, using the lens's own reach.
  A gate not yet walked is a gate with its sigil. A mark not yet stood on is a stack of stones.
- The rail, its label, the live words and `strata_state` stop saying "of 12" before Act III.
- The Paths section is absent until there is a path.

**Done when** nothing in the page or the live words names a place, a mark or a number the
picture does not; a new test holds eye and ear to one list, from the same tiles in the same
countries; and a run can still be played to victory by ear alone.

**Risks.** This narrows an accessibility aid. "The map can be walked by ear" in
`tests/strata-hud.test.js` asks for completeness today and has to be rewritten on purpose, to
ask for equality. Looking is free and turns the head, so the ear must hear all the way
round, as the eye can.

**Protects most:** public secrecy, one screen.

**Built 2026-12-24.** What the job settled, beyond the lines above:

- The picture is the judge of what is in sight, trees and walls and creatures in the way
  included, and not distance alone.
- The bar named the place behind any open gate two steps off. It was the picture itself telling, so it now
  names only a way that has been walked, and the ear with it.
- With the far gates gone from L, a listener had lost what the eye follows to them. L now tells
  which way the pale track runs, and a creature's mark that it has more to say.
- A mark is a stack of stones to the ear always. Its title is the picture's own word, on the step
  that finds it.
- Both files for agents gave the number of beats. They no longer do.
- The walk did not change, nor any of the 67 rest views. The bar and the Journal lie outside them.

### 2. Threads in the engine, and the measure

The bookkeeping, with nothing to see. Waits for nothing.

- A `thread` entry in the graph files: an id, the question, the answers that open it, turn it and tie it,
  and the line kept when it is tied. Parsed and checked like the rest.
- A thread's state is worked out from `run.decisions` and `run.closed`. Nothing new is saved.
- A thread opens only if its seed can tie it. Where the closer may be absent, give a second
  one to somebody always present. `glass_weather` and `star_gap` come first.
- `strata-cli --threads` prints the table above for real: opened, turned and tied by act and by
  chimes heard, decisions per 100 turns, and the kinds of thing each crossing asks for.

**Done when** the existing oddities worth a question have one; a test proves every thread can
be tied in every seed that opens it, over 10,000 seeds, and in some order of the four roads;
the table is checked in as the baseline; and saves made before the job load with their
threads.

**Risks.** Not all 77 flags deserve a question; aim for the couple of dozen that make someone wonder.
Some closers can be passed too soon, before their keeper is met (`radix_parley`,
`chorus_parley`, `baiulus_strap`, `libra_scale`, `mentor_lesson`). List these and open them again.
The Wasm grows, so record it in the performance ledger.

**Protects most:** route determinism, old saves, planting.

### 3. The Journal asks

The first phase a player sees. Follows phase 2 and decisions 2, 3, 4 and 5.

- Threads appear in the Journal, in the order found, each with its place. Loose, tied and
  gone by differ in weave and weight, not colour alone.
- A beat opens as a question. Its name and its line arrive when it closes.
- The crossing leaves the first question. It is there when the Journal is first opened on the
  pier, in place of an empty page.
- The view gains a `threads` section under its own key, and `strata_state` a short list.

**Done when** a new player on a phone opens the Journal on the Doorstep and reads one place and
one question; no thread line says what to do or where to go; the whole page scrolls on Up and
Down at 390 and 320; and the kept view still equals the fresh one.

**Risks.** A list of questions turns into a list of chores if the lines are written as
tasks. Read them all aloud, together. The page grows long, so older tied threads may need to
fold.

**Protects most:** the boat's ten lines, one concept at a time, one screen.

**Built 2026-12-24.** The crossing leaves the opening beat's question. It comes
above the map, which frames the island closely until the mainland is reached.
The Journal keeps each question where it was first written. A double line and
a heavier second sentence mark what was found. A faint dotted line marks what
went by. The whole page scrolls, with no folds. The state layer gives the five
most recent discoveries in the order they were made.

**Russell plays here.**

### 4. The answers held back

Existing words, moved or cut. Waits for decisions 6 and 7, and phase 3.

- The Roundel, Nautilus, Excubitor, the beat lines, the key items and the inspect hints are read
  for answers that arrive before their question. The wrong stays on the shore. Who and why
  move to the roads, split between at least two people.
- The directions still follow the parcel. Both halves of a shut door are still promised at once.

**Done when** a written audit lists every line that explains the sleeper, the chimes or the
Stair, with the act it is now heard in; a test holds the names withheld from Act I out of
every Act I line; and `directions_follow_the_parcel_in_hand` passes unchanged.

**Risks.** Hold back too much and beat 2 stops being a call to anything. The player must
leave the Roundel knowing something is wrong, that it is theirs to put right, and where to go
next. Keep the number of lines in each conversation, because every line is a turn in the 1,126.

**Protects most:** the spine, the turn count.

**Built 2026-12-24.** The Roundel asks for the four notes. Neither its
closed beat nor the mentor explains them. Two keepers on different roads
have a part each, in either order. All eighty cards stay open. The quilt
keeps its picture and bears its own name. A save made during either shore
conversation resumes on the same line with the new words.

The line audit is in result.txt at `60d1ffd`. The shore tests include unchosen replies,
the Journal, the live words and the state layer. No conversation gained a
turn. The walkthrough and both matrices match f8aae60 byte for byte.

### 5. Oddity before errand

The side roads are noticed before they are given. Waits for phase 3.

- Each errand's mark (`stray_name`, `seventh`, `spare_rib`) stands in the country before anyone asks,
  and is odd by itself. Coming to it first is as good as being sent.
- Strix and Tessera say what is wrong and stop naming the prize.
- Gossip carries one loose thread at a time, wrong in one particular when far from home.

**Done when** each errand can be done in either order and pays the same; no line offers a
reward before the deed; and the marks of seeds 0 to 199 stand where they stood.

**Risks.** `each_errand_opens_a_local_mark_and_pays_bond_without_moving_the_spine` checks that the
mark is shut until asked. It changes on purpose. A mark that opens early must not close
its errand's conversation behind it. A mark drawn sooner could also come into a rest view, so check
that before starting.

**Protects most:** planting, the spine that counts nothing.

**Built 2026-12-24.** All three marks stand from the first visit. The
first answer there can open the question and the second ties it. A later
conversation stays open and the same question stays tied. Strix and
Tessera speak of the trouble. Each loose question has a local telling
and one detail that travels badly. Gossip takes no extra turn.

The pilots still follow up the errands they took. The walkthrough and
both matrices match `60d1ffd` byte for byte. No planting moved in seeds
0 through 199. Four views in the Shallows and one on the Rim now show
the stones sooner. The five views and the check against the old pictures
are in result.txt at `bcf306c`.

### 6. What seeking earns

Curiosity pays. Waits for decisions 8, 9 and 10, and phase 3.

- A tied thread makes a quiet hour due, spent at the next rest as any other is.
- Standing is read at last: a country you are known in gives its people a further line, and
  sometimes a further answer.
- Piers fill as a place is known.
- Every tied thread gives at least one new thing to say to somebody else.

**Done when** standing is read wherever it is earned; a pilot that seeks and one that does not
both win on every matrix seed; the seeker ends better raised by no more than a set margin,
recorded in the job; and the pier's weave is the same from a save alone.

**Risks.** Extra hours make fights easier. Cap them, or let creatures wake with the player as they do
with the chimes. An hour that comes due at Crown Basin may add turns to the pinned walk.

**Protects most:** the turn count, five endings, old saves.

**Built 2026-12-24,** by two hands. The first job stopped on a fault in its own tools with half
of this uncommitted. result.txt at `df93812` says what was kept and what was done over.

- A tie makes a quiet hour due once, and only once however it is unpicked. It shares the one
  spare hour with meetings. Lessons taken and hours already paid may not have passed the number
  of chimes. In practice the cap is tight. Of 232 ties in the 36 pilot runs, 194 came with an
  hour already due and one paid. Counting only the hours paid keeps the walk but moves ten
  matrix rows, two of them to another ending. Russell ruled on 2026-12-24 to keep the cap tight as built.
- Standing is read by the locals and by nothing else. Stop a second time in a country that knows
  you and there is a further line and a further answer. The word for standing has gone from
  the language of conditions, so no graph file can ask for it.
- Each of the 25 ties gives something to say to any of them, with a reply of its own.
- A pier has four weaves. Everybody met there counts once between them, since the road makes
  some acquaintance everywhere. Each mark read and each question answered counts for itself.
  The caps wear the weave too, as the lowest piers are all cap. The map's label says it in words.
- The seeker ends 3 to 6 lessons and 3 to 4 levels above a pilot who keeps to the road, on seeds
  42, 7 and 1234. The tests allow 6 and 4. Those lessons came from meetings along the way.

The walkthrough, both matrices and all 36 traces match `bcf306c` byte for byte. No rest view moved.

**Russell plays here.**

### 7. Accounts that disagree

People and companions each know a part. Waits for phases 3 and 4.

- The Journal keeps two accounts of a thing side by side, each with who said it. A new
  `run.heard` field with a default holds them.
- Conditions learn to read who leads and what they have been taught, so a mark or a stranger
  gives a different half to a different companion.
- Late in the journey, those who hold a part have heard from the others.

**Done when** at least six threads have two accounts that differ in one particular; each can be settled
by going to look; no thread needs one certain companion, since every distinctive can be met and
raised in time; and what is told at home is always the true one.

**Risks.** This is the most writing of any phase, and the easiest to make muddy. One disagreement, one
particular. The softlock and reach tests have to learn about the lead.

**Added 2026-12-24,** from *Cause and pattern* in DESIGN.md. The phase is as it was. These say how to
write it.

- **The shape of play is notice, try, see, find out.** Something behaves oddly. The player tries
  something practical. What follows is what would follow, whichever answer was taken. Then there is
  something to know. In a thread these are what opens it, an answer, what turns it and what ties
  it. Here the trying is mostly going to look, or coming back with another companion in front. No
  try shuts the way to the finding.
- **People may differ over what a thing means, as well as over what it was.** Let one or two of the
  six do both. Going to look settles the particular, as above, and leaves the meaning
  where it was. Both people can be helped, for the same pay, and neither answer carries a tally.
  Keep the two kinds of difference in separate conversations, or neither will be heard.
- **One of them may think again.** When those who hold a part have heard the others, their facts
  come together. Their opinions need not.
- **Some of what looks like chance has a condition.** It may be the hour, the day, who leads, or what
  has been heard. It is the same in every seed, it can be noticed from inside the country, and it
  holds when tried again. Market days and the Standing-Still already work this way. The seed itself
  is never the thing to learn. Wild meetings keep their rolls, because moving one moves the walk.

**Protects most:** reachability, route determinism.

**Built 2026-12-24.** Six marks stand in `accounts.graph`, after `roads.graph`, so nothing planted
before them moved.

- **Six accounts, one particular each.** `full_bucket`, `loose_gate`, `milestone`, `tucked_rock`,
  `lone_ladder` and `rain_glasses` each have a learnable condition that is the same in every seed
  (hour, market day, who leads, chimes heard), a practical try that leaves an observable consequence
  without shutting the finding, a local telling that is right, and an abroad telling wrong in one
  word. Wild meetings keep their rolls.
- **Side by side until looked at.** `run.heard` (default empty) keeps what was said and who said
  it, in order. The Journal shows both versions beside each other at desktop and 390px, and stacked
  at 320px. No condition can read `run.heard`. At four chimes the abroad speaker's facts coalesce
  to `late`, replacing `away` on the page while keeping history in the save. Going to look clears
  hearsay from the page and keeps what was found.
- **Two disagreements over meaning.** `bucket` (`bucket_oniscus` / `bucket_cometes`) and `rock`
  (`rock_polypus` / `rock_lacuna`) run in separate `@talk` conversations after looking. Both sides
  can be helped for the same `bond+10` with zero tallies; neither closes the other, and neither
  answer settles the meaning. At four chimes one in each pair thinks again.
- **Twelve companion parts.** All five distinctives are covered by `lead:` and `road:` conditions.
  Each part needs a raised companion of that nature, not one species, and stays in the Journal
  after looking.

The walkthrough, both matrices and all 7,587 prior marks (seeds 0 through 199) match `be7d304` byte
for byte. Four Shallows rest views moved solely because `full_bucket` stands at `(11, 5)` on seed
42; hiding it restores the exact old pixels. The other 63 match unchanged.

### 8. The crescendo

The later acts rise to meet the first. Waits for decisions 10, 11 and 12, and phases 5, 6 and 7.

- On the four roads, meetings and marks begin to ask for two known things together, by the
  number of chimes heard.
- On the stair they ask for whatever has been learned, and nothing is new.
- Threads cross: one tied on the roads turns another.
- The measure is run after each country and the thin stretches are filled.

**Done when** threads touched and decisions made, per 100 turns, do not fall from Act I to II
or II to III, on the average of both matrices; the third act teaches no new rule; and nothing the spine
requires has become harder to have by the time it is asked for.

**Risks.** The figures can be met by padding. Count what is asked, then play it. Act II is five times
the length of Act I, so most of the work is there. New tallied answers can move the endings.

**Added 2026-12-24,** from *Cause and pattern* in DESIGN.md. This is what the rework is held to.

- **The same four steps, with two things in hand.** Where a meeting asks for two known things, trying
  one alone shows something true about the other. That is a consequence, and not only a refusal.
- **Conditions may be paired** once each has been met alone: an hour and a companion, say. Nothing
  the spine requires waits on one.
- **Four questions for each creature whose meeting is reworked.** Does its outline read at its own size?
  Is there one uncanny detail? Has it one ordinary need? Is there one thing it does that a player can find
  out by trying? The first two are read off the drawing, which stays as it is. Write down anything
  short and leave it. The last two are writing, and can be put right here.
- **New writing is measured too.** Ordinary words. Nobody explains the game, and no group exists
  to. People disagree, get things wrong and think again. No voice says that a loss was meant, or
  was for the best.
- **The field note is the voice for what is observed:** what was seen, what was tried, what is still
  not known, and something practical to bring next time. One line is enough. It has no number,
  because a number says how many there are.

**Protects most:** five endings, no dead ends, the four roads in any order.

**Built 2026-12-24.** The later acts now rise past the first on the Phase 2 measure, by reworking
existing Act II and Act III hubs, threads, and creatures — with zero new `@mark` hubs, zero changes
to Act I, and no spine gate asking for two things at once (decision 12).

- **Two known things in hand.** Existing encounters across Grown (`chimes>=1`), Stone and Deep
  (`chimes>=2`), and Sky (`chimes>=3`) now pair previously met conditions. Trying one alone gives a
  non-refusal field-note aside revealing something true about the other, with no digits. Combined
  discoveries carry zero tallies, and reworked hubs gain one-step middle observation nodes (`:_check`).
  Quiet Rim (Act III) carries middle steps and known pairs while teaching no new condition rule.
- **Threads cross and rise.** Twenty-eight `@thread` entries were added in `threads.graph`, with
  Act II cross-turns and threads wired onto existing unthreaded Act II hubs, keeping Act I openings
  untouched and Act III openings minimal. `hub_map` maps every `@mark` and `@graft` to its country.
- **Four-question creature audit.** All 39 later-act wild creatures across Grown, Stone, the Folded
  Loom Vault, Deep, Sky, and the Quiet Rim (plus the story cast) were audited in `creatures.graph`.
  Fifteen drawing contradictions against `species.rs` were repaired in writing, and every audited
  creature gained paired-condition partial asides and a discoverable `:probe` node (zero tallies,
  zero Act I spoiler words). Closed-artwork silhouette notes (`arcus-karst`, and existing gallery and
  Act I notes in DESIGN.md) were recorded and left untouched.
- **Standing lines vary.** The Phase 6 thin spot in `folk.rs` is closed: once known in a country,
  every local in all five countries opens with a distinct further line and follow-up.
- **The measure.** Across the 15 ordinary and 15 heeding runs on seeds 42, 7 and 1234
  (`perf/THREADS.md`), mean Hooks/100 by act moved from `1.21, 0.41, 0.30` to `1.21, 1.23, 1.78`,
  and mean Decisions/100 from `4.05, 3.28, 3.33` to `4.05, 4.15, 4.33` — strictly rising across
  acts in both ordinary (`1.25 / 1.26 / 1.79` hooks, `4.18 / 4.22 / 4.34` decisions) and heeding
  (`1.16 / 1.20 / 1.76` hooks, `3.92 / 4.07 / 4.32` decisions) routes.
  *Phase 10 found that this rise is in the counting. Phase 11 has the honest figures.*

The seed 42 walkthrough (1,126 turns, 12 beats, victory), all 8,787 planted marks across seeds 0
through 199, and all 67 rest views match `7ed173c` byte for byte or pixel for pixel. Both matrices
reach all five endings at 12 beats; all 30 deliberate profile rows keep their endings.
`tests/journey.json` grew from 4,268 to 4,315 commands.

**Russell plays here.**

### 9. The shape settles

The pieces become one thing. Waits for decisions 13 and 14, and everything before it.

- In Act III, threads that were always one draw together in the Journal under a line of
  their own. The length of the journey is shown from here.
- Each ending takes up what was tied and leaves out, kindly, what was not.
- A last audit reads the whole game in order for anything told too soon, and the public pages
  for anything told at all.

**Done when** no save before Act III shows which threads belong together, in the page, the view or
`strata_state`; every gathered line reads well with any of its threads missing; and the
longest thread is still unexplained.

**Risks.** The gathering line is where the game is most tempted to explain itself. It
says that things belong together and not what they mean.

**Added 2026-12-24,** from *Cause and pattern* in DESIGN.md. One or two callbacks, and no more.

- **A small scene comes round again, late.** Its cause could be found early, on the shore or the
  roads. The words say only what is there. Whoever found the cause knows why. Whoever did not sees
  one more small odd thing and has missed nothing they need.
- **Nobody remarks on it.** The Journal does not take it up, no gathered line mentions it, and no
  ending counts it. It is there because its cause still holds, not because the player came back.
- **The first scene stands in every seed,** so it is not a `sometimes` mark, and it is no part of the
  longest thread. Consider `seventh` for the stair and `stray_name` for the way home. Both always stand,
  and each gives up its cause on the spot. Check that the cause still holds after every answer.
- **It is not another reunion.** `writing_desk` and `walker` already come back to early scenes, and
  they answer them. These answer nothing.
- **It costs nothing.** No turn on the pinned walk, and no change to a rest view.
- **The last audit listens for one more thing:** any voice that claims to know how it all fits.

**Protects most:** the spoiler law, public secrecy, old saves.

**Built 2026-12-24.** The shape settles, on the stair, for everyone.

- **The gathering (decision 13).** Six `@gather` lines in `threads.graph` draw twenty-one of the
  fifty-nine threads there were then together under a line of their own, and only when the player is in
  Act III: held up from underneath (floor, giant, hill_turn, two_mittens, kettle_stone);
  growing from the other side (roots, draught, fruit); a light that turns up elsewhere
  (star, warm_loaf, shy_lights, plain_wing); what is not heard is not lost (bell,
  echo_first, owl_quiet, wind_word); written for somebody (name, letter, credit); an hour
  ending up somewhere else (clock, afternoon). The lines say what belongs together and
  stop there. The Journal draws each group under its line at the first of its threads to
  be met, and any of them may be missing from it. No save before the stair shows a
  gathered line in the page, the view, the state layer, or the kept view's cache: the
  page recomputes when the act turns. `seventh` and `stray_name` are gathered by nobody.
- **The endings take up (decision 14 kept).** Each ending has one more line, its own
  voice, shown on the endings screen when the run tied a thread and never otherwise:
  what was found came home, and nothing is summed, and the threads that went by are
  simply not mentioned. With nothing tied, the screen says only what it always said.
- **The scenes come round again.** Two boards stand where their causes still hold:
  on the stair, an ochre line that has measured everything between the wood and the
  stair and is not done; on the way home, a word walking letter by letter, a smaller
  print beside every footprint. Their causes are given on the spot by `seventh` and by
  `stray_name` with the shore errand it opens, both always planted, and neither scene is
  part of any thread. Nobody remarks on them: no thread takes them up, no gathered line
  mentions them, no ending counts them, and a board answers nothing — one line, no
  choices, re-readable, costing only the turn it takes to stop and read. They stand in
  every seed; they cost the pinned walk nothing; not one of the 67 rest views moves,
  because a board is not drawn, only read. The boards stand on the stair's own tile and
  the way home's own door, which are no mark ground, so not one planted mark moved.
- **The last audit.** `crates/strata-core/tests/audit.rs` reads every line the game can
  say, act by act: nothing is told on a road before that road has earned it, and one
  more thing is listened for — any voice that claims to know how it all fits. It found
  one: the beetle who pays a debt in favours, in the Grown Country, said who it has
  always meant. It now leaves who it means unsaid, as Mola Strata's own later words
  confirm it always has. The journey is still read in order by `tests/fog.test.js`,
  which now also listens for the claiming voice in every act; the public word list in
  `tests/site.test.js` grows by gather, ochre, small print and callback.
- **The Journal's questions are all accounted for.** Over all 36 whole runs of the
  battery, everything opened is on the page still — loose, tied or gone by, with the
  finding kept where it was earned — and nothing on the page or in the state layer
  sums them.

The seed-42 walkthrough (1,126 turns, 12 beats, victory), all 8,787 planted marks across
seeds 0 through 199, the pilot trace behind `tests/journey.json`, and both matrices match
`ef6a890` byte for byte. All 67 rest views are pixel-exact. Nothing to itemize.

**Russell plays here.** The playtest below is the arc's remaining acceptance step, and
it is Russell's to convene.

### After phase 9: three fresh players

This is how the whole arc is accepted. It is not a phase, and nothing is built for it. Three people
who have never played, and have not read this file, each play alone from the boat to an ending, in
as many sittings as they like. Nobody helps. Nobody tells them there is anything to notice. Then ask:
1. Did you enjoy it? Did you ever feel you were missing a reference?
2. What was that creature doing, and how did you work it out? Ask about one that stands in every
   seed, since each player is dealt their own.
3. What do the people there believe about what happened? Did any of it feel forced, or preachy?
4. Did your choices matter? If something came round again, did it feel earned or contrived?

**It passes when** at least two of the three, without hearing each other, enjoyed it, can say what a
creature was doing in practical terms and from which clues, and noticed something strange left over
that nobody had pointed out to them.

**If it does not,** mend the meeting that failed before adding anything. Then find new players, as
nobody is fresh twice. The record gives counts and what was changed. It names no player and quotes
nothing that gives away an ending.

### 11. What the review found

Commissioned by Russell on 2026-12-24, after phase 10, which is *Review of the arc* at the end of this
file.

**Built 2026-12-24.**

- **Findings are found.** Each thread is tied by an answer whose scene shows what the Journal keeps.
  Of the twenty-eight threads phase 8 added, fourteen are tied anew and fourteen are cut, because
  nothing in the game showed their finding. That leaves forty-five. Older threads with the same fault
  were put right too. No answer now ties more than one, and the test allows two. `crates/strata-core/tests/threads.rs` reads every
  tie against `tests/fixtures/findings.txt`, and ten of the old ties are kept there to be refused.
- **Honest counting.** `--threads` counts an answer once however many threads it touches, and
  leaves out forks whose ways do not differ. It prints the old count beside the new. Nothing was
  added to bring a figure back up.
- **The boards show from the road.** A stone with a line round it lies by the landing, and a row of
  small letters by the way home. Each is drawn, told in the live words and by L, given to agents, and
  reads its board. Neither says what is written. `tests/fog.test.js` walks past both.
- **Asides, contradictions and leaning lines.** Seventy-three half-met asides say what was seen, what
  was tried, what is not known and what to bring. Three contradictions and three leaning lines are
  rewritten. The front page no longer names the sleeper.
- **Guards that can fail.** The check for decision 12 counts what each gate asks for. The check on the
  two causes follows every way through their scenes and reads everything said elsewhere. It found one
  answer that dried the walking word's ink, now reworded.

**Decision 12, as it stands.** The last crossing asks for the traded key as well as its distinctive. It
did so before the arc, and the check now names it as the one exception.

**Not met: phase 8's *Done when*.** Counted honestly, on ordinary routes, hooks per 100 turns are 1.25,
0.79 and 0.46 by act, and decisions 4.18, 3.30 and 3.28. The old way gives 1.25, 0.86 and 0.51, and
4.18, 4.22 and 4.34. The tables are in `perf/THREADS.md`.

**Waiting on Russell:** whether that density is enough, or whether the later acts need new scenes.

## Decisions for Russell

Each has a recommendation. Phase 2 can start without any of them.

| # | Decision | Recommendation | For phase |
|---|---|---|---|
| 1 | Should L and the live words tell only what the eye could see from the same spot? It narrows an accessibility aid. | Yes, heard all the way round. The fog should be equal, and nobody should hear less than is seen. | 1 |
| 2 | Hide the number of beats until Act III? | Yes. "2 of 12" tells a new player the size of the whole thing. | 1, 3 |
| 3 | Should a beat show a question while it is open, and its name and line only after? | Yes. | 3 |
| 4 | Is the question the boat leaves the Journal's first line? | Yes. Portitor's ten lines do not change. | 3 |
| 5 | What becomes of a missed thread: settle faint, or stay open for ever? | Settle faint, with no blame and no count. | 3 |
| 6 | Does the Roundel still name the sleeper at beat 2? | No. Keep the wrong and the four notes. Hold her name and the reason until the roads. | 4 |
| 7 | Do all eighty Bestiary cards stay open from the start? | Yes, as you ruled. Reword only lines that give away the story, starting with the sleeper's own inspect hint. | 4 |
| 8 | Does a tied thread earn a quiet hour? | Yes, capped, so that seeking helps and is never needed. | 6 |
| 9 | Do the map's piers fill in as a place is known? | Yes, by weave alone. The layout stays put. | 6 |
| 10 | May the 1,126 turns change if a phase needs it? | Only by your word, one phase at a time, with the reason recorded. The plan is to hold it. | 6, 8 |
| 11 | Fill the later acts with new writing, or by reworking what is there? | Rework first. Write new only where the measure is still short. | 8 |
| 12 | May a gate on the spine ask for two things at once? | No. Ask that of meetings, marks and side roads. Spine gates stay as they are. | 8 |
| 13 | Do threads gather only on the stair, or as soon as a player has earned it? | Only on the stair, so the shape arrives late for everyone. | 9 |
| 14 | Is the longest thread ever explained? | No. | 9 |
| 15 | Should there be a map of a country you are standing in? | No. The bends are remembered by walking. | none |
| 16 | Does this file fall outside the public secrecy rule, as DESIGN.md does? | Yes, since it holds no answers. Nothing public should link to it. | none |

## Review of the arc

**Reviewed 2026-12-24** at `5975068`, after phase 9, by a fresh reader who changed no game code.
**Not ready for the three fresh players yet.**

**What held.** Cargo 135 and Node 232, all passing, with the 67 rest views. Seed 42 is 1,126 turns,
12 beats and victory. Both matrices reach all five endings. The fog laws hold in play, nothing
seeking earns is read by a gate, and no public page names the stair or an ending. All 59 pairs of
accounts differ in exactly one word. Nine repaired creatures match their drawings. `seventh` and
`stray_name` stand in all 10,000 seeds tried.

**Blocking.**

- **Findings that are not found.** Of the 28 threads phase 8 added (`threads.graph`, `spore_rain` to
  `owl_quiet`), 27 are tied by an answer whose scene does not show the finding. One answer in
  `her_eye` ties nine threads, and one in `cervus_glass` ties five.
- **The crescendo is in the counting.** Phase 8's figures reproduce, but the measure
  (`crates/strata-cli/src/threads.rs:44-90`) counts every thread an answer touches. Counted by answer,
  hooks fall across the acts: 1.25, 0.97, 0.70 per 100 turns. Without the 208 forks that change
  nothing, decisions are 4.18, 3.30, 3.28, which is no better than phase 2's baseline.
- **The callbacks go unseen.** Both boards (`quiet_rim.map:49` and `:52`) are on gate tiles. Nothing
  shows or says they are there, and walking on crosses the gate. No pilot read one in 48 runs.

**Worth fixing.**

- 45 half-found asides end by saying what to wait for, such as `stone.graph:267` and `sky.graph:7`.
- Three lines contradict the game: `sky.graph:110`, `stone.graph:186` and `rim.graph:88`.
- Three lean toward explaining what should stay open: `grown.graph:147`, `grown.graph:417` and
  `deep.graph:38`.
- The front page's description (`index.html:25`) gives away what decision 6 holds back.
- The check for decision 12 (`crescendo.rs:145`) can never fail. The last crossing does ask for two
  things, as it did before the arc.

**Before the playtest:** tie each phase 8 thread where its finding is shown, or cut it; count answers
and real choices, and let Russell judge the honest figure; make both callbacks noticeable to eye and
ear without moving the pinned walk; and mend the lines above. The rest can wait.

## A new direction: one country, two shells

This is not a phase of the fog. The arc above ends with the three fresh players. This begins
taking Strata to a second machine, Panic's Playdate, with the web shell kept as it is. Its
document is `PLAYDATE.md`.

### 12. The seam

**Goal.** One core for the web, the CLI and a Playdate, with nothing in the game changed. This
phase draws the line and measures the distance. It builds no shell.

**What landed.**

- **The core stands alone.** It is `no_std` with `alloc`, and builds for the console's processor.
- **The seam.** `seam.rs` has one type, `Session`. The shell asks and the game answers, and
  never the other way. Sounds and happenings are types, spelled as they were. What is new
  since last time is worked out apart from the JSON.
- **Both shells behind it.** The Wasm names nothing of the core but the seam. In the CLI the typed
  game is `play.rs`, which draws its own map. The walkthrough and the pilots stay as
  instruments. `tests/seam.rs` holds all of it.
- **Eleven laws and eight debts,** in `PLAYDATE.md`. Each debt would have changed what the web is given.
- **The profile.** `perf/playdate.py` plays the seed-42 journey on a build for the console's
  processor and draws the country at 400×240, against budgets committed before it was run.

**Measured** (`perf/console-phase12.json`, on an emulated processor and no console). Four budgets
of eleven are met: starting, saving, the core's heap and the pictures kept. Missed are the
picture in a moving frame, 32.1 ms at the median and 68.9 at worst against 20; the worst turn,
30.8 ms against 5, with a median of 0.8; the stack, 7.7 KB against 6, and one function in it; a
journey's heap, 83 KB against 64; and the worst step's allocations. Nothing was tuned to them.

**What stayed.** Seed 42 at 1,126 turns, 12 beats and victory, both matrices, `tests/journey.json`, the
marks of seeds 0 to 199, and 76,550 views and events against `076eddd`. The Wasm grew by 2,146 bytes.

**Decisions for Russell.**

| # | Decision | Recommendation |
|---|---|---|
| 17 | Rust or Blood for the shell? | **Settled by Russell, 2026-12-24:** *"I want it all in Blood. Use playdate-blood. And then I also want the Playdate design considerations to be folded back into the WASM web implementation. It should be the same game experience across the different deployment platforms in that regard."* Game moves to Blood (`playdate-blood` on Playdate, Blood WASM on web). Rust becomes the **reference oracle and hardware baseline**; no further Rust-shell work is spent. Phase 16 is its first step. |
| 18 | Is a picture at less than 30 frames a second good enough while moving? | *Still Russell's.* Try it first. On the console the Rust picture took 25–62 ms while moving about the Doorstep (phase 15, 16 to 40 frames a second), and Blood's 30–98 ms over all twelve maps (phase 22). |
| 19 | Does the crank turn the head? | *Still Russell's.* Yes, and pages. Nothing else, and nothing needs it. |
| 20 | May the core be tuned next, at no change to the game? | Yes: work the threads out once a turn, and drop the sort's scratch. The web gains too. |

### 13. Within ten budgets (24 December 2026)

Russell approved decision 20 on `51f7a95`. Decisions 17–19 are still his. No shell,
package or change to a budget. The [control](perf/pd13-control.json) repeated phase 12
exactly apart from the label and how long the host took. Same Rust, same seed, same
213 pictures and 4,315 commands. These are Cortex-M7 instructions in Unicorn, costed
at two cycles each and 168 MHz. No console was timed.

**What landed.** The [ledger](perf/LEDGER.md) records each cut.
The [last run](perf/pd13-final.json) repeats the measure on the finished core.

1. **Stack.** The stable sort reserved 4,144 bytes for a short list of threads.
   Insert each after its equals to keep graph order. Opening a save was a separate
   peak. Put the player and run behind boxes and keep the save reader out of its
   caller. Both stack limits passed at 5,736 and 1,776 bytes. The boxes cost 352
   live bytes, and the slowest turn rose to 31.7 ms. The save is still the same JSON.
2. **Picture.** The seam supplies no camera or drawing commands. The timed renderer
   lives in `perf/playdate/src/picture.rs`. Take the low bits of a scaled ground
   coordinate, skip groups that cannot carry an outline, and tabulate the four
   rows of the ordered screen. Enlarged figures take one source bit per sample.
   Reuse column boundaries on reductions. The first cut brought the worst to
   49.2 ms and the second to 47.4. All 2,658,240 bytes of the emulated frames
   match phase 12. Its existing single-precision differences from the web remain.
3. **Who beckons.** The map needs an opening with no choices of its own and a legal
   graph answer. Index the grafts by dialogue id, follow the same branches and
   skip the words that cannot affect that answer. Borrow names from the world.
   Rank one optional mark in its pool without sorting the pool. Entity work fell
   from 382.4 million instructions to 16.2 million. Debt 7 in PLAYDATE.md records
   the narrower question. The others stand.
4. **What changed.** Share flags, closed hubs, marks and decisions with `Kept`
   until a write. Across loads, equality still compares values. The median turn
   fell to 0.3 ms. Both step limits and the journey limit passed. A decision can
   still copy a collection. The step limits apply only to steps on a road.
5. **Journal.** Index the finished graph by hub id, checking the whole name in
   each bucket. Send decisions to the threads that mention them, in order,
   retaining the original decision numbers. Read the same answers for the
   Journal. The ending only needs to find one tie.
   A trial collecting a sorted map brought back the 4,144-byte stable sort.
   The finished index inserts into buckets directly. This left just the
   opening command over budget, at 12.0 ms.
6. **Starting a journey.** The first command plants marks again. Keep ground and
   setting as bit sets in the original column order. Mask the same diamonds,
   relaxing spacing in the same order, and pick the same numbered open bit.
   The opening command fell to 2.8 ms. All 4,315 commands fit.

| Measure | Budget | Phase 12 | Phase 13 | Result |
| --- | ---: | ---: | ---: | --- |
| Core stack | 6,144 B | 7,680 | 5,520 | Met |
| Largest frame | 2,000 B | 4,144 | 1,720 | Met |
| Picture, median / worst | 20 ms | 32.1 / 68.9 | 24.7 / 47.4 | Missed |
| Turn, median / worst | 5 ms | 0.8 / 30.8 | 0.3 / 4.16 | Met |
| Step allocations | 64 | 443 | 55 | Met |
| Step bytes | 16,384 B | 31,696 | 6,448 | Met |
| Journey heap | 65,536 B | 84,560 | 63,144 | Met |
| Core heap | 2,097,152 B | 1,050,568 | 995,928 | Met |
| Pictures kept | 8,388,608 B | 6,137,186 | 6,137,186 | Met |
| Save | 100 ms | 5.63 | 5.63 | Met |
| Start | 1,000 ms | 163.52 | 155.43 | Met |

The journey figure is the greatest live heap after a command less the permanent
world and graph, as in phase 12. The ledger's game and shown columns measure a
different moment. After reopening a save the new game and the old displayed view
no longer share their collections. Those two columns cannot be added to recover
the journey peak. The core heap budget includes transient copies during play.
The unjudged `first` field is negative because it subtracts the final permanent
heap, including indexes that have yet to be built at the start.

**The remaining miss.** 44 of 213 frames fit, up from none. The worst needs
3.98 million instructions where 1.68 million fit. Its creatures alone use 2.06
million. Even subtracting creatures from every frame leaves a worst of 3.14
million. A further trial projecting runs of like bits and sharing the ground
conversion gave 24.3 / 47.2 ms. The worst figure pass grew and the extra span
code bought only three more frames in budget, so it stayed out.
These trials leave open how much further exact rendering could go. With permission to
change the picture, try a coarser moving view with fewer creature scales and
restore the full view at rest. No choice about motion or frame rate was made.

**What stayed.** Against `51f7a95`, 76,550 pairs of views and events and all 18
final saves match byte for byte. So do the walk, both matrices and thread
reports, marks for seeds 0–199, typed play and `tests/journey.json`. Seed 42 still
wins in 1,126 turns over 12 beats. Both matrices reach all five endings. The 67
web rest views, both Blood comparisons and the older saves hold.

### 14. The Playdate shell (24 December 2026)

Decisions 17–19 remain marked as Russell's. Work proceeded on the recommended
Rust-shell route (`thumbv7em-none-eabihf` plus a short C shim over
`strata_core::seam`) with zero changes to the game. Earlier jobs 633 and 634
stopped on session bookkeeping; `b479942` (633), `a1d9f88` (634) and 634's
uncommitted slice-3 files were kept and finished here.

1. **Toolchain (`b479942`).** Active SDK 3.1.2 at `~/Developer/PlaydateSDK`
   (2.6.2 beside it). Native arm64 `/opt/homebrew/bin/arm-none-eabi-gcc` (GCC
   16.2.0, binutils 2.47) with newlib target archives from the existing
   9-2019-q4-major tree (`NEWLIB` overrides). SDK 3.1.2 `pdc` packs both GNU
   ld (125 B) and `rust-lld` (127 B) outputs of `playdate/proof.sh`.
2. **The picture (`a1d9f88`).** `playdate/` crate sharing
   `perf/playdate/src/picture.rs`. In Playdate Simulator 3.1.2 on an Apple M3
   Max, 213 pictures through the SDK frame buffer took 0.206 ms at the median
   and 2.577 ms at worst (host speed, not console speed). All 2,658,240 bytes
   match the Unicorn Arm frame dump; median 8 pixels and max 296 differ from the
   web at 400×240. Unicorn remains at 24.7 / 47.4 ms modelled at two cycles per
   instruction (44 of 213 within 20 ms).
3. **Play.** `playdate/src/game.rs` and `playdate/src/land.rs` boot to the
   title, play the Doorstep opening (D-pad movement and quarter-turns, A reach,
   B read-only Journal/Company/Bestiary, free crank head turning with 4-frame
   settle, crank page turning, Still mode, system-menu Save), and save/restore
   JSON in the browser save's own format via Playdate's filesystem API. The
   isolated `smoke` bundle ran 77 scripted frames in Simulator 3.1.2 and wrote
   a 3,512-byte `journey.json` matching `web/strata.wasm` byte for byte after
   the first 35 commands of `tests/journey.json`, with screen changes verified
   across title, walk, turn, battle, crank page turns, head turn, and settle.
4. **The device build.** `sh playdate/build.sh device` builds `no_std` for
   `thumbv7em-none-eabihf` (`playdate/src/sys.rs` allocator and panic handler)
   and packs `target/playdate/device/Strata.pdx`: `pdex.elf` is 4,068,616 B
   (921,624 B `.text`, 2,989,816 B `.data`, 157,176 B `.bss`); `pdex.bin` is
   885,838 B (895,954 B `.pdx` total). Largest `.stack_sizes` frame is 1,704 B
   (2,000 B budget met; `draw_figures` is 1,048 B). 66 `MOVW`/`MOVT` pairs
   remain in `pdex.elf` from `core`/`alloc`/`itoa`/`serde_json`; `pdc` packs
   without error, and hardware execution is untested with no console here.
5. **Integration.** `AGENTS.md` gains the working Playdate facts and pointers.
   `skills/blood/SKILL.md` and `skills/blood-anything/SKILL.md` gain the
   `kubukoz/playdate-blood` record (559/568 C API functions as Blood services,
   Bloodstream, flat `@repr(C)` contract, stack discipline, `retarget.awk`
   pipeline, now Blood 0.0.28 + SDK 3.1.2, Bad Blood, Kit Langton) and Strata's
   settled route answer, linking to `PLAYDATE.md` as canonical.

**What stayed.** Zero changes vs `e48a4e2` across `crates/`, `web/`,
`index.html`, `bestiary/`, `country/`, `pieces.js`, `dex.js`, `blood/`,
`tests/`, `README.md`, `llms.txt`, and `llms-full.txt`. Cargo (153 passed),
Node/Chrome (234 passed after serial retry of timing tests; all 67 rest views
pixel-exact), seed 42 (1,126 turns, 12 beats, victory), both matrices (all five
endings), and Blood build #609f4152 (544 tile and 258,404 path cases) all pass.

**Still open.** No Playdate console run, so the real hardware picture cost,
`MOVW`/`MOVT` loading, and dither crawl remain unmeasured. Play stops at the
Doorstep preview; later maps, font glyphs, and sound cues remain. Adding
`playdate/src/` to `crates/strata-core/tests/seam.rs` awaits a core-touching
phase.

### 15. On the console (24 December 2026)

Tested on a physical Playdate (`PDU1-Y011515`, `dvt1`, `pcbver=0x01`, Playdate
OS `3.1.2` build `213590`, Cortex-M7 at 168 MHz, single-precision `fpv5-sp-d16`,
`3.4 Gi` disk with `2.3 Gi` free) over USB serial (`/dev/cu.usbmodemPDU1_Y0115151`)
and `pdutil`. Zero changes to the game. Decisions 17–19 remain marked as
Russell's.

1. **Install (`737f4c3`).** Added `playdate/device.py` (Python 3 stdlib USB
   serial, `datadisk`, `eject`, `screen`, `measure`, `play-opening`, and
   `verify-continue`). Rebuilt `Strata.pdx` at `39a16eb` (matching phase 14
   sizes), recorded pre-existing `crashlog.txt` / `errorlog.txt` and device
   state, copied cleanly to `/Games/Strata.pdx`, and ejected cleanly.
2. **Three real-hardware bugs found and fixed in `playdate/`.**
   - **`MOVW`/`MOVT` relocations (`5802aba`, `09fbd4e`).** Launching the
     phase-14 bundle crashed immediately (`cfsr=0x00000082`, `mmfar=0x0007f8b8`)
     in `alloc::fmt::format::format_inner` -> `core::fmt::write`: Playdate OS
     3.1.2's loader does **not** relocate `R_ARM_THM_MOVW_ABS_NC` /
     `R_ARM_THM_MOVT_ABS`. Adding `-Zbuild-std=core,alloc` alongside
     `+no-movt` eliminated all 66 pairs (guarded post-link in
     `playdate/build.sh`).
   - **Single-precision FPU (`2c12d78`).** Both `Strata.pdx` and
     `StrataMeasure.pdx` then hit `UNDEFINSTR` (`cfsr=0x00010000`) at
     `vcvt.f64.f32 d1, s0` inside `compiler_builtins::sinf` upon arriving at
     Doorstep `(5, 17)`: `-C target-cpu=cortex-m7` emitted 234 `.f64`
     instructions on a `fpv5-sp-d16` unit. Fixed with `-fp64,-d32` and a
     post-link `.f64`/`d16..d31` VFP guard in `playdate/build.sh`.
   - **Save overwrite (`2c12d78`).** `pd->file->rename("new.tmp", "journey.json")`
     does not overwrite an existing `journey.json` on Playdate OS hardware
     (unlike POSIX `rename()` in the Simulator). Fixed in `playdate/shim.c`
     (`store()`) with an `old.tmp` backup-and-rename fallback.
3. **Hardware measures (`2c12d78`, `StrataMeasure.pdx`, real console timing).**
   - **Opening country (19 frames):** `render` 36.916 min / **49.026 median** /
     **62.362 ms worst** (19 of 19 over 20 ms); `update` 52.374 / 67.857 ms.
   - **Moving Doorstep sweep (95 frames):** `render` 24.912 min /
     **44.795 median** / 60.903 p99 / **62.016 ms worst** (95 of 95 over
     20 ms).
   - **Doorstep benchmark poses (`render` ms):** `bench_rest` 36.103,
     `bench_step` 39.070, `bench_turn` 38.589.
   - **Per-pass median / worst (98 sweep frames, ms):** `ground` 15.288 /
     28.415, `stands` 14.627 / 29.355, `outline` 4.985 / 8.149, `blocks`
     3.457 / 5.708, `develop` 3.002 / 3.245, `figures` 1.316 / 17.478, `prep`
     1.008 / 1.560, `present` 0.606 / 0.819, `mix` 0.243 / 0.817.
   - **Opening turns (63):** median 2.263 ms, worst 60.842 ms (`NewGame`),
     23.544 ms / 23.010 ms on flash save turns.
   - **Boot and heap:** `Game::new()` took **1,688.4 ms** (over 1 s budget).
     Post-opening Rust heap `live` 780,751 B / `peak` 789,107 B (`+8-hdr`
     903,504 / 911,896 B, 16,013 allocs); OS `mem alloced` 925,736 B,
     `mem reserved` 5,267,168 B, `mem total` 16,416,308 B (11.15 MB
     unreserved; zero leak across the 98-frame sweep).
   - **What this says to Decision 18 (still Russell's):** the exact Doorstep
     picture misses the 20 ms budget on *every* measured hardware frame
     (25–62 ms, 16–40 fps moving, ~22 fps median on the lightest outdoor map,
     before heavier maps like Shallows or Grown). Unicorn's 24.7 / 47.4 ms
     model at two cycles/instruction was optimistic for the Doorstep. Either a
     slower moving frame rate (~15–20 fps) or a faster/coarser moving picture
     is needed, and Russell's decision 18 now has real console numbers to
     answer from.
4. **Opening played on hardware (`c00f664`).** Unmodified `/Games/Strata.pdx`
   (`pdex.bin` 881,485 B, max stack frame 1,704 B) played the full 35-command
   opening plus Journal, Company, and Bestiary over serial `btn`. All 12
   captured 400×240 screenshots were verified visually. Pulled off the data
   disk, `/Data/com.rastreus.strata/journey.json` contained no leftover temp
   files and matched `web/strata.wasm` byte for byte (**3,512 bytes**).
   Relaunching showed `> Continue` and resumed pixel-exact to the post-battle
   Doorstep (`ff2ae0f921ac1824`).

**What stayed.** Zero changes vs `39a16eb` across `crates/`, `web/`,
`index.html`, `bestiary/`, `country/`, `pieces.js`, `dex.js`, `blood/`,
`tests/`, `README.md`, `llms.txt`, `llms-full.txt`, `views/`, `blink.js`,
`theme.js`, `webmcp.js`, and `perf/playdate/`. Cargo (153 passed across 21
suites), Node/Chrome (234 passed after serial retry of `tests/eye.test.js`;
all 67 rest views pixel-exact), seed 42 (1,126 turns, 12 beats, victory), and
both matrices (all five endings) pass.

**Still open for Russell's hands:** crank feel and dither crawl on the real
screen. Beyond the Doorstep preview, later maps, the four missing glyphs in
Roobert 10 Bold, sound cues, and adding `playdate/src/` to
`crates/strata-core/tests/seam.rs` remain. Nothing was pushed.

### 16. Blood, all of it: the card, the `playdate-blood` spike, and the port plan (24 December 2026)

Decision 17 is settled by Russell (2026-12-24): all of Strata moves to Blood —
on Playdate through `kubukoz/playdate-blood`, and on the web through Blood's
WASM target — with the Playdate design considerations folded back into the web
implementation so the game experience is the same across platforms. The Rust
implementation (and Phase 15's Rust Playdate shell) now stands as the
**reference oracle and hardware baseline**. Decisions 18–19 remain marked as
Russell's. Zero changes to the game.

1. **The launcher card (`73c94d4`).** Runtime-independent 1-bit adaptation of
   the `rastreus.com` share card (`../rastreus.github.io/og-image.mjs`),
   generated deterministically by `playdate/card.mjs` (pure Node, zero
   packages, Cormorant Garamond Medium/Italic SIL OFL paths, Mola Strata read
   from `avatar.svg` with shut eye, four Bayer dither layers `[2, 5, 8, 13]`,
   solid ink right-edge chime bars inside a 1-block paper halo; no other
   words). Wired via `imagePath=launcher` in `playdate/pdxinfo` and
   `playdate/build.sh`. Packed `.pdx` assets: `launcher/card.pdi` (1,341 B),
   `launcher/launchImage.pdi` (1,839 B), `launcher/icon.pdi` (175 B) = 3,355 B
   total (device `Strata.pdx` 894,975 B, `pdex.bin` unchanged at 881,485 B).
   Verified live on physical Playdate `PDU1-Y011515` (`SIDELOADED` launcher
   screen `launcher-0.png`, 46,799 ink px; clean boot to `Continue` title
   screen `booted.png`, 5,445 ink px, 0 crash).
2. **The `playdate-blood` spike (`a4e25b1`).** Pinned `kubukoz/playdate-blood`
   at `f46b99d8e744077fa4fadec8e605097d991db24d` (Apache License 2.0) via
   `blood/playdate-spike/fetch.sh` and `blood pkg lock` / `package.lock`.
   With Blood build #609f4152, SDK `3.1.2`, Apple Clang `21.0.0`, and
   `blood/playdate-spike/arm-gcc.sh` (newlib 9-2019-q4-major):
   - **`examples/bloodstream`** built for Simulator and device (`pdex.bin`
     15,784 B, `pdex.elf` 26,992 B, 0 `MOVW`/`MOVT`, 0 `.f64`/`d16..d31`, max
     stack 1,816 B / `update` 368 B), ran cleanly in Simulator, and booted on
     `PDU1-Y011515` (0 crash, 10.318 ms frame time at 50 fps, 114,072 B
     alloced, 141,344 B reserved, `audio: 6.2%`).
   - **`blood/playdate-spike/` (`StrataSpike`)** proved a flat `@repr(C)` Blood
     `Game` (36,816 B) can load a Doorstep `200×120` tone fixture (`shore.bin`,
     24,064 B), run Strata's 4×4 Bayer develop pass, write through
     `playdate.Graphics.write_frame`, draw the seated `Roobert-10-Bold` top bar,
     and idle when still. Device `pdex.bin` 16,153 B (53,719 B device `.pdx`
     total), 0 `MOVW`/`MOVT`, 0 `.f64`/`d16..d31`, max reachable stack 1,816 B
     (`update` 768 B). Hardware run on `PDU1-Y011515`: **4.528 min · 4.621
     median · 4.855 max ms** across 64 frames (no core/raycaster/creatures),
     80,160 B alloced, **0 byte diffs across all 12,000 visible bytes**
     (400×240) vs `spike-ref.bin`.
3. **The port plan.** Phases 17–26 below, plus `PLAYDATE.md` updated with the
   Rust shell's new standing as oracle and hardware baseline.

## The Blood arc (Decision 17, 2026-12-24)

The game does not change. Every phase below is sized as a single spool leg and
carries a named Rust-oracle gate. The Rust workspace (`crates/`) and Phase 15's
Rust Playdate shell remain frozen as the reference oracle until the Blood core,
Playdate shell, and WebAssembly build pass the whole battery byte-for-byte.

### 17. Blood core I: Data tables, RNG, state, and save format

Port `distinctive`, `species` (all 64 cast + 16 gallery), `rng`, `state`, and
`save` (JSON encode/decode matching browser format + old-save migrations and
`MAP_REVISION` handling).

**Oracle gate.** Byte-identical save round-trip against Rust across all 18
matrix final saves, `tests/journey.json` checkpoints, and legacy pre-graph /
pre-`heard` saves; flat/non-recursive stack frames ≤ 2,000 B per function.

**Done, 24 December 2026.** The gate is `sh blood/gate.sh`. It takes about 16 seconds, and
every later phase runs it again. The game, the Rust and its shells are unchanged.

*What moved.* `blood/core/`: `distinctive`, `species` (64 and 16), `rng`, `state` and `save`,
with every migration `Game::from_save_json` makes. Opening an old save also asks for things
that belong to phase 18, so those came early: `mix` and `present`, the laying of marks, the
ground as it is today and who can stand on it, how many answers a node has, and which decision
ties a thread. They run on tables cut from the Rust (`core/country.blood`: 12 maps as bits of
open ground, 149 hubs, 864 nodes, 45 threads). Phase 18 replaces that file and
`core/land.blood` with the real maps and graph.

*The evidence.* 73,808 cases, with no answer that differs:

| Cases | Count |
|---|---|
| Matrix finals: the 18 named here, and the 18 of `--heed` | 36 |
| `tests/journey.json`, the save after every command and the one before the first | 4,316 |
| Every fortieth save of the 36 matrix runs | 3,941 |
| Saves made old: before the graph, `heard`, `familiar`, `roads`, `folk`, map revisions, lessons, save versions, or without marks, or all of these. 520 of each | 5,200 |
| `phase1.json`, which an older game really wrote, as it is and with a `heard` | 2 |
| New runs, seeds 0 to 199 and four large ones, marks laid | 204 |
| The walker stood on tiles of every map | 10,638 |
| Every field of a scene spoiled in turn, some two at once, and saves cut short | 48,767 |
| Other spellings of the same JSON, and the three rewritten shore lines | 570 |
| Dice, moves on the state, every species row, every word of the enums | 134 |

Each save is asked for twice, copied and opened. Where Rust refuses, Blood gives the same
refusal. The Wasm heap stops growing at 3.4 MB, which includes the gate's own two 1 MB buffers. On the Arm build
487 functions can be reached. The largest frame is 1,808 B (`std.validate_utf8_nonascii`), the
largest of ours 1,416 B (`read_run`), the deepest chain 4,672 B, and nothing recurses. The gate
was tried against nine small mistakes put into the port, one at a time, and against a wide
frame and a pair of functions that call each other. It caught all eleven.

*What did not fit Blood's shape.* These hold for every later phase:

1. **A function cannot lend a view of a `const` table.** Lookups return a row number and the
   caller indexes the table: `ALL_SPECIES[by_id(id)]`.
2. **An `Option`'s payload can be copied out but not written in place.** The scenes that change
   while they stand open (`dialogue`, `battle`) are lists of none or one. Phases 19 and 20
   write through `s.battle[0]`.
3. **There is no shared copy-on-write.** Rust's `Kept` leans on `Arc` to know what has not
   changed. Phase 21 needs a revision count on each part of the state instead, so phases 19
   and 20 should change state through few doors.
4. **A whole `GameState` by value breaks the frame budget** (2,176 B in one function). It lives
   in a `Box`, is made blank there, and is only ever read into and passed as `mut`. Records are
   filled where they lie, not returned. That is also why a failed `open` leaves the blank
   spoiled: a shell keeps its old game until `open` returns.
5. **A write needs a named place.** `mut kept.view_of_mut()[0]` is refused; bind the view first.
6. **The library's UTF-8 check has the largest frame there is**, 1,808 B. The core takes `str`,
   so a shell checks its bytes once, near the top of its stack, and nothing deeper does.
7. **Enums have no numbers.** Each has a `const` list of its members beside a list of their
   names, and `place` finds one in the other. Sets of them are bits.
8. **There are no ordered maps to write a save from.** `strata.sorted` keeps short lists in
   order, which also gives the save its order.
9. **Arithmetic that overflows traps.** Rust's release build wraps. Functions that a strange save
   can push over the edge say `@overflow(wrap)`.
10. **Names are unique across a namespace, tests included,** and a slice of a borrowed `str` has
    to be cloned to be kept.
11. **A device build keeps only what its `main` reaches,** so a gate has to call what it judges.
12. **`const` tables cost nothing at boot.** Rust parses its country when it starts, 1,688 ms on
    the console. Phase 18 names the parser as a thing to port. Tables cut from the Rust, as
    here, would spare the console that work; which it does is for that phase to settle.

*Where it is not the same.* serde would also take a record spelled as a list, or an enum as an
object; Blood refuses both. Fields that are `usize` in Rust hold 32 bits, as in the browser. A
save that is not JSON is refused with the same opening words and then Blood's own. No game ever
wrote a save that shows any of these. Ten spoiled saves, with creatures of a level near two
thousand million, make Rust panic. They trap in Blood as well, and the gate counts them and passes over them.

### 18. Blood core II: World maps, graph parser, seeding, and threads

Port `world` (all 12 maps), `graph/{model,parse,seed,threads}`, `roads`, and
`folk` (including world clock, local/abroad hearsay, and standing).

**Oracle gate.** All 12 maps and portals match Rust; planted marks match
byte-for-byte across seeds 0–199 (8,787 marks); 10,000-seed thread-tie
reachability matches; core heap ≤ 2 MB, core stack ≤ 6 KB, per-fn ≤ 2,000 B.

**Done, 25 December 2026.** `sh blood/gate.sh` passes with phase 17's cases and the new ones.
It takes about 40 seconds. The game, the Rust and its shells are unchanged.

*What moved.* `blood/core/` now has `world`, `graph`, `parse`, `seed`, `threads`, `roads` and
`folk`, all of each. The stand-ins `country.blood` and `land.blood` are gone, and a save opens
on the real maps and graph. Some of phase 19 came early, because the threads, the roads and the
people ask for it: the half of `graph/engine` that reads (what is open, which answers can be
given, the leaning, the ending, standing the player at a node), `raising`'s `lead` and
`can_study`, `told`'s `Cue`, and `doorstep`'s `talk` and `land`. Phase 19 still has everything
that takes an answer or a step.

*Tables or a parser (finding 12): both, for different work.* The game plays on tables cut from
the Rust: `maps.blood`, `decisions.blood` and `prose.blood`. They need no parsing at boot and no
heap. The parsers are ported too, and make the same rows from the `.map` and `.graph` files.
No shell calls them. They are there to cut the tables when the Rust is retired.

*The evidence.* 251,717 cases, with no answer that differs. Phase 17's 73,808 are among them.
The new ones:

| Cases | Count |
|---|---|
| Deals of a seed: every hub present or absent, every appetite and tell, every visitor, every gamble. Seeds 0 to 9,999 and three large ones | 10,003 |
| Threads followed from each opening to a tie, on every one of 10,000 seeds that has it: 976,965 journeys, which come to this many distinct saves | 5,150 |
| The graph and the maps as tables, and their files, whole and in part | 84 |
| Graph files with one line spoiled, and map files | 24,843 and 5,482 |
| States looked at from every side: threads, hubs, answers, people, talk, gossip, gates, desk, ground | 5,473 |
| One thing done to a state: an hour turned, a crossing, an answer to the folk, a gate, a trace, a wild meeting, a node opened, a tie paid | 126,874 |

Every portal, door, person, cache and board is asked for at every tile of the twelve maps, and
one tile past the edge. The marks of seeds 0 to 199 come to 8,787. A spoiled file that is
refused is refused in Rust's words, line number included. Every line the folk can say is
reached except `Nobody you know, and busy.`, which the Rust cannot reach either.

| Budget | Limit | Measured |
|---|---|---|
| Core memory, its tables included | 2 MiB | 1,441,792 B, of which 912,122 B are tables and other constants |
| Deepest chain of calls | 6 KB | 5,656 B, of which 1,552 B are the gate's own |
| Largest frame reached | 2,000 B | 1,912 B (the gate's `put_hub`); the library's UTF-8 check 1,808 B; ours 1,752 B (`world.read`), and in play 1,376 B (`read_run`) |
| Recursion | none | none |

*Does it catch?* 49 small mistakes were put into scratch copies, one at a time: 44 in what the
core says or does, one that kept too much memory, one in a spoken line, a wide frame, a pair that
call each other, and a chain too deep. The first time, 45 were caught. One of the four others
was no mistake, since no two threads share an opening, and another took its place. Three showed
what the cases did not reach: ground past Limen's water, a way to the Rim with no chime from the Sky, and a walker
standing where somebody else would be. The cases were added, and all 49 are caught.

*What did not fit Blood's shape*, after phase 17's twelve:

13. **A row of a `const` array is read where it lies. A row of a `Vec` inside one is copied to
    the stack first**, and so is a field that a method is called on. With the graph as one
    `const`, a function that read a few threads had a frame of 4,584 B. As five arrays, with
    parts passed on to small functions, the same work takes 664 B.
14. **A `const` can hold nested lists as `Vec`, at no cost in heap,** but not as slices.
15. **Views do not travel well.** A piece of a line cannot be handed on from a function that was
    itself lent the line. The parsers clone, which is no loss in work done at the desk.
16. **Results as large as a conversation cost a frame each time they pass through a function.**
    `folk.answer` opens the reply itself and hands back only the cue.
17. **clang's outliner gives different functions the same name in different files,** which looked
    like recursion. The gate builds with `-mno-outline`. Phase 22's build should too, or its
    stack will not be the one measured here.

*Where it is not the same.* The parsers take only ASCII space for space, and the files have no
other. An entity line of a map that is cut short makes Rust panic, and Blood refuses it: the
gate counts 57 such maps and passes over them.

*For the phases after.* Reading the threads is worked out afresh for each person who is asked,
where Rust keeps an index. Phase 19 has the turn budget, and should profile that first. The
parsers' deepest chain is 10,088 B, which only matters if a console is ever to run them.

### 19. Blood core III: Step, movement, dialogue, and raising

Port `step`, `dialogue`, `doorstep`, `graph/engine`, `raising`, and `told`
(`Cue`, `Event`, `StepResult`).

**Oracle gate.** Differential replay of the Doorstep opening, crossings,
dialogue trees (including Act I spoiler guard and paired-condition asides), and
companion raising matches Rust `StepResult` (`Cue`/`Event`) and post-step saves
byte-for-byte; turn ≤ 5 ms, step ≤ 64 allocs / 16 KB.

**Done, 25 December 2026.** `sh blood/gate.sh` passes with the cases of phases 17 and 18 and the
new ones, and now judges the turn as well as the stack. It takes 72 seconds. The game, the Rust
and its shells are unchanged.

*What moved.* `strata.step.game` takes a command and hands back a `StepResult`. `step`,
`dialogue`, `doorstep`, `raising` and `told` are all there. `graph/engine` is in two files:
`engine.blood` reads, and `choosing.blood` takes an answer and does what it says. The story's
lines are cut from `dialogue.rs` into `prose.blood` as the folk's were. Of `battle` there is what
answers and conversations need: how one begins, Speak, how it is settled by agreement, and how it
closes. The turns are phase 20's, and until then `battle.act` does nothing with them.

*The evidence.* 308,431 cases, with no answer that differs. The 251,717 of phases 17 and 18 are
among them. A new case is a save and up to 48 commands. After every command Blood gives the
`StepResult` and the whole save, and both have to be Rust's bytes. There are 377,319 commands.

| Cases | Count |
|---|---|
| The journey of `tests/journey.json`, and beginnings and endings: the crossing, the Doorstep, new runs with each echo | 175 |
| All 36 runs of the two matrices, whole | 5,068 |
| Every answer of the graph, given: 2,014 of 2,014 | 6,603 |
| Every line and answer that hangs on more than one thing, with all of it so, and 620 times with one half and not the other | 1,144 |
| A step and a reach from every tile of the maps, each way | 28,086 |
| Every opening and ending the story has, and every answer that is not the graph's | 4,507 |
| What the first act may not give away | 77 |
| Lessons, and battles met and left | 7,961 |
| Commands at random, from states at random | 3,093 |

The spoiler guard is `tests/answers.rs` and `tests/doorstep.rs` over again: 773 lines that Blood
shows on the shore and on the crossing are searched for what those tests withhold. 13,194 battle
turns are taken by Rust alone, and Blood goes on from the save they leave. All 556 lines said in
the ported files are the same in both sources, whether or not a game reaches them.

*The turn, profiled first.* The console's build is linked with a counting heap and played in the
emulator that `perf/playdate.py` uses, with the same two cycles to an instruction. The first
measure was a long way out, and the threads were not the worst of it.

| | As first ported | Now | Budget |
|---|---:|---:|---:|
| A new journey | 474 ms | 2.6 ms | 5 ms |
| The longest talk found | 44.1 ms | 2.9 ms | 5 ms |
| A turn, at the median of the journey | 0.07 ms | 0.07 ms | 5 ms |

Laying the marks asked 137,260 times what tile was near, and each time copied a whole map to ask
it (finding 18). The ground by the terrain that a mark speaks of is now a table cut from the
Rust. As for phase 18's note, it did matter. Each question about one thread went through every
decision, and each decision through 149 hubs by name. Rust's index is made when it starts. Blood's
is three more cut tables: where to look for a hub's name, the marks of each map, and what each
hub's answers are to the threads. The decisions are now gone through once for a talk, and what
was found is handed on to whoever asks.

| Budget | Limit | Measured |
|---|---|---|
| A turn, worst of 37,706 in 3,823 cases | 5 ms | 2.94 ms |
| A step, allocations | 64 | 5 |
| A step, bytes | 16,384 B | 1,512 B |
| Core memory, its tables included | 2 MiB | 1,507,328 B, of which 979,451 B are tables and other constants |
| Deepest chain of calls | 6 KB | 5,824 B, of which 656 B are the gate's own |
| Largest frame reached | 2,000 B | 1,912 B (the gate's `put_hub`); the library's UTF-8 check 1,808 B; ours in play 1,368 B (`step.on_the_ground` and `save.read_run`) |
| Recursion | none | none |

*Does it catch?* 62 small mistakes were put into scratch copies, one at a time: 56 in what the
core says or does, and six against the budgets (a slow turn, a step that asks too often and one
that asks too much, a wide frame, a pair that call each other, a chain too deep). The first time,
59 were caught. Two of the others were no mistakes: no two caches lie side by side, and a fight
that is owed changes nothing until it begins. Two more took their places. The third showed a
missing case, an answer that hurts somebody with one HP. It was added, and all 62 are caught.

*What did not fit Blood's shape*, after phase 18's seventeen:

18. **A method called on a row of a table copies the row, and counts up and down everything in
    it.** `MAPS[m].tile(x, y)` took about 280 instructions before it looked at the tile. The
    same function with the row as its first argument reads it where it lies. This is finding 13
    in time as well as stack.
19. **What is looked for and what is done about it should be two functions.** `reach` found
    whoever was there and spoke to them from the same frame, and the chain was 8,016 B. It now
    hands back what it found, and that frame is gone before anybody speaks.
20. **There is no index that fills itself at first use.** A `const` cannot be written to, so an
    index is either cut with the tables or made again each turn. Cut ones cost nothing at boot.
21. **The right of `??` has to be a plain value**, not another `Option`, and `region` is a
    keyword.

*Where it is not the same.* Nothing new. `DialogueEffect.warp` is never set in the Rust, so it was
left out.

*For the phases after.* Phase 20 fills in `battle.act`, and `blood/oracle/src/play.rs` stops
taking battle turns alone. The deepest chain has 320 B to spare, so a battle's turn has to be kept as
shallow as a talk is. Phase 21 asks `dialogue.beckons` of everybody in sight. It is cheap
unless they have been spoken to this hour. When Rust is retired something has to cut the new
tables: the ground by a terrain, the shelves and the links have no maker in Blood yet.

### 20. Blood core IV: Battles

Port `battle` (Fight, Act: Inspect/Listen/Offer/Mirror/Soothe, Trust, Befriend,
Skill, Item, SwapCompanion, Speak, Flee, outcomes, and logs).

**Oracle gate.** Every battle across `tests/journey.json` and all 36 matrix
runs matches Rust turn-by-turn HP, SP, trust, outcomes, logs, `Cue`s, and saves.

**Done, 25 December 2026.** `sh blood/gate.sh` passes with the cases of phases 17 to 19 and the
new ones. It takes 45 to 77 seconds. The game, the Rust and its shells are unchanged.

*What moved.* The turns: Fight, the five acts, Befriend, the skills, the bag, whoever steps
forward, Flee, and what the creature does back. They are in `turn.blood`. `battle.blood` had how a
battle begins and is settled, and now also has the win by blows. No part of a command is
Rust's any longer: `strata.step.game` plays a whole journey by itself.

*The evidence.* 311,940 cases and 445,622 commands, with no answer that differs. After every
command Blood gives the `StepResult` and the whole save, which has the HP, the SP, the Trust, the
outcome, the log and the dice in it, and both have to be Rust's bytes. 63,507 of the commands are
turns of a battle. The replay used to break off wherever Rust took one, so the same games now make
fewer and longer cases.

| Turns of a battle | Count |
|---|---|
| `tests/journey.json`, with its beginnings and endings, and all 36 runs of the two matrices: 2,751 battles ended | 8,888 |
| Every creature met by every kind of companion, that is each distinctive with each skill it comes with, and by nobody, with everything there is to do done in turn until it ends. Battles played by chance to whatever end they come to. Battles stood at 27 edges, with everything done there | 48,203 |
| The rest of phase 19's games, which had battles in them already | 6,416 |

The edges are where the next turn decides something: one HP, Trust one short and just enough, the
last four SP, the last turn of a ward, a full party, a lead who will fall. Three are what only a
save tampered with could hold, numbers at the ends of what 32 bits can. Every line in `battle.rs`
that a log can have is said in each half of the new cases, and each of the ten reasons is given
both ways, or the oracle stops. All 591 lines of the ported files are the same in both sources.

| Budget | Limit | Measured |
|---|---|---|
| A turn of a battle, worst of 57,091 | 5 ms | 0.54 ms, which is Speak. 0.02 to 0.03 ms at the median |
| A turn of a battle, allocations | 64 | 26 |
| A turn of a battle, bytes | 16,384 B | 4,744 B |
| Any turn, worst of the gate's 44,840 in 4,056 cases | 5 ms | 2.84 ms |
| A step, allocations and bytes | 64 and 16,384 B | 5 and 1,512 B |
| Core memory, its tables included | 2 MiB | 1,507,328 B |
| Deepest chain of calls | 6 KB | 5,824 B, still a talk, with 656 B of it the gate's own. A battle's deepest is 4,832 B |
| Largest frame reached | 2,000 B | 1,976 B (`parse.thread`, at the desk alone); the library's UTF-8 check 1,808 B; ours in play 1,368 B, as before; in a battle 880 B (`battle.skill`) |
| Recursion | none | none |

The gate now holds a battle's turn to a step's 64 allocations and 16 KB. It counts one case in 11
or 13 of the new ones. The 57,091 were counted once, apart from it: the journey, all 36 runs and
both new parts, whole.

*Does it catch?* 80 small mistakes were put into scratch copies, one at a time: 74 in what the
turns say or do, and six against the budgets (a slow turn of a battle, one that asks too often and
one that asks too much, a wide frame, a pair that call each other, a chain too deep). All 80 are
caught. Three of the six had to be written again first, since they did not build or tripped some
other check than the one they were for. A copy with only a remark changed passes, in both ways of
trying them.

*What did not fit Blood's shape*, after phase 19's twenty-one:

22. **`@overflow(wrap)` covers the function it is on and nothing that function calls.** A blow's
    force is worked out in `distinctive.blood`, and trapped where Rust's wraps, though everybody
    who asked for it was marked.
23. **A fixed array has no `contains`,** though a `Vec` has.

Otherwise the battle fitted. Rust takes it out of the state for the length of a turn and puts it
back. Blood writes it where it lies, through `s.battle[0]`, and the findings of the earlier
phases held.

*Where it is not the same.* Nothing new.

*For the phases after.* Phase 21 has the whole game to show, and `battle.trust_needed` for the
view. The deepest chain still has 320 B to spare, and it is a talk's. The records of phases 18 and
19 give 1,912 B as the largest frame. Phase 19's commit, built again here, already has
`parse.thread` at 1,976 B. No console runs it, but it is 24 B from shutting the gate.

### 21. Blood core V: Seam, views, `Kept`, and whole-journey proof

Port `view`, `kept`, `json`, and `seam` (plus a Blood pilot/CLI test
instrument). Hold the eleven laws in `PLAYDATE.md`.

**Oracle gate.** All 76,550 view/event pairs across the 18 matrix runs,
`tests/journey.json` (4,315 commands), seed-42 walkthrough (1,126 turns, 12
beats, victory), and both matrices (all 5 endings) match the Rust oracle
byte-for-byte; all 10 non-picture Playdate budgets met.

**Done, 25 December 2026.** `sh blood/gate.sh` passes with phases 17 to 20, the seam, the
views, `Kept`, the Blood pilot, the laws check, and all ten non-picture console budgets. It takes
about 72 seconds. The game, the Rust and its shells are unchanged.

*What moved.* `blood/core/` gained `view.blood`, `kept.blood`, `writer.blood` and `seam.blood`.
Phase 17's finding 3 shaped `Kept`: with no shared copy-on-write, every growing part of the state
(`flags`, `sanctuary`, `standing`, `closed`, `marks`, `decisions`, `heard`, `kith`) is `priv`
with a revision count, and only `state.blood` can write it. `blood/shell/` is a headless shell
over `strata.seam` alone (`laws.mjs` enforces Laws 1, 10 and 11). `blood/pilot/` ports the
pilots and CLI runner (`--walkthrough`, `--matrix`, `--matrix --heed`, `--dump-json`, `--run`).
`blood/turns/budgets.py` plays the Arm Cortex-M7 build of `shell/` across the whole 4,315-command
journey in Unicorn, holding every answer to Rust and judging the console budgets.

*The evidence.* 312,522 cases, with no answer that differs. All 595 lines said in the ported
files are the same in both sources.

| Cases | Count |
|---|---|
| Matrix runs, 18 plain (`seen0..5`): commands / looks | 76,550 / 76,586 |
| Matrix runs, 18 `--heed` (`heeded0..5`): commands / looks | 80,481 / 80,517 |
| `walked`: `tests/journey.json` (4,315 commands), `strange words`, `accounts`, `a save refused` | 4 scripts, 8,641 commands, 5,369 looks, 65 ground, 11 saved, 7 refused |
| `looks-*`: sampled views across days, answers, ground, people, fights, wander | 283,369 commands, 168,117 looks |
| Blood seed-42 walkthrough trace replayed through `shell.wasm` | 1,126 commands, 1,127 looks |
| Blood pilot vs `strata-cli` (`--walkthrough`, `--matrix`, `--heed`, `--dump-json`, `--run`, `tests/journey.json`) | byte-identical on all 6 |

| Budget | Limit | Measured |
|---|---|---|
| A turn, median / p99 / worst of 4,315 | 5 ms | 0.306 / 2.508 / 3.967 ms |
| Core stack, runtime / static (`shell.main`) | 6,144 B | 4,608 / 5,984 B |
| Largest frame (`shell.main`) | 2,000 B | 1,808 B (`std.validate_utf8_nonascii`); ours 1,768 B (`strata.step.within_reach`) |
| Largest frame (`gate.main`, incl. desk parsers) | 2,000 B | 1,976 B (`strata.parse.thread`) |
| Journey heap | 65,536 B | 55,320 B |
| Core heap, world and graph (peak) | 2,097,152 B | 313,792 B |
| Pictures kept for the heaviest map | 8,388,608 B | 6,137,186 B |
| A step, allocations / bytes | 64 / 16,384 B | 12 / 13,400 B |
| Saving | 100 ms | 8.533 ms |
| Starting | 1,000 ms | 2.417 ms |
| Recursion (`gate.main` and `shell.main`) | none | none |

The console timings are Unicorn Cortex-M7 instruction counts at 168 MHz, two cycles per
instruction; no console was timed. The initial draft missed four budgets (`turn` 10.568 ms,
static stack 8,728 B, journey heap 97,856 B, step 81 asks / 41,880 B). Revision counts for
`sanctuary`, compact table-backed view structs, cutting flat `GRAFTS` in `decisions.blood`,
direct byte-scan `words.seek`, `@inline(never)` save/view helpers, `Vec.with_capacity`, and
unsaved `hub_row`/`node_row` caches on `Decision` brought all ten budgets inside their limits
(details in `perf/LEDGER.md`).

*Does it catch?* 47 small mistakes were put into scratch copies, one at a time, plus a
comment-only control that passed: `view`/`seam` (12), `ViewWriter` and `Session.open` (3),
every `Changed` flag in `Kept` (10), every revision-count bump in `state.blood` (7), `pilot`
(5), `laws.mjs` (3), and console budgets/frames (7: slow turn, step allocs, step bytes, journey
heap, wide frame, deep static chain, mutual recursion). Two real gate gaps showed up and were
closed: `walked` gained `accounts, seen` (covering `late` coalescing and `RunState.hear`'s
count bump alone), and `pilot_diff` now also compares `strata-cli --run befriend --seed 42`
JSON output. All 47 are caught.

*What did not fit Blood's shape*, after phase 20's twenty-three:

24. **`std.text.find` drags 1,432 B onto the stack** through `std.bytes.find` and
    `std.find_pair_slice`. A direct byte-scan loop in `words.seek` removed it.
25. **Matching `HUBS[h].anchor is .Graft { .. }` copies the 56-byte `Anchor` on every test**,
    42 times per NPC on every map. Cutting flat `GRAFTS: [Graft; M]` dropped `entities` from
    294,821 to 68,800 instructions.
26. **A manual byte-loop comparison lost to `==`**, because `std.text.cmp` uses `memcmp` (four
    bytes a step) while Blood loops bounds-check each byte.
27. **A struct holding `str` cannot `@derive(Copy)`**, range patterns (`0..=2`) are unsupported,
    `package.blood` needs `entry:` for `blood build pkg`, and an entry function returns `()`
    or `u8`.

*Where it is not the same.* Nothing new. The lists of phases 17 and 18 stand.

*For the phases after.* The core is whole: tables, world, step, dialogue, battles, views,
`Kept`, `ViewWriter`, `seam`, and the pilot all run in Blood and match Rust byte-for-byte.
Phase 22 begins the Playdate Blood shell over `strata.seam`. `shell.main`'s deepest chain is
5,984 B (160 B under 6,144 B), and `strata.parse.thread` in `gate.main` remains 1,976 B (24 B
under 2,000 B).

### 22. Playdate Blood shell I: Country renderer and all-map art tables

Port `perf/playdate/src/picture.rs` and `playdate/src/land.rs` to Blood over
`playdate-blood`; extend `scenes.mjs`/`art.mjs` from Doorstep-only to all 12
maps streamed one map at a time from flash (≤ 8 MB resident). Profile on real
console `PDU1-Y011515` against the 20 ms picture budget (informing Decision 18).

**Oracle gate.** Pixel-exact match vs Rust Arm frame dump on all 213 poses (or
a Russell-approved moving-frame tradeoff under Decision 18), 0 `MOVW`/`MOVT`,
0 `.f64`/`d16..d31`, every reachable function ≤ 2,000 B stack.

**Done, 25 December 2026.**
The Blood country renderer, all-12-map streaming art pipeline, and
`StrataBlood.pdx` device bundle pass every static, stack, law, differential,
and Unicorn Cortex-M7 emulator gate. The console was measured later the same
day, once the Mac was unlocked: neither renderer meets 20 ms. No moving-frame
tradeoff is adopted and Decision 18 remains Russell's. `crates/`, `playdate/`,
`web/`, and `perf/playdate/` are unchanged from `7bdad81`.

*What moved.*
- **`blood/picture/`** (pure library, zero `@export`s, zero `std.Unsafe`, zero
  `f64`, zero heap allocation during rendering): `picture.blood` is an exact
  single-precision port of `perf/playdate/src/picture.rs` (flat `@repr(C)`
  `Canvas` 158,244 B, flat 1D `PAPER_BITS: [u8; 896]`, exact trig/rounding/hash
  and all passes `begin`/`mix`/`ground`/`blocks`/`stands`/`outline`/`develop`/
  `figures`/`draw_all`). `land.blood` stages the `STM1` per-map binary format
  (`begin_stage`, `stage_one`, `finish_stage`, `prepare`, `planks_from`,
  `actor_portrait`, `asks_code`, `abilities_mask_from`) using `strata.seam`
  types alone. `picture_tests.blood` adds 4 unit tests (40/40 Blood tests).
- **`blood/picprobe/`**: `@export("pic_*")` wrappers and `picprobe.main` for
  Unicorn verification and `blood/frames.mjs` (named without an underscore to
  match `frames.mjs`'s prefix regex without editing it).
- **`blood/playdate/`**: `art.mjs` generates all 12 standalone `STM1` map
  tables (216-byte header, ability blocked/cleared variants on `grown`, `stone`,
  and `deep`, 5 plank variants on `shallows`, 16-angle cuts, 48-angle NPC
  bitmasks from `web/views/*.png` covering static `N` and dynamic `POSTS` from
  `blood/core/prose.blood`, traces `ringed_stone`/`letters`, props
  `table`/`stall`, dynamic sigil/bar paints), `manifest.json`, and `poses.bin`
  (213 poses with Rust FNV-1a 32-bit hashes). `verify.py` drives Unicorn
  Cortex-M7 `rust-dump` and `verify` modes. `gate.sh` runs the whole Phase 22
  gate end-to-end. `build.sh` builds `StrataBlood.pdx` over pinned
  `kubukoz/playdate-blood` (`f46b99d8e744077fa4fadec8e605097d991db24d` in
  `blood/package.lock`) with post-link `MOVW`/`MOVT`, `.f64`/`d16..d31`,
  `.su` ≤ 2,000 B, and call-graph recursion guards. `src/main.blood` holds a
  flat `@repr(C)` `Game` (6,720,408 B, zero `Vec`/`Bytes`/`Unsafe`, zero C
  shims) that streams each map for the 213-pose Phase A check and runs the
  98 poses of Phase 15's Doorstep sweep in Phase B. `profile.py` runs it over USB
  and sums it up.

*All-12-map art tables (flash: 35,962,572 B / 34.30 MB; max `grown.bin`: 6,486,348 B / 6.19 MB ≤ 8 MB).*

| Map | Bytes | MB | Actors | Plots | Skins | Stands | Models | Ability |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `doorstep` | 3,085,164 | 2.94 | 3 | 49 | 2 | 112 | 10 | 0 |
| `doorstep_pier` | 2,170,384 | 2.07 | 1 | 28 | 2 | 53 | 6 | 0 |
| `shallows` | 5,701,072 | 5.44 | 11 | 120 | 5 | 948 | 13 | 0 |
| `cottage` | 971,544 | 0.93 | 2 | 10 | 5 | 11 | 6 | 0 |
| `cairn_study` | 880,568 | 0.84 | 1 | 12 | 4 | 9 | 6 | 0 |
| `grown` | 6,486,348 | 6.19 | 6 | 96 | 5 | 1,622 | 17 | 1 |
| `conservatory` | 1,286,832 | 1.23 | 2 | 8 | 4 | 63 | 8 | 0 |
| `stone` | 3,425,476 | 3.27 | 6 | 82 | 4 | 599 | 12 | 2 |
| `loom_vault` | 1,888,868 | 1.80 | 3 | 46 | 3 | 113 | 9 | 0 |
| `deep` | 3,835,340 | 3.66 | 8 | 97 | 3 | 895 | 11 | 3 |
| `sky` | 3,811,536 | 3.63 | 7 | 99 | 2 | 917 | 14 | 0 |
| `quiet_rim` | 2,419,440 | 2.31 | 4 | 113 | 3 | 445 | 11 | 0 |

*Evidence — kept strictly separate.*

1. **Static device build (`StrataBlood.pdx`, `build.sh device`):** `pdex.elf`
   `.text` 1,346,532 B, `.data` 528 B, `.bss` 456 B (**1,347,516 B** total);
   `pdex.bin` **450,942 B**. **0** `R_ARM_THM_MOV[WT]` relocations; **0**
   `.f64`/`d16..d31` instructions. Call graph: **2,133 reachable fns, 0
   recursion**, deepest chain **6,552 B**. Largest frame reached: **1,408 B**
   (`strata.step.on_the_ground`). The 1,816 B of `std.rt.print_f64` was put here
   as the largest reached, and is the largest compiled. On `picprobe.main`
   (`frames.mjs`): **638 fns**, max **272 B** (`picture.blocks`), deepest chain
   **544 B**, which missed the live path (see the review below).
   `node blood/laws.mjs shell picture playdate/src`:
   ok (`core_files: 35`).
2. **Unicorn Cortex-M7 emulator counts (2 cy/instr, 168 MHz — NOT console speed):**
   `scenes.bin` **213/213 exact** and all 12 streamed `STM1` maps **213/213
   exact** vs the frozen Rust Arm dump (**0 byte diffs, 0 bit diffs** across
   2,658,240 B).

   | Emulator metric (213 poses) | Rust Arm | Blood Arm |
   |---|---:|---:|
   | Total median / p99 / worst instr | 2,072,169 / 3,460,221 / 3,980,485 | 3,763,416 / 6,813,516 / 8,336,892 |
   | Total median / worst ms (2 cy/instr) | 24.67 / 47.39 ms | 44.80 / 99.25 ms |
   | `blood_land_draw` med / p99 / worst instr | — | 3,814,402 / 6,872,817 / 8,414,670 |
   | `mix` med / p99 / worst instr | 12,734 / 12,734 / 12,734 | 13,925 / 13,925 / 13,925 |
   | `ground` med / p99 / worst instr | 593,220 / 1,169,803 / 1,381,840 | 854,236 / 1,297,448 / 1,485,570 |
   | `blocks` med / p99 / worst instr | 246,303 / 416,284 / 433,847 | 445,712 / 896,694 / 1,088,006 |
   | `stands` med / p99 / worst instr | 394,318 / 1,618,370 / 1,755,964 | 669,940 / 2,663,078 / 2,958,505 |
   | `outline` med / p99 / worst instr | 258,659 / 722,720 / 835,620 | 668,050 / 1,947,127 / 2,299,063 |
   | `develop` med / p99 / worst instr | 130,594 / 130,594 / 130,594 | 216,920 / 216,924 / 216,924 |
   | `figures` med / p99 / worst instr | 101,691 / 1,537,492 / 2,058,631 | 238,015 / 3,569,424 / 5,110,241 |

   Notice Blood executes ~1.82× Rust's median instructions (and ~2.09× worst) on
   the unoptimized direct port, before real-hardware measurement or any
   Decision 18 choice.
3. **Real hardware (`PDU1-Y011515`, Playdate OS 3.1.2):** the first try found the
   Mac locked, and macOS does not mount a disk then. Russell unlocked it and ran
   `5d3511c`'s build at 07:06. That run is
   [console-phase22-first.tsv](perf/console-phase22-first.tsv). The review below
   put right what it timed and how it was labelled, and ran that build
   ([console-phase22.tsv](perf/console-phase22.tsv)). `render` is mix to figures
   and the present, as in phase 15, in ms:

   | Console, `render` | Frames | min | median | p99 | worst | Over 20 ms |
   |---|---:|---:|---:|---:|---:|---:|
   | First run, at rest | 71 | 36.029 | 62.813 | 110.489 | 117.619 | 71 of 71 |
   | First run, all poses of the journey | 213 | 36.029 | 61.618 | 110.489 | 117.619 | 213 of 213 |
   | Reviewed, at rest | 71 | 32.188 | **56.486** | 93.571 | **97.608** | 71 of 71 |
   | Reviewed, all poses of the journey | 213 | 32.188 | 55.978 | 93.571 | 97.662 | 213 of 213 |
   | Reviewed, moving Doorstep sweep | 95 | 30.106 | 57.524 | 79.272 | 79.773 | 95 of 95 |

   Russell's headline from the first run is without the present: at rest 61.47
   median and 116.99 worst, the Doorstep at rest 53.05, and medians at rest of
   21.382 for `stands` and 17.176 for `ground`. All of it comes out of the file
   again. The worst frame of that run was in the sweep, 118.79 (120.349 with the
   present).

   Rust and Blood from the same save and the same places, in ms:

   | Doorstep | Rust, phase 15 | Blood, reviewed | |
   |---|---:|---:|---:|
   | `bench_rest` | 36.103 | 42.383 | 1.17× |
   | `bench_step` | 39.070 | 47.300 | 1.21× |
   | `bench_turn` | 38.589 | 48.082 | 1.25× |
   | sweep, moving, median | 44.795 | 57.524 | 1.28× |
   | sweep, moving, worst | 62.016 | 79.773 | 1.29× |

   Setting 53.05 beside Rust's 49.026 understates that. The second is a median of
   19 frames of the opening and not the same picture. The emulator's 1.82× counts
   instructions, and is not time. Per map and per pass:
   [perf/LEDGER.md](perf/LEDGER.md).

*Does it catch?* **26 / 26 mutations caught** in scratch copies, plus a
comment-only control that passed: 14/14 `picture.blood` pixel mutations (mix,
ground tide, ground grain, blocks wall top, blocks trunk radius, lay unsigned
depth, draw_shade, upright dark shading, outline depth gap, `PAPER_BITS` flip,
yaw slip, figures enlarge mask, figures weight threshold, `atan2` polynomial
constant), 7/7 `land.blood` pixel mutations (omit busy mark, omit barred door,
break ability toggle, break planks floor, omit chest shelf lift, NPC near dist
`<= 1`, reverse figure depth sort), and 5/5 guard mutations (art > 8 MB cap,
`std.f64.sqrt` link error, > 2,000 B stack frame, mutual recursion, Law 11
violation). Separately, the `objdump` VFP regex guard was confirmed to reject
an assembled `vcvt.f64.f32 d1, s0`.

*What did not fit Blood's shape*, after phase 21's twenty-seven:

28. **Workspace requirement for `.Path` deps.** `blood/playdate` cannot stay
    outside `blood/workspace.blood` while referencing `../core` and `../picture`;
    adding `"playdate"` to `blood/workspace.blood` and locking
    `blood/package.lock` resolves both path and pinned git deps cleanly.
29. **Flat `@repr(C)` contract on `@export`.** `pd_game_start` /
    `pd_game_update` reject `Game` containing `Bytes`/`Vec`. Embedding
    `map_buf: [u8; 6553600]` directly in `@repr(C) Game` (using `let g = Game { ... }`
    without `Box.new` in unreachable `strata_pd.main` to stay under Blood's
    16 MB frame limit) keeps the cartridge zero-`Unsafe` and zero-C-shim.
30. **`@export` root calling restriction (`service_wiring`).** Once a
    dependent package enables `allow_ffi: true`, `blood check` rejects calling
    `@export` functions from Blood inside dependency packages. Moving Unicorn
    probe exports to `blood/picprobe/` (mirroring `blood/gate/`) leaves
    `blood/picture/` a pure library with zero exports. (And `frames.mjs` strips
    `^blood\$(?:\w+_(?=\w+\.))?`, so probe package names avoid underscores.)

*For the phases after.* Phase 23 builds the full playable Playdate Blood shell.

#### Review of phases 14–16, 21 and 22 (25 December 2026)

Claude read what Neon had made and derived its numbers again, on the Mac, in the
emulator and on the console. The ports hold: no pixel, look or save differed, and
every budget table came out as written. What failed was mostly around them:
checks that could not fail, and labels that said more than had been looked at.

*Derived again, and as recorded.* Phase 21's gate: 312,522 cases, 76,550 seen
commands and 80,481 heeded, the nine budgets and every size. Phase 17's 73,808, at
its own commit. Phase 22's gate: 213 poses exact twice over and the instruction
table. Phase 14's 66 `MOVW`/`MOVT` pairs, at its commit, with the code where the
crash log has it. Phase 15's frame, pass, boot and heap numbers from its raw log,
and its save, still on the console and still the browser's bytes. Phase 22's
first console run from its rows.

*Wrong, and put right in source.*
1. The probe's `MOVW`/`MOVT` guard read a build that keeps no relocations, so it
   could only pass. `guard.sh` serves both builds and fails with nothing to read.
   Its answer is still 0.
2. The probe's stack check followed 638 functions and never `prepare`, since
   `picprobe.main` is sure to fail before it gets there. It follows the exports
   now: 1,821 functions, deepest chain 5,968 B of 6,144.
3. **The live path had never been compared.** The gate drew what the browser had
   staged. `picture.land.prepare`, which phase 23 will use, took its heading from the
   renderer's short sine: 0.99984 for a quarter turn, where the browser and the Rust
   shell have 1. It is exact now. All 213 poses and the 98 of the sweep go from a
   save through the seam, and every byte staged and every pixel drawn is held to the
   browser's view and to the Rust renderer.
4. "Every row's `hash_ok` = 1" was true of the file and not of the frames. The 98 of
   the sweep and the 13 map rows had been held to nothing and wrote 1 all the same.
   Now all 311 are held to a hash on the console, and all are right.
5. The sweep was not like for like. Rust had been timed after the opening's first
   battle and Blood where a new game starts, with Fern in the way: `figures` 6.875 and
   not 1.967. `render` left out the present, and `mix` had `begin` in it.
6. `profile.py` stopped at `shutil.copy2`, which brings along the `arch` flag that the
   console's disk gives a file. macOS does not let one set it. It copies bytes now and
   compares them. The copy that failed was done again on the same file on the same
   disk, and three whole runs since have ended clean, with nothing left behind.
7. The Rust shell drew Lophius at (9,13) after the opening had moved him to (11,15).
   This is a fix to the oracle's shell and not to its renderer. The evidence is in
   its commit: from the same save, facing south, it drew no frame that the game has.
8. The Rust shell's save swap could lose the journey. Power that goes between its two
   renames left it only as `old.tmp`, which nothing read. `sh playdate/build.sh save`
   cuts a save off at each step: one of 12 was lost, and now none. Phase 23 should
   keep both halves of that.

*Wrong in the records, and put right.* Phase 15's sweep starts at 24.9 ms and not 36,
so 16 to 40 frames a second. Phase 21's walkthrough is in its totals already and
not to be added. The console's log has `Game` at 6,720,408 B, not 6,720,440.

*Worth knowing for phase 23.* **The same renderer can differ by a tenth from one build
to the next.** `picture.blood` is the same in both console builds, and the median went from
61.6 to 56.0 ms and the worst from 117.6 to 97.7. Run again, each build comes within
1% of itself at the median and the worst. In the slower one `floor_i32`, `ceil_i32`,
`min_i32` and `min_f32` are called from the inner loops, 39 times over, and in the
faster they are inlined. Nothing says which it will be. So a change to the picture
wants two builds timed on one day, or those four held inline. And the deepest chain
is opening a save, 5,992 B in the cartridge, before phase 23 puts anything above it.

*Which engine did what in phase 21.* Its records name none. The job's log has Claude
from 01:46 to 02:05, when its limit ended it: the first draft of the core's views,
`Kept`, the seam and the writer, the first Blood shell, the oracle's `watch`, the
gate's looking part, and `turns/` with a first run of the budgets, some of them
missed. Neon had the rest until 02:50: the tuning that met them, `strata-pilot`,
`laws.mjs`, the mutations, the records and all four commits. A line of code cannot be
told by its commit.

*Not derived again.* The mutation counts of phases 21 (47) and 22 (26): neither
harness was kept. Eleven of my own on the picture and its staging: ten were caught
and one changes nothing that can be seen. Three of those ten got past the first form
of the live check. The 234 double-precision instructions of phase 15: phase 14's
build has 37, and the one between was not built again. The emulator is the only
witness to the core's turn times.

*Still owed, and Russell's.*
- Decision 18.
- The README's first line says the game is written in Blood. `llms.txt` and the same
  README further down say Rust, which is what ships until phase 24.
- The console has phase 15's `Strata.pdx`, without items 7 and 8.
- Crank feel and dither crawl, from phase 15.

### 23. Playdate Blood shell II: Full play, one-frame UI, crank, saves, and sound

Full Blood shell over `playdate-blood` replacing the Rust shell:
`PLAYDATE.md` button/crank mapping; **one-frame UI** keeping the picture visible
with dialogue seated beneath it (fixing Phase 15's console defect — Russell,
2026-12-24 22:15: talking must not become a separate navigation screen);
spatial battle frame with page-turned log; page-turned Journal/Company/Bestiary
with crank page turns; the 4 missing font glyphs (`—`, `×`, `·`, `→`) added to
the bitmap font; overwrite-safe browser-format JSON saves via `playdate.Files`
(preserving the Phase 15 `old.tmp` backup-and-rename fallback); 3-item system
menu (`Save`, `Sound`, `Still`); Phase 16 launcher card; and the 11 sound cues
(then the score).

**Oracle gate.** Hardware + Simulator full opening and multi-map save
round-trip byte-identical to the Rust oracle, 0 heap leaks across sweeps,
Russell hands-on sign-off on crank feel and LCD dither crawl.

**Built, 25 December 2026. Not yet played on the console.**
The whole game is in Blood on the Playdate, as `StrataPlay.pdx`. Every gate that a Mac
can hold is open, and in the emulator the console's own code plays the whole journey and
writes the Rust's saves. **The hardware half of the gate is still open:** both bundles are on
the console, byte for byte, and the rehearsal has not run there. `crates/`,
`playdate/`, `web/` and `tests/` are unchanged from `82da118`, and no moving-frame tradeoff is adopted.

*What moved.*
- **`blood/play/`** is the shell, a library that reaches the game through `strata.seam`
  alone. `blood/cartridge/` has the console's entries and the menu (Save, Sound, Still), and
  never names the game. `blood/rehearsal/` is the same shell played by itself.
- **One frame.** The country stays up under talk. The box is seated at row 152 with four lines
  to a page, and the picture stands 46 rows higher while it is there, so that who is
  speaking is not behind it. A battle has its stage, three lines of log that turn, and one strip,
  in which Act, Item and Swap open. An ending is seated like talk. The book has the
  screen to itself: Journal, Company, Bag and Bestiary, turned by the crank.
- **Three of the four glyphs were missing, not four.** The SDK's Roobert 10 Bold has the em
  dash. `×`, `·` and `→` are drawn into the font at the build, with `▲` and `▼`.
- **Saves** are the browser's own bytes, with both halves of phase 15's swap: `old.tmp` stands
  in where a rename will not write over, and is looked for when a save is opened.
- **Sound.** The eleven cues, then the score after `web/strata-score.js`, held to it phrase by
  phrase. The web's bed of tide noise is left out.
- **The card** is phase 16's, without the wordmark, as phase 640 left it.
- **The core opens a save on less stack:** 4,356 B by the core gate and not 5,992. Nothing it
  answers has changed.

*Checked, by kind of evidence.* Numbers are in [perf/LEDGER.md](perf/LEDGER.md).
- **On the Mac, with no window.** All 4,315 commands of `tests/journey.json` by 8,147 presses of the
  buttons, over 12 maps to victory. All 142 saves are read back from the disk, played on from, and are
  the Rust's bytes, as are 43 more sums. Nothing is left on the heap after each of 15 sweeps.
  Twelve power cuts on two kinds of disk lose nothing. 144,000 presses at random from six
  browser saves meet every action, and each of 24 saves opens as it was put away.
- **In the emulator,** the console's own code: the same saves, the same pictures, 0 bytes left
  over, and 5,744 B of stack at the deepest of about 10,000. It gives no time.
- **In the Simulator,** one whole run has the same 142 saves and 43 sums and leaks nothing. Other
  Simulators of this phase were open at the time and share its data folder, so it wants
  one more run alone. It came before a last fix to how a long notice is set.
- **On the console,** only that every file copied reads back the same, and that phase 15's
  `Strata.pdx` and its save are as they were.

*Does it catch?* **22 mistakes were seeded in scratch copies.** The gate as first written let 3
past: the head not settling between two ways, A reaching the way of the last step and not the
way she looks, and the pages of talk not turning back. It was made to see each, and catches
all 22.

*Found by playing it.* The last page of a log had one line and no company. Creatures stood
behind the box. A notice 722 pixels wide ran off the screen, which random presses found. All are
fixed, and the gate holds the words of every screen to the screen.

*What did not fit Blood's shape,* after phase 22's thirty:

31. **Exports live only in an entry's own package.** So the shell is a library, with two
    small entries over it, and the law check cannot follow the cartridge's: it never names the
    seam. `build.sh` holds that it never names `strata.` at all.
32. **The frame limit counts a literal by the order of its fields.** `main`'s `Game` passes with
    the big `stage` last and is refused with it anywhere else.
33. **Small readers are inlined into one large frame.** `read_run` came to 2,152 B. The
    save's readers are held apart with `@inline(never)`.
34. **`Vec.take` and `Vec.remove` raise.** An index already known to be good still wants a `catch`.

*Still owed.*
- **The rehearsal on the console:** eject PLAYDATE in Finder, unlock the console, and run
  `python3 blood/play/console.py play`, and then `fetch`, which puts the disk away as it was.
  Since 27 December 2026 the cartridge is
  [no longer there](docs/spdd/2026-12-27/PLAYDATE-CLEANUP.md), so run `rehearse` in place of both.
- One run of the rehearsal in the Simulator alone.
- **Russell's hands on it:** the feel of the crank, and the crawl of the dither.
- Decision 18. A step still draws one picture, and nothing glides.
- The web's "→ name" by a gate, which the bar here does not have.

### 24. Blood to WASM behind the web shell

Compile the Blood core to `wasm32-unknown-unknown` exporting the exact
`web/strata-wasm.js` ABI. Swap it in behind the existing plain HTML/CSS/JS web
shell. **Retire `crates/strata-wasm` only once the entire battery passes whole.**

**Oracle gate.** Full `node --test tests/*.test.js` (234+ tests, all 67 rest
views pixel-exact), `tests/journey.json`, legacy saves, and `perf/LEDGER.md`
size/speed comparison against Rust Wasm.

**25 December 2026 · main, from `aa6330d`.** The browser now plays the Blood core
that the Playdate cartridge plays. The one file changed in `web/` is `strata.wasm`.
The loader, screen, controls, storage keys, journey and rest pictures stand as they were.

*What moved.*
- `blood/core/command.blood` reads the browser’s commands at the seam with the same
  JSON reader as a save. `blood/browser/browser.blood` keeps one session per instance,
  its view writer, events and save. A refusal leaves the journey and the last reply alone.
- `abi.c` keeps the handle and the addresses and lengths for JavaScript, and passes
  allocations and frees to Blood. The module takes no imports. `sh build-wasm.sh`
  builds just the two Blood packages and the glue, with no Playdate checkout.
- `tests/wasm.test.js` holds the loader contract, including both halves of the seed,
  opening before init, legacy saves, failed reads and play across a reload. Give it
  `STRATA_ORACLE` to hold each reply and save to Rust (see `blood/README.md`).

*How it was held.*
- In the two Wasms, **4,315** commands of `tests/journey.json`, every view, event reply
  and save alike, with **45** reopens. Separately, replaying the Blood pilot’s walkthrough
  and the CLI’s 36 matrix traces through both modules gave **158,157** matching views
  and event replies and 37 matching final saves. Seed 42 won in **1,126** turns at
  **12** beats. Both matrices found all five endings.
- Ten mistakes in scratch builds, ten caught. A shift by 31, the wrong return before
  init, the wrong UTF-8 error, a changed load event, an empty turn reply, Move taken
  for Interact, Select for Lead, a short view, the view for the save, and a command
  with trailing junk accepted.
- The Blood core, picture and play gates passed, as did the **544** tile and **258,404**
  path comparisons. The console work left open in phase 23 stays open.
- **237/237** Node tests in Chrome and Node with the files run serially, **67/67**
  rest pictures pixel-exact. Two motion checks missed their frames in the parallel
  run. Both passed serially on the parent and on Blood. **153** Cargo tests passed.
  Only then did `9f513f6` retire `crates/strata-wasm`. The Rust core and CLI stay.
- [The ledger](perf/LEDGER.md) records both builds. At gzip 9 the browser pays
  **37,823 B** more. Opening went from **15.22 to 18.47 µs**, a step including the
  written view from **11.34 to 6.92 µs**.

### 25. Design parity: Playdate considerations folded back into web

Unify presentation and navigation across Playdate and web so both platforms
deliver one game experience. **Phase 16 audit of the web shell**
(`web/strata-app.js`, `web/strata-dex.js`, `web/strata-pad-panel.js`):

| Mode | Current web shell | Current Playdate Rust shell (oracle) | Unified target (Blood Playdate + web) |
| --- | --- | --- | --- |
| **Overworld** | Single-frame: canvas picture + top bar + seated toast (`renderOverworld`, `renderBar`, `renderToast`). | Doorstep picture only (`land::show`); no top bar in country view. | One frame on both: country picture + slim top bar + seated toast. |
| **Dialogue** (overworld, crossing, battle `Speak`) | Keeps picture behind (`renderDialogue`), **but** long prose/choices grow `bh` up to `178/320` px and shrink font (`r` down to `1.05`) instead of page-turning. | **Defect (Russell, 2026-12-24 22:15):** wipes to a separate full-screen text page (`page(&d.speaker)`); loses the country/battle picture. | Picture always visible above; fixed-height seated box beneath with **page-turned prose** and max-4 paged choices. Never a separate navigation screen. |
| **Battle** | Spatial stage above, **but** battle log grows up to `140/320` px over the plinth instead of page-turning; submenus (`act`/`item`/`swap`) stay in the foot strip. | Wipes to a text menu with portrait (`page(...)`) and 2-column action list. | Unobstructed spatial stage above; fixed-height page-turned log + foot action strip beneath (sub-actions stay in-strip). |
| **Menu** (Party, Bag, Journal, Bestiary) | **Major defect:** blanks canvas and mounts a vertically scrolling HTML DOM overlay (`#strata-menu-panel`). `menu_tab === 2` (Bestiary) is a dead count-only stub (`seen_count/64`). | Full-screen 1-bit `book()` with Left/Right + crank switching 3 pages (Journal, Company, Bestiary), Up/Down cycling entries. No Bag page. | In-frame, **page-turned** 1-bit book pages (no vertical scrollbars inside the frame); Left/Right turns pages (crank on Playdate); unified A/B/D-pad grammar across Party, Bag, Journal, and Bestiary. |
| **Bestiary** | Separate `<dialog id="strata-dex">` with its own scrollable DOM, search input, card view, chart view, and Escape stack (`strata-dex.js`). | Read-only entry inside `book()` (`page === 2`), portrait + field note. | Integrated page-turned Bestiary inside the shared book grammar (web may keep instant filter/zoom outside the play cursor as a progressive enhancement while remaining strictly read-only). |
| **Settings / Controller** | Third separate scrollable `<section id="strata-pad-panel">` with HTML radio forms (`strata-pad-panel.js`). | 3-item system menu (`Save`, `Sound`, `Still`). | Compact in-frame settings matching Playdate's 3 items plus web-only `Controller` and `Full Screen`, page-turned with no scrollbars. |
| **Title & Ending** | Single-frame canvas + floating plate + seated foot strip (`renderTitle`, `renderVictory`). Ending text shrinks slightly at phone reading scale instead of paging. | Title works; no ending screen yet. | Identical single-frame composition; page-turned ending prose when needed at small reading sizes. |

Preserve keyboard, touch deck, gamepad, `#strata-live` and `L` (eye = ear fog
parity), reduced motion, light/dark/auto theme tokens, and the WebMCP state
layer (`webmcp.js`).

**Oracle gate.** Desktop + phone (390/320) screenshots in light and dark themes,
zero overflow, all 67 rest views pixel-exact, `tests/fog.test.js` eye=ear
parity, Bestiary strictly read-only, zero save drift.

**25 December 2026 · main, from `4b9534a`.** The browser took the book and
the measure of a page from `blood/play`. The audit above describes the two
earlier shells. Phase 23 had already brought the country and the stage to
the Blood cartridge. No change here to either core, the Wasm or the cartridge.

| Surface | Where it came to rest |
| --- | --- |
| Country | The picture, its narrow bar and a toast at the foot. The web kept its eye, its free turns and L. |
| Talk | On the road, in the crossing and in Speak the picture stays up. Four rows below it. An answer stays together, at most four to a page. The type keeps its size. |
| Battle | Three rows of log below the stage. Read on before acting. Act, Item and Swap change the strip at the foot. Speak keeps both creatures in place. |
| Book | Journal, Party (Company on the console), Bag, Bestiary. Left and Right turn sections as the crank does. Up and Down turn entries, A reads on or opens the actions, B backs out. The canvas draws the paper, tabs and foot. The entries and map sit on it without a scrolling panel. |
| Bestiary | The book’s own page, also at hand with B on the keyboard. Eight to a leaf, then the portrait and note, facts and chart. The filter stays. The journey hears nothing. |
| Settings | Save, Sound and Still. On the web, Controller and Full Screen as well. Layout, touch and four bindings at a time beside the drawing. The system’s reduced motion takes precedence. |
| Title and last words | One frame each. The name above the portrait and a row of journeys below. The last words turn beneath the picture. The web keeps the plinth, tide, statistics and seed. |

*What counts as a turn.* Every command costs one, even `MenuTab`. As on the
cartridge, opening the book and turning its pages are the shell’s own business.
A change of lead sends just Lead. The seam still takes the old commands, and
a journey put away in the old menu still opens there. WebMCP sees the open
page. Still lives in `strata-still`, beside the other preferences.

*How it was held.*
- `tests/parity.test.js` takes a six-answer conversation, a long log and an
  ending out of the journey. It reads the actual lines at three widths and
  checks their size, seat, order, the answer chosen and the save. The stage
  holds through Speak and the three submenus. Late in the journey the deck
  turned **98** Journal entries, **39** in company and Sanctuary and **10**
  in the bag. No turn spent. The change of lead matched Blood byte for byte.
- **12** mistakes in scratch copies, **12** caught. A raised seat, five rows,
  smaller type, the log across the stage, too many lines at the end, Speak
  losing the battle, a turn spent reading, another turning the book, a command
  on opening the Bestiary, sixteen to a leaf, a skipped controller page and
  Still left off.
- **243/243** Node tests, files run serially with Chrome. **67/67** rest
  pictures pixel-exact, fog by eye and ear, all eighty cards and the chart.
  Under `/strata/`, all three pages on desktop and at **390** and **320**
  in light and dark. No overflow or console errors. Checked theme persistence
  and reduced motion.
- **4,315** commands, every view, event reply and save alike in Rust and
  Blood Wasm, **45** reopens. The direct Chrome replay and the replay by
  registered WebMCP tools both reached The Chord Held at **4,314** turns.
  The latter used a test host for `document.modelContext`.
- **153** Cargo tests. Seed 42 won in **1,126** turns at **12** beats.
  **18** runs each way, all five endings in each matrix. Blood build #609f4152,
  **51** tests, core, picture and play gates open. Both sets of **213**
  poses exact. **142** saves read back in each of the Mac and Arm rehearsals.

Phase 23’s hardware rehearsal, hardware saves and Russell’s crank and LCD
dither sign-off stay open. The shared budgets and live interchange are phase 26.

### 26. Shared console budgets and cross-platform save interchange

Enforce `PLAYDATE.md`'s budgets as shared law across both Blood Playdate and
Blood WASM, and prove live save interchange between browser `localStorage`
(`strata-save-v1`) and Playdate `/Data/com.rastreus.strata/journey.json`.

**Oracle gate.** Cross-platform save round-trip byte-identical across Act I,
Act II, Act III, and endings; all budgets green; full verification battery
clean.

**25 December 2026 · main, from `4df394a`.** The Blood arc closes here. One
budget table (`perf/budgets.json`, parsed verbatim against `PLAYDATE.md` by
`perf/budgets.py`) now governs both shipping Blood builds, and live save
interchange between browser `localStorage['strata-save-v1']` and Playdate
`/Data/com.rastreus.strata/journey.json` is proven byte-identical across both
directions on Mac host and Cortex-M7 Unicorn. No budget number in `PLAYDATE.md`
changed, and `web/strata.wasm` is unchanged.

*What moved.*
- `perf/budgets.json` holds the eleven `PLAYDATE.md` budgets.
  `blood/turns/budgets.py`, `blood/frames.mjs`, `blood/playdate/art.mjs`,
  `blood/playdate/verify.py`, and `perf/playdate.py` all read from it.
- `blood/browser/probe.c` wraps `malloc`, `calloc`, `realloc`, `free`, and
  `posix_memalign` (excluding host `wasm_alloc`/`wasm_dealloc` scratch) using
  the same 8-byte aligned + 8-byte header accounting as `blood/turns/heap.c`.
  `blood/browser/budgets.mjs` verifies `web/strata.wasm` rebuilds
  byte-identically, scans shadow-stack frames (handling padded LEB128), paints
  the runtime shadow stack, replays all 4,315 commands (3,365 road steps),
  measures `web/strata-country.js` caches on `grown`, and times moving turn
  frames in headless Chrome.
- `perf/budgets.py` checks `perf/budgets.json` against `PLAYDATE.md`'s markdown
  table verbatim, prints one 11-row table across Blood Playdate and Blood WASM,
  writes `perf/p26-budgets.json`, and keeps Phase 22 real hardware data separate.
- `blood/play/interchange.c`, `blood/play/arm_interchange.py`,
  `blood/play/interchange.sh`, and `tests/interchange.test.js` drive the real
  `blood/cartridge` against real filesystem `Data/com.rastreus.strata/` (both
  Playdate OS 3.1.2 non-overwriting `rename` and POSIX overwrite), against
  Cortex-M7 Unicorn RAM (`over = false`), and against live headless Chrome
  `localStorage['strata-save-v1']` under `/strata/`.

*Shared budget table outcome* ([perf/p26-budgets.json](perf/p26-budgets.json),
[perf/LEDGER.md](perf/LEDGER.md)). **Blood Playdate: 10/11 MET, 1 MISS.
Blood WASM: 9/11 MET, 2 MISS.**

| Budget | `PLAYDATE.md` | Blood Playdate | Blood WASM |
|---|---:|---|---|
| The country, in a moving frame | 20 ms | **MISS** 44.80 med / 99.25 worst ms (2 cy/instr) | **MET** 1.10 med / 11.30 worst ms (142 frames) |
| A turn (worst) | 5 ms | **MET** 0.306 med / 3.966 worst ms | **MET** 0.0042 med / 0.0875 worst ms |
| Stack, the core at its deepest | 6,144 B | **MET** 4,608 rt / 5,984 static B | **MET** 4,152 B (load; step 3,952 B) |
| Stack, any one function | 2,000 B | **MET** 1,808 B (`std.validate_utf8_nonascii`) | **MET** 1,440 B (fn 177) |
| Heap, a journey | 65,536 B | **MET** 55,320 B | **MISS** 248,952 B max live |
| Heap, core with world and graph | 2,097,152 B | **MET** 313,792 B peak | **MET** 1,376,256 B linear (258,528 B heap peak) |
| Heap, pictures kept to hand | 8,388,608 B | **MET** 6,486,348 B (`grown.bin`) | **MISS** 30,767,729 B (grown, uncompressed) |
| A step along a road, allocations | 64 | **MET** 12 asks | **MET** 7 med / 17 worst asks |
| A step along a road, bytes | 16,384 B | **MET** 13,400 B | **MET** 1,136 med / 13,720 worst B |
| Saving | 100 ms | **MET** 8.533 ms | **MET** 0.0353 ms (cold 0.530 ms) |
| Starting | 1,000 ms | **MET** 2.417 ms | **MET** 0.0282 ms (cold 3.455 ms) |

Miss by miss (none weakened; acceptance is Russell's call under Decision 18):
- **Playdate `frame_ms` (MISS):** 44.80 med / 99.25 worst ms at 2 cy/instr in
  Unicorn. Real hardware (`PDU1-Y011515`, OS 3.1.2, `perf/console-phase22.tsv`,
  separate evidence kind) measured 32.188 min / 55.978 med / 97.662 worst ms
  over 213 journey frames.
- **WASM `journey` (MISS):** 248,952 B max live vs 65,536 B, because `Host`
  holds `ViewWriter`'s ten cached JSON sections plus the view, events and save
  buffers for JavaScript across calls.
- **WASM `pictures` (MISS):** 30,767,729 B vs 8,388,608 B on `grown`, because
  `web/strata-country.js` keeps uncompressed `Float32Array` cuts and
  `Uint16Array` summed-area creature views (`PLAYDATE.md` Risk #2).

*How it was held.*
- **Live interchange (`tests/interchange.test.js`, 4/4):** byte-identical
  round-trips across 12 checkpoints (Act I: `i=11, 35, 246`; Act II:
  `i=711, 1306, 1799, 2354, 2905` covering 0–4 chimes plus mid-dialogue and
  mid-battle; Act III: `i=4062, 4311`), Playdate-originated journey into Chrome
  and back, all five endings (`The Chord Held`, `The Struck Bell`, `The Tide on
  Loan`, `The Open Quiet`, `The Traded Quilt`) across both `Victory` and
  `ContinueAfterVictory`, and legacy `map_revision` / `heard` migration with
  Playdate `old.tmp` power-cut recovery. Every overworld checkpoint also proved
  true continuation forward on Playdate (`A,<move>,SAVE`), reload into fresh
  Chrome, continuation forward in Chrome, and reload back on Playdate,
  byte-identical to `web/strata.wasm` with zero leftover `new.tmp`/`old.tmp`.
- **Cortex-M7 Unicorn interchange (`blood/play/interchange.sh`):** all 5
  checkpoints (`act1_doorstep` 3,512 B, `act2_grown` 6,545 B, `act3_quiet_rim`
  22,334 B, `ending_chord` 25,645 B, `ending_continue` 25,647 B) byte-identical
  with `disk.over = false`, max stack **5,412 B** (≤ 10,000 B).
- **18/18 mistakes caught** in scratch copies (plus a comment-only control that
  passed): 10 budget mutations (`budgets.json` drift, Wasm single-fn stack,
  Wasm runtime stack, `step_asks`, `step_bytes`, core memory, `turn_ms`,
  Chrome `frame_ms`, Playdate `pictures`, Playdate `turn_ms`) and 8 interchange
  mutations (1-byte flip in `journey.json`, dropped `localStorage.setItem`,
  broken `old.tmp` recovery, broken non-overwriting `rename` fallback, crank
  sending `Move`, broken `ContinueAfterVictory`, broken `map_revision`
  migration, and corrupted byte in Arm Cortex-M7 save).
- **Full verification battery:** `cargo test --locked` **153/153**;
  `sh build-wasm.sh` rebuilt `web/strata.wasm` byte-identically; seed-42
  walkthrough **1,126 turns, 12 beats, victory**; both 18-run matrices reached
  all **5 endings**; Blood `check`, `lint` and **51/51** tests (pinned library's
  `Collision` copy advice remains); `blood/gate.sh`, `blood/playdate/gate.sh`,
  and `blood/play/gate.sh` all open; **544** tile and **258,404** path
  comparisons matched; Node/Chrome **247/247** (0 failed, 0 skipped, files run
  serially, all **67/67** rest views pixel-exact); all three pages checked in
  desktop (`1440`) and phone (`390`, `320`) light and dark screenshots with
  zero overflow or console errors.

*Blood arc closed — what remains open.* No software port work remains in the
Blood arc. Still open outside this phase:
1. Phase 23's hardware rehearsal and hardware save checks on physical Playdate
   `PDU1-Y011515` (no console attached here).
2. One solo run of `StrataRehearsal.pdx` in the Playdate Simulator.
3. Russell's hands-on sign-off on crank feel and LCD dither crawl.
4. Russell's Decisions **18** (moving frame rate / picture budget miss on
   Playdate, plus WASM `journey` and `pictures` misses recorded here) and
   **19** (crank uses).

## Phase 27 · The three misses

25 December 2026, from `eb31104`, for Decision 18. The same eleven limits
on each build. [The measures](perf/LEDGER.md#phase-27--the-three-misses)
and [the shared table](perf/p27-budgets.json).

*Playdate frame, 20 ms — missed.* Reuse columns in rigid cuts, sample one
axis on straight views, share coverage across equal figure rows and read
narrow samples directly. All 213 poses match twice. Unicorn at two cycles
an instruction went from 44.80 / 99.25 ms median / worst to 39.65 / 78.73.
Ground, stands and outline still take most of the frame. The last physical
measure is phase 22's 55.978 / 97.662. The Mac saw PDU1-Y011515 but stalled
creating the profiler directory. A console comparison is owed.

*Wasm journey, 65,536 B — missed.* From 248,952 to **166,224 B** max
live. Keep the ten sections where they stand in the reply. Write a new
section only when the seam asks and move the tail when its length changes.
Road steps still ask at most 17 times for 13,720 B. A full rewrite every
turn broke both limits. The runtime's Wasm handle table alone requests
65,608 B, and JavaScript needs the entire current view. The save remains
valid until the next save. The Arm instrument now copies overlapping
ranges safely in both directions.

*Wasm pictures, 8,388,608 B — met.* From 30,767,729 to **6,144,593 B**
on `grown`, charging all 240 creature views. Keep the depth of a row
from its first solid cell to its last, with the same floats. Four cells
of a creature fit in a byte. Count the paper and ink when they are asked
for. Retire old cuts and sides as the traveller goes. The budget gate
now rejects a picture miss. The law in `PLAYDATE.md` is unchanged.

*The gate.* 20 of 22 met. No unexpected miss. The browser matched
`eb31104` on 12,330 canvas samples in five cases and on 4,316 sets of
view, events and save bytes. All 67 rest views and both sets of 213
Arm poses matched. 248 Node and Chrome tests, 153 Cargo tests, 51 Blood
tests. Core, picture, play, interchange, both matrices, the seed-42 walk,
544 tiles and 258,404 paths passed. Thirteen deliberate mistakes in
scratch copies, thirteen caught. [The run](result.txt).

#### Review of phase 27 (25 December 2026)

Claude built phases 26 and 27 again from their own commits and measured both where
phase 26 had. Every counted number came out as written, and no pixel, look or save
differed. What failed was the reach of the checks: one journey stood for every game, and
213 poses for every place to stand. One defect had come in through that. No budget and
no reference changed. [The measures](perf/LEDGER.md#review-of-phase-27) and
[the shared table](perf/p27-review-budgets.json).

| | Budget | Phase 26 | Phase 27 | Now |
|---|---:|---:|---:|---:|
| Playdate frame, emulator, median / worst ms | 20 | 44.80 / 99.25 | 39.65 / 78.73 | **34.76 / 75.09** |
| Wasm journey, as recorded, B | 65,536 | 248,952 | 166,224 | **168,304** |
| Wasm journey, most of 36 games, B | 65,536 | 249,024 | 223,640 | **169,744** |
| Wasm road step, most of 36 games, B | 16,384 | 13,720 | 51,744 | **13,720** |
| Wasm pictures, `grown`, B | 8,388,608 | 30,767,729 | 6,144,593 | **6,144,593** |
| Wasm pictures, across all twelve maps, B | 8,388,608 | not taken | not taken | **7,996,532** |

*Wrong, and put right in source.*
1. **The Wasm writer broke the road budget it was said to keep.** It had room for the one
   recorded journey. In four of the matrices' 36 games the reply outgrew 56 KiB and
   doubled, for 223,640 B live and a peak over phase 26's. 45 road steps asked for more
   than 16 KB, which phase 26 never did. Lists go down in small pieces now and no section
   can swell a buffer. It costs the recorded journey 2,080 B.
2. The gate could not see that. It plays all 36 games now.
3. A known miss could get worse and pass. Each is held to its record.
4. Nothing failed if the page let go of no cut. The gate crosses all twelve maps, and a
   test puts every solid through the cache twice.
5. Two mistakes in the console's picture passed all 213 poses: no guard for rays that
   leave the map, and two lines of a figure sharing what hides them. The scenes are drawn
   from 426 harder places as well, beside the Rust renderer. Phase 27's picture passes.
6. The test of a packed drawing weighed it with the code it was testing. It counts cells.
7. `profile.py` waited for ever on a locked Mac. It says so, and stops.
8. The table said Node 24 whichever Node ran. It says which. These runs are on 26.15.1.

*Made simpler.* One rule for what the page lets go of, where there were two. One way to
draw a figure, where there were two. The water and the columns of a cut written once. Each
kind of list in the reply says only how one row is written.

*Made quicker.* The outline reads each cell once, and the ground asks once a line whether
it is on the map. That is all of the change in the frame.

*Mistakes.* 32 of my own, in scratch copies with a clean control beside each kind. 31 are
caught, at least seven of them only by checks made here, and one of those got past until
its test was made stricter. One is not caught: without the guard at the left
edge alone, the ground there is read from the row above, and on these twelve maps it looks
the same. Phase 27's thirteen were not kept, and are not in this count.

*Said by phase 27, and only true of less.* "Road steps still ask at most 17 times for
13,720 B" and "a whole late-game view fits in 56 KiB" are true of the recorded journey. Its
worst `ground` went up a little, from 1,485,570 instructions to 1,508,248, and its deepest
static chain by 64 B, to 6,048 of 6,144. Neither was mentioned.

*The gate.* Node and Chrome 249 passed, none failed or skipped. Cargo 153. The core,
picture and play gates open, with 544 tiles and 258,404 paths. The picture is exact on 213
poses from scenes, 213 from streamed maps, 311 live frames and the 426 harder places. The
browser's canvas matches phase 26 on 12,330 samples in five cases. All 67 rest views match
their hashes, which take in every pixel under the bar. Saves pass both ways. Seed 42 is
1,126 turns, 12 beats and victory, and both matrices reach all five endings. The shared
table is 20 of 22. The first full run of the core gate stopped because `blood check` was
using the same cache. Run again alone, it opened.

*Unmet, and why.*
- **The frame, 20 ms.** Stands, figures and ground each pass 20 ms' worth of instructions
  or come near it at their worst, so no one pass brings it in. It wants fewer cells or
  fewer frames, and that is Decision 18.
- **The Wasm journey, 64 KB.** Blood's table of handles is 65,608 B on its own. The rest
  is a reply that JavaScript has to have whole. The cartridge has that table too. The
  console's 55,320 B is of a headless shell without one, so the two rows are not alike.
- **The console's time.** Not taken, so no frame above is settled. PDU1-Y011515 is on USB
  and in disk mode, but the Mac was locked. macOS opened no file on the console's disk,
  and `loginwindow` would not let the disk go. It was not forced, since saves are on it.

*Owed on the console,* with the Mac and the console both unlocked. Run
`sh blood/playdate/gate.sh` in a checkout of each of `eb31104`, `27b0928` and `main`, then
from `main` once for each, on one day:
`python3 blood/playdate/profile.py run --pdx PDX --out TSV`. Two builds of the same picture
have differed there by a tenth, so 4.89 ms at the median may not show.

## Phase 28 · Talk in the world, and a turn that floats

25 December 2026, from `8ab5a00`. Two changes Russell directed after playing. His words:

1. "I dislike that the dialogue communication goes completely out of the over world game
   environment. It completely removes you from the action. It should be a half dialog or
   something better designed. Similar to Final Fantasy possibly."
2. "I love the clank, but the 'snapping' when it is in-between directions is too quick. It should
   float in-between until the d-pad is used for movement again."

One design for the web and the Playdate (Decision 17). It is all in the shells. `crates/`, `blood/core`,
`web/strata.wasm` and every table are as they were at `8ab5a00`.

*What was there.* The page Russell was taken out to is the Rust shell's, `Strata.pdx`, which phase 15 put
on his console. The web and `StrataPlay.pdx` kept the country up already, but with the words on bare
paper under it. All three have the same window now.

*"Clank"* is in no file here. It is read as **the crank**, which is what snapped: let go of, it
settled to the nearest of the four ways in four updates. If the sound of a step was meant,
that holds too. No sound, and no timing of a step, has been touched.

*The window.* A frame over the lower part of the country, or of the stage where a battle speaks. The
name is on a plate at its left corner, where the scene gives one, and the page at its right.
Four lines to a page, turned by the confirm button, with the answers in the same window. The world
above it is the picture there was, 46 rows higher on the Playdate, and it holds still until the last
word. The web's own time stops with it and goes on from there. The book is as phase 25 left it.

*The float.* A turn eases to 30° short of the new way and rests there, for as long as she is
left. The way she faces changes at once, as it did, so the letter in the bar, the words read aloud and
the next step are the same. A step squares her, ahead or back, and so does one that is
refused. Reaching, the book, a talk and a save do not. The crank rests wherever it is
let go of. The web takes 260 ms to get there, and was 165 to the square. The Playdate takes three
pictures, and was one. With reduced motion or Still it is one picture, and that one is between
the two ways as well.

*What it costs.* [The measures](perf/LEDGER.md#phase-28--the-window-and-the-float). In the emulator the
window opens in 0.74 ms and turns a line in 0.61, without the SDK's own type. `8ab5a00` drew the
country again for each line, for 59.5 ms. No second country is drawn. A quarter turn is 183 ms of
work over three updates, where it was 36 in one. **None of this is the console's time.**

*References.* **None that was there has been struck again.** All 67 rest views are looked at square, and match
`tests/eye.json` untouched, as do the 213, 213, 311 and 426 pictures of the Playdate.
What did change, and why:

| | Was | Is | Why |
|---|---|---|---|
| `tests/talk.json` | not there | four pictures | A talk faced, one from the side, a head at rest between two ways, and Speak over the stage |
| `tests/parity.test.js`, the box of a long reply | 126 high at 184 | 108 high at 202 | The window is lower, and the name has left it |
| `tests/eye.test.js`, on the real walk | looked at after a turn | says she floats, then squares her, then looks | The old picture is of the square view |
| `host.c`, `interchange.c`, where the paper of a talk begins | row 152 | row 155 | The window's edge |
| `playdate/smoke.h` | 77 keys | 87 | Four turns left alone |

The rehearsal's sum of its screens has changed with the talk and the turns. No check holds it to a number.

*Mistakes.* **45 were seeded in scratch copies, with a clean control beside each shell: 20 against talk in
the world and 25 against the float. 44 are caught.** Four of those got past the checks as first
written: three in how the web's country is held behind the window, and a head on the Playdate that came to
rest past the new way instead of short of it. Each check was made to see its own. The one not
caught lets the Blood shell keep the old country when a talk goes on somewhere else. No talk
in the recorded journey does, so nothing here can show it.

| | Talk out of the world | A head that snaps | All |
|---|---:|---:|---:|
| Web | 10 of 10 | 10 of 10 | 20 of 20 |
| Blood, Playdate | 6 of 7 | 9 of 9 | 15 of 16 |
| Rust, Playdate | 3 of 3 | 6 of 6 | 9 of 9 |

*The gate.* Node and Chrome 256 passed on Node 24.18.0, none failed or skipped, in one run on the committed
source. Cargo 153. The core gate, the picture gate and the play gate open, with 544 tiles and
258,404 paths, and the emulator plays the whole journey: 142 saves, 43 sums, 12 maps, nothing leaked. The
Simulator, alone, does the same. That is the solo run phase 23 owed. The walk of seed 42 is
1,126 turns, 12 beats and victory. It, both matrices with all five endings, and
`tests/journey.json` come out byte for byte as a build of `8ab5a00` makes them. Saves pass both ways between
the browser and the console's code, byte for byte, and `web/strata.wasm` builds to the same file. The
Rust shell's 87 screens and its save hold in the Simulator, and its 12 power cuts lose nothing. The
shared table is 20 of 22, with both accepted misses where they were. Three pages were looked
at on desktop and phone in both themes, and the game at 320 as well, with no overflow and an empty console.
[The run](result.txt).

*Not verified.*
- **The console.** Nothing was installed, timed or looked at there. How the crank feels with nothing
  bringing it back, how three pictures of a turn read, and the window on the real LCD are for Russell's hands.
- The Rust shell's check does not count how often it draws the country, only that the picture is the same.
- The web was looked at in Chrome alone.

### Phase 28 on the console · 26 December 2026

On PDU1-Y011515, Playdate OS 3.1.2, the game at `/Games/Strata.pdx` is now
**Strata Blood**. Built from `de716b7` with Blood build #609f4152 and
`sh blood/play/build.sh cartridge device`, it keeps the identity of
`StrataPlay.pdx`, `com.rastreus.strata.blood`, version 0.23, build 23.
The 636,421 B `pdex.bin` has SHA-256
`e14fdc0ca3d7814c9feffb10f5a6f76409d6ef21290555669608662af7656469`.

The Mac took and checked copies of both games and the phase 15 data before
the first write. Over USB data disk, the older Blood cartridge took the new
executable and metadata. Its other 17 files matched the build. A copy of
the Rust journey went into Blood’s own directory. The original stayed in place.

With serial buttons and screen captures on the console, Continue opened the
saved line. The speaker and the country stood above the framed window as the
words changed. When talk ended the whole country came back. Right from north
gave three distinct pictures, then held the third short of east through seven
more captures. A step squared the view. A step back showed it square from
the original spot.

The original journey was copied back over the test walk and checked byte for
byte. The tested cartridge replaced the Rust game. After ejecting the disk,
`pdutil` ran `/Games/Strata.pdx`. Continue gave the same saved line and the
same picture, pixel for pixel. The crank and the feel of the turn on the LCD
remain for hands on the console. No timing run was made.
