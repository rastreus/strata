//! The game played, a command at a time: the recorded journey, the matrix, and everything that
//! can be answered, walked into, taught or given, from states that few journeys come to. For
//! each command Blood has to tell the same things and leave the same save. Battles are played
//! here as they come; fights.rs has the ones that few journeys come to.
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};

use strata_core::battle::begin_battle;
use strata_core::distinctive::Distinctive;
use strata_core::graph::{self, graph, Anchor, Cond, Effect, Literal, Node, Target, Term};
use strata_core::pilot::{Pilot, Profile};
use strata_core::rng::Rng;
use strata_core::state::{Companion, Decision, DialogueChoice, DialogueState, Memory, Omen};
use strata_core::{
    folk, ActKind, BattleAction, BattleOutcome, Chime, Command, Dir, Event, Game, GameState, ItemKind, KeyItem, Mode,
    StoryBeat, TendKind, World, ALL_SPECIES,
};

use crate::corpus::{Corpus, PLAY};
use crate::said::{actions, flags, replies};
use crate::watch;

const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];
const CHIMES: [Chime; 4] = [Chime::Growth, Chime::Stone, Chime::Deep, Chime::Sky];
const KEYS: [KeyItem; 10] = [
    KeyItem::FieldGlass, KeyItem::GlimmerSpore, KeyItem::FlintSpark, KeyItem::AmberBead, KeyItem::WovenOarCloth,
    KeyItem::OpalPenny, KeyItem::HematiteKey, KeyItem::StrataCharm, KeyItem::OwlFeather, KeyItem::WakingChord,
];
pub const TAGS: [&str; 9] = [
    "threshold", "chime_growth", "chime_stone", "libra_vault", "chime_deep", "chime_sky", "ordeal", "road_back", "resurrection",
];

/// As `gate/steps.blood` reads one.
pub fn spelled(cmd: &Command) -> String {
    match cmd {
        Command::NewGame => "NewGame".into(),
        Command::Move(d) => format!("Move|{d:?}"),
        Command::Confirm => "Confirm".into(),
        Command::Interact(d) => format!("Interact|{d:?}"),
        Command::Cancel => "Cancel".into(),
        Command::OpenMenu => "OpenMenu".into(),
        Command::MenuTab(n) => format!("MenuTab|{n}"),
        Command::Select(n) => format!("Select|{n}"),
        Command::BattleAction(a) => match a {
            BattleAction::Act(kind) => format!("Battle|Act|{kind:?}"),
            BattleAction::Item(i) => format!("Battle|Item|{i:?}"),
            BattleAction::SwapCompanion(n) => format!("Battle|SwapCompanion|{n}"),
            simple => format!("Battle|{simple:?}"),
        },
        Command::TendCompanion { index, kind: TendKind::Feed } => format!("Tend|{index}"),
        Command::SwapParty { party_idx, sanctuary_idx } => format!("SwapParty|{party_idx}|{sanctuary_idx}"),
        Command::Lead(n) => format!("Lead|{n}"),
        Command::UseFieldItem(i) => format!("UseFieldItem|{i:?}"),
        Command::ContinueAfterVictory => "ContinueAfterVictory".into(),
        Command::NewRun { seed, echo: None } => format!("NewRun|{seed}"),
        Command::NewRun { seed, echo: Some(e) } => format!("NewRun|{seed}|{e}"),
    }
}

/// Which turn of a battle a command would take, if it would take one.
fn turn(s: &GameState, cmd: &Command) -> Option<String> {
    let on = s.mode == Mode::Battle && s.battle.as_ref().is_some_and(|b| b.outcome == BattleOutcome::Ongoing);
    match cmd {
        _ if !on => None,
        Command::Confirm => Some("Fight".into()),
        Command::Cancel => Some("Flee".into()),
        Command::BattleAction(BattleAction::SwapCompanion(_)) => Some("SwapCompanion".into()),
        Command::BattleAction(_) => Some(spelled(cmd)["Battle|".len()..].into()),
        _ => None,
    }
}

/// As much of a journey as goes into one case: Blood holds the state from the first to the last.
const LONG: usize = 48;

pub struct Player {
    label: &'static str,
    pub game: Game,
    /// The save the case begins from, the commands since, and what Rust said to them.
    from: String,
    took: Vec<String>,
    cmds: Vec<Command>,
    said: String,
}

impl Player {
    pub fn new(label: &'static str, s: GameState) -> Self {
        let mut game = Game::new(0);
        game.state = s;
        let from = game.to_save_json();
        Self { label, game, from, took: Vec::new(), cmds: Vec::new(), said: String::new() }
    }

    pub fn end(&mut self, c: &mut Corpus) {
        if !self.took.is_empty() {
            let input = format!("{}\0{}", self.took.join("\n"), self.from);
            c.steps += self.took.len() as u32;
            let cmds = std::mem::take(&mut self.cmds);
            if c.watching > 0 {
                watch::wait(c, || watch::shown(&self.from, &cmds));
            }
            c.case(self.label, PLAY, 0, input.as_bytes(), &[Ok(std::mem::take(&mut self.said).into_bytes())]);
            self.took.clear();
        }
        self.from = self.game.to_save_json();
    }

    /// False if Rust fell over, and there is no going on.
    pub fn take(&mut self, c: &mut Corpus, cmd: Command) -> bool {
        let turn = turn(&self.game.state, &cmd);
        let word = spelled(&cmd);
        self.cmds.push(cmd.clone());
        let Ok(told) = catch_unwind(AssertUnwindSafe(|| self.game.step(cmd))) else {
            c.fell += 1;
            self.cmds.pop();
            self.end(c);
            return false;
        };
        for e in &told.events {
            let (e, kind) = (e.to_string(), if matches!(e, Event::BattleEnd(_)) { 2 } else { 1 });
            *c.events.entry(e.split(':').take(kind).collect::<Vec<_>>().join(":")).or_default() += 1;
        }
        if let Some(turn) = turn {
            c.turns += 1;
            *c.fought.entry(turn).or_default() += 1;
        }
        c.logs.extend(self.game.state.battle.iter().flat_map(|b| b.log.iter().cloned()));
        self.took.push(word);
        self.said += &format!("{}\n{}\n", serde_json::to_string(&told).unwrap(), self.game.to_save_json());
        if self.took.len() == LONG || self.said.len() > 900_000 {
            self.end(c);
        }
        true
    }

    fn all(mut self, c: &mut Corpus, cmds: impl IntoIterator<Item = Command>) -> GameState {
        for cmd in cmds {
            if !self.take(c, cmd) {
                break;
            }
        }
        self.end(c);
        self.game.state
    }
}

/// The recorded journey, and what a run can begin and end with.
pub fn journey(c: &mut Corpus) {
    let trace: Vec<Command> = serde_json::from_str(include_str!("../../../tests/journey.json")).unwrap();
    let last = Player::new("the journey", Game::new(42).state).all(c, trace);
    assert_eq!(last.mode, Mode::Victory);
    for cmd in [Command::Confirm, Command::Cancel, Command::OpenMenu, Command::ContinueAfterVictory, Command::Move(Dir::Up)] {
        Player::new("beginning and ending", last.clone()).all(c, [cmd, Command::Move(Dir::Left), Command::ContinueAfterVictory]);
    }
    // The Doorstep every way there is: on foot, by each answer, and straight across.
    let echoes = graph().endings.iter().map(|e| Some(e.id.clone())).chain([None, Some("nothing".into())]);
    for (n, echo) in echoes.enumerate() {
        for seed in [0, 7, u64::MAX] {
            let run = Command::NewRun { seed, echo: echo.clone() };
            for after in [last.clone(), Game::new(3).state] {
                let mut all = vec![run.clone()];
                all.extend(vec![Command::Confirm; 9]);
                all.push(Command::Select(n % 3));
                all.extend(vec![Command::Confirm; 6]);
                all.extend([Command::Cancel, Command::Select(0), Command::NewGame, Command::Cancel]);
                Player::new("beginning and ending", after).all(c, all);
            }
        }
    }
    for cmd in [Command::Confirm, Command::Select(3), Command::Cancel, Command::Move(Dir::Up), Command::OpenMenu] {
        Player::new("beginning and ending", Game::new(9).state).all(c, [cmd, Command::Confirm]);
    }
}

/// A quarter of the thirty-six runs of the two matrices, whole.
pub fn matrix(c: &mut Corpus, quarter: usize) {
    let mut n = 0;
    for heeds in [false, true] {
        for profile in Profile::ALL {
            for seed in [42, 7, 1234] {
                n += 1;
                if n % 4 != quarter {
                    continue;
                }
                let mut pilot = Pilot::new(seed, profile);
                pilot.heeds = heeds;
                pilot.run().unwrap();
                let last = Player::new("the matrices", Game::new(seed).state).all(c, pilot.trace);
                assert_eq!(serde_json::to_string(&last).unwrap(), pilot.game.to_save_json());
            }
        }
    }
}

// ---------- States ----------

/// Eight travellers: one just begun, one just ashore, and six along the way.
pub fn bases() -> Vec<GameState> {
    let mut all = vec![Game::new(5).state, Game::ashore(11).state];
    all[0].mode = Mode::Overworld;
    all.extend(crate::asked::travellers());
    all.iter_mut().for_each(quiet);
    all
}

fn quiet(s: &mut GameState) {
    (s.mode, s.dialogue, s.battle, s.run.active) = (Mode::Overworld, None, None, None);
}

fn stood(s: &mut GameState, map: &str, x: i32, y: i32) {
    (s.player.map_id, s.player.x, s.player.y) = (map.into(), x, y);
}

/// Things a journey changes and few journeys change much: who is in the party and how they are,
/// how near everybody is to a level, how many notes have been heard.
pub fn stir(s: &mut GameState, dice: &mut Rng) {
    let mut of = |n: u32| dice.range(0, n - 1);
    s.step_counter = of(6);
    s.lesson_due = of(2) == 0;
    s.player.xp = s.player.xp_for_next_level().saturating_sub(of(90));
    s.player.hp = (s.player.max_hp - of(30) as i32).max(1);
    s.player.sp = of(s.player.max_sp as u32 + 1) as i32;
    s.player.pebbles = of(20);
    if of(3) == 0 {
        s.player.chimes = CHIMES.into_iter().take(of(5) as usize).collect();
    }
    if of(3) == 0 {
        s.party.clear();
        s.sanctuary.clear();
        for i in 0..of(6) {
            let id = of(64) as u8;
            let c = Companion::new(id, 1 + of(9), 0, "Somewhere");
            if i < 3 { s.party.push(c) } else { s.sanctuary.push(c) }
        }
    }
    for c in &mut s.party {
        c.bond_xp = (c.level * 25).saturating_sub(of(24) + 1);
        if of(4) == 0 {
            c.lessons = [of(3), of(2), of(2)];
            c.refit();
        }
        if of(4) == 0 {
            c.hp = 0;
        }
    }
    for item in ItemKind::ALL {
        if of(3) == 0 {
            s.inventory.remove(&item);
        }
    }
    s.rng = Rng::new(of(1_000_000) as u64);
}

fn first_of(d: Distinctive) -> u8 {
    ALL_SPECIES.iter().find(|sp| sp.distinctive == d).unwrap().id
}

fn set(s: &mut GameState, flag: &str, on: bool) {
    if on {
        s.set_flag(flag);
    } else {
        s.flags.remove(flag);
    }
}

/// Brings about what one literal asks, or its contrary.
fn bring(s: &mut GameState, l: &Literal, so: bool) {
    let yes = so != l.negated;
    let count = |n: i32| (match (l.at_most, yes) {
        (false, true) | (true, true) => n,
        (false, false) => n - 1,
        (true, false) => n + 1,
    }).max(0);
    let lead = |s: &mut GameState, id: u8| {
        s.party.retain(|c| c.species_id != id);
        s.party.truncate(2);
        s.party.insert(0, Companion::new(id, 2, 0, "Somewhere"));
    };
    let mut flag = |key: String| set(s, &key, yes);
    match &l.term {
        Term::Flag(f) => flag(graph::flag_key(f)),
        Term::Story(f) => flag(f.clone()),
        Term::Tally(l, n) => drop(s.run.tallies.insert(l.key().into(), count(*n) as u32)),
        Term::Leaning(l) => {
            s.run.tallies.clear();
            if yes {
                s.run.tallies.insert(l.key().into(), 60);
            }
        }
        Term::Chimes(n) => s.player.chimes = CHIMES.into_iter().take(count(*n) as usize).collect(),
        Term::Party(n) => {
            s.party.truncate(count(*n) as usize);
            while s.party.len() < count(*n) as usize {
                s.party.push(Companion::new(s.party.len() as u8 * 7, 1, 0, "Somewhere"));
            }
        }
        Term::With(id) if yes => lead(s, *id),
        Term::With(id) => s.party.retain(|c| c.species_id != *id),
        Term::Friend(id) if yes => s.mark_befriended(*id),
        Term::Friend(id) => drop(s.bestiary.remove(id)),
        Term::Item(i, n) => drop(s.inventory.insert(*i, count(*n) as u32)),
        Term::Pebbles(n) => s.player.pebbles = count(*n) as u32,
        Term::Kith(n) => s.run.kith = (0..count(*n) as u8).collect(),
        Term::Fights(n) => s.battles_won_fight = count(*n) as u32,
        Term::Lead(d) => {
            let d = if yes { *d } else { Distinctive::ALL.into_iter().find(|x| x != d).unwrap() };
            lead(s, first_of(d));
        }
        Term::Road(d) => {
            if s.party.is_empty() {
                lead(s, 3);
            }
            s.party[0].hp = s.party[0].max_hp;
            if yes { s.party[0].roads.insert(*d); } else { s.party[0].roads.remove(d); }
        }
        Term::Hour(h) => {
            let n = [folk::Hour::Morning, folk::Hour::Noon, folk::Hour::Evening].iter().position(|x| x == h).unwrap() as u32;
            s.run.clock = Some((n + !yes as u32) % 3 * folk::HOUR + s.run.clock.unwrap_or(0) / 300 * 300);
        }
        Term::Market => s.run.clock = Some(if yes { 300 } else { 500 }),
    }
}

/// Brings about a whole condition, but for clause `but`. Says whether it came to be.
fn satisfy(s: &mut GameState, cond: &Cond, but: Option<usize>) -> bool {
    for pick in 0..4 {
        for _ in 0..2 {
            for (i, clause) in cond.clauses.iter().enumerate() {
                if but == Some(i) {
                    clause.iter().for_each(|l| bring(s, l, false));
                } else {
                    bring(s, &clause[pick % clause.len()], true);
                }
            }
        }
        if graph::holds(s, cond) == but.is_none() {
            return true;
        }
    }
    false
}

// ---------- The graph, every answer of it ----------

fn nodes() -> impl Iterator<Item = (usize, &'static graph::Hub, &'static Node)> {
    graph().hubs.iter().flat_map(|h| h.nodes.iter().map(move |n| (h, n))).enumerate().map(|(i, (h, n))| (i, h, n))
}

/// Somebody to be speaking with, if the talk is with a creature.
fn face(s: &mut GameState, hub: &graph::Hub, n: usize) {
    if let Anchor::Creature(id) = hub.anchor {
        // Often a wild meeting, and now and then a story's, or one on the Doorstep.
        let tag = [None, None, Some(TAGS[n / 4 % 9]), Some(["doorstep_fern", "doorstep_note", "nothing"][n / 4 % 3])][n % 4];
        begin_battle(s, id, 1 + n as u32 % 6, tag.is_some(), tag.map(String::from), "Somewhere".into());
    }
}

/// Stands the traveller at a node, on its last line.
fn stand(s: &mut GameState, hub: &'static graph::Hub, node: &str) {
    graph::open_node(s, hub, node);
    let d = s.dialogue.as_mut().unwrap();
    d.line_idx = d.lines.len().saturating_sub(1);
}

/// Every answer of every node, given from two of the eight states, stirred, in which it can be.
pub fn answers(c: &mut Corpus, half: usize) {
    let bases = bases();
    let maps: Vec<&String> = World::shared().maps.keys().collect();
    let owed: Vec<Option<String>> = [None, Some("heal_all"), None, Some("start_radix_battle"), Some("grant_mentor_gift"), None, Some("baiulus_gift")]
        .into_iter().map(|a| a.map(String::from)).collect();
    for (i, hub, node) in nodes().filter(|(i, ..)| i % 2 == half) {
        for (k, choice) in node.choices.iter().enumerate() {
            for t in 0..3 {
                let n = i * 7 + k * 3 + t;
                let mut dice = Rng::new(n as u64);
                let mut s = bases[(n + t * 3) % bases.len()].clone();
                let m = World::shared().map(maps[(i + k + t * 5) % maps.len()]);
                stood(&mut s, &m.id, m.spawn_x, m.spawn_y);
                if t > 0 {
                    stir(&mut s, &mut dice);
                }
                unsettle(&mut s, &choice.effects, n);
                if !satisfy(&mut s, &choice.cond, None) {
                    if t == 0 {
                        c.unmet += 1;
                    }
                    continue;
                }
                face(&mut s, hub, n);
                stand(&mut s, hub, &node.id);
                let d = s.dialogue.as_mut().unwrap();
                if node.id == "start" && matches!(hub.anchor, Anchor::Graft { .. }) {
                    d.after_action = owed[n % owed.len()].clone();
                }
                // The first thing in a battle can take one of the party's places.
                let Some(at) = d.choices.iter().position(|x| x.next_id == format!("graph:{k}")) else { continue };
                c.answered.insert((i, k));
                let mut all = vec![Command::Select(at)];
                all.extend(vec![Command::Confirm; if choice.target == Target::End { 2 } else { 5 }]);
                Player::new("every answer", s).all(c, all);
            }
        }
    }
    let all: usize = nodes().filter(|(i, ..)| i % 2 == half).map(|(.., node)| node.choices.len()).sum();
    assert_eq!((c.answered.len(), c.unmet), (all, 0), "an answer of the graph that no case gives");
    if half == 0 {
        asides(c, &bases);
    }
}

/// Puts what an answer would do near its limits, or already done.
fn unsettle(s: &mut GameState, effects: &[Effect], n: usize) {
    for e in effects {
        match e {
            Effect::Standing(map, _) if n % 3 > 0 => drop(s.run.standing.insert(map.clone(), [9, -9][n % 2])),
            Effect::Hp(_) if n % 3 > 0 => s.player.hp = [1, s.player.max_hp][n % 2],
            Effect::Pebbles(_) if n % 3 == 0 => s.player.pebbles = 1,
            Effect::Item(i, _) if n % 3 == 0 => drop(s.inventory.insert(*i, 1)),
            Effect::Stray(map, id) if n % 3 == 0 => drop(s.run.strays.insert(map.clone(), vec![*id])),
            Effect::Join(id) if n % 3 == 0 => s.sanctuary.push(Companion::new(*id, 1, 0, "Somewhere")),
            Effect::Shut(hub) if n % 3 == 0 => drop(s.run.closed.insert(hub.clone())),
            Effect::Win(tag) if n % 3 == 0 => s.set_flag(tag),
            Effect::Unpick => decided(s, n),
            _ => {}
        }
    }
}

/// Some marks decided, for one to be taken back.
fn decided(s: &mut GameState, n: usize) {
    let marks: Vec<_> = nodes().filter(|(_, h, x)| matches!(h.anchor, Anchor::Mark { .. })
        && x.choices.iter().any(|c| c.effects.iter().any(|e| matches!(e, Effect::Flag(_))))).collect();
    for k in 0..n % 4 {
        let (_, hub, node) = marks[(n * 5 + k * 11) % marks.len()];
        for choice in 0..node.choices.len() {
            s.run.decisions.push(Decision { hub: hub.id.clone(), node: node.id.clone(), choice, unpicked: false });
            for e in &node.choices[choice].effects {
                if let Effect::Flag(f) = e {
                    s.set_flag(&graph::flag_key(f));
                }
            }
        }
        s.run.closed.insert(hub.id.clone());
    }
}

/// Every line that is only sometimes said, and every answer that is only sometimes open: with
/// all of what it asks, and with each half of it and not the other.
fn asides(c: &mut Corpus, bases: &[GameState]) {
    for (i, hub, node) in nodes() {
        let sometimes = node.asides.iter().map(|(when, _)| when).chain(node.choices.iter().map(|x| &x.cond)).filter(|w| !w.is_always());
        for (k, when) in sometimes.enumerate() {
            for but in std::iter::once(None).chain((0..when.clauses.len()).map(Some)) {
                let mut s = bases[1 + (i + k) % (bases.len() - 1)].clone();
                if !satisfy(&mut s, when, but) {
                    c.unmet += 1;
                    continue;
                }
                if but.is_some() && when.clauses.len() > 1 {
                    c.halves += 1;
                }
                face(&mut s, hub, 0);
                crate::asked::act(c, &s, &format!("stand|{}|{}", hub.id, node.id), |s| {
                    graph::open_node(s, hub, &node.id);
                    String::new()
                });
            }
        }
    }
}

// ---------- The ground ----------

/// Every tile that can be stood on, stepped off in every direction, reached from and rested on.
pub fn ground(c: &mut Corpus, half: usize) {
    let world = World::shared();
    let bases = bases();
    let mut n = 0;
    for m in world.maps.values() {
        for (x, y) in (0..m.width).flat_map(|x| (0..m.height).map(move |y| (x, y))) {
            if !m.tile(x, y).is_walkable(&Game::new(0).state.player) {
                continue;
            }
            n += 1;
            if n % 2 != half {
                continue;
            }
            for (k, cmd) in DIRS.into_iter().map(Command::Move)
                .chain([Command::Confirm, Command::Interact(DIRS[n / 2 % 4])]).enumerate()
            {
                let mut dice = Rng::new((n * 6 + k) as u64);
                let mut s = bases[(n / 2 + k) % bases.len()].clone();
                stood(&mut s, &m.id, x, y);
                if k % 2 == 0 {
                    stir(&mut s, &mut dice);
                }
                s.step_counter = dice.range(0, 9);
                s.player.facing = DIRS[(n + k) % 4];
                s.run.planks = (n % 6) as u8;
                if dice.chance(30) {
                    // On the last step of an hour, or with everything still shut.
                    s.run.clock = s.run.clock.map(|t| t / folk::HOUR * folk::HOUR + folk::HOUR - 1);
                } else if dice.chance(30) {
                    s.flags.clear();
                }
                if dice.chance(20) {
                    s.player.abilities.clear();
                    s.player.key_items.clear();
                }
                Player::new("every step", s).all(c, [cmd, Command::Confirm]);
            }
        }
    }
}

// ---------- The people ----------

/// Where somebody can be spoken to, and which way.
fn beside(s: &GameState, x: i32, y: i32) -> Option<(i32, i32, Dir)> {
    let map = World::shared().map(&s.player.map_id);
    DIRS.into_iter().find_map(|d| {
        let (dx, dy) = d.delta();
        let (px, py) = (x - dx, y - dy);
        let free = map.tile(px, py).is_walkable(&s.player) && folk::person_at(s, map, px, py).is_none();
        free.then_some((px, py, d))
    })
}

/// Everybody the story placed, spoken to and heard to the end, with whatever any of them asks
/// about done or not done.
pub fn people(c: &mut Corpus) {
    let world = World::shared();
    let bases = bases();
    let mut dice = Rng::new(19);
    let story = flags();
    for m in world.maps.values() {
        for npc in &m.npcs {
            for n in 0..48u32 {
                let mut s = bases[1 + n as usize % (bases.len() - 1)].clone();
                stood(&mut s, &m.id, 0, 0);
                if n % 4 == 0 {
                    stir(&mut s, &mut dice);
                }
                for f in &story {
                    set(&mut s, f, dice.chance([15, 50, 85][n as usize % 3]))
                }
                let held = KEYS.into_iter().filter(|_| dice.chance(25));
                s.player.key_items = held.collect();
                s.player.chimes = CHIMES.into_iter().take(dice.range(0, 5) as usize).collect();
                s.run.closed.retain(|_| dice.chance(50));
                s.current_beat = StoryBeat::ALL[dice.range(0, 11) as usize];
                s.run.act_told = dice.range(1, 3) as u8;
                s.run.echo = dice.chance(50).then(|| graph().endings[n as usize % graph().endings.len()].id.clone());
                let Some((x, y, d)) = beside(&s, npc.x, npc.y) else { continue };
                (s.player.x, s.player.y) = (x, y);
                let mut all = vec![if n % 2 == 0 { Command::Interact(d) } else { Command::Move(d) }];
                all.extend(vec![Command::Confirm; 7]);
                all.push(Command::Select(dice.range(0, 3) as usize));
                all.extend(vec![Command::Confirm; 5]);
                Player::new("the story's people", s).all(c, all);
            }
        }
    }
    shore(c);
    ends(c, &bases);
    lessons(c, &bases);
    battles(c, &bases);
}

/// The first act's own places, as `tests/answers.rs` goes round them. gate.mjs holds what Blood
/// says there to the names withheld from it.
fn shore(c: &mut Corpus) {
    let mut s = Game::ashore(42).state;
    for flag in ["none", "called_to_adventure", "refusal_seen", "mentor_met"] {
        s.set_flag(flag);
        for place in ["doorstep", "doorstep_pier", "shallows", "cottage", "cairn_study"] {
            let m = World::shared().map(place);
            let signs = m.signs.iter().map(|b| (b.x, b.y));
            for (x, y) in m.npcs.iter().map(|p| (p.x, p.y)).chain(signs) {
                let mut s = s.clone();
                stood(&mut s, place, 0, 0);
                let Some((x, y, d)) = beside(&s, x, y) else { continue };
                (s.player.x, s.player.y) = (x, y);
                Player::new("the shore keeps its answers", s).all(c, std::iter::once(Command::Interact(d)).chain(vec![Command::Confirm; 5]));
            }
        }
    }
    let run = Command::NewRun { seed: 42, echo: None };
    Player::new("the crossing keeps its secrets", Game::new(1).state).all(c, std::iter::once(run).chain(vec![Command::Confirm; 9]));
}

/// A conversation nobody wrote, with these answers and this at its end.
fn talk(s: &mut GameState, choices: &[String], after: Option<&str>) {
    s.dialogue = Some(DialogueState {
        id: "anything".into(), speaker: "Anybody".into(), speaker_slug: None, lines: vec!["A line.".into(), "Another.".into()],
        line_idx: 1,
        choices: choices.iter().map(|id| DialogueChoice { label: "This".into(), next_id: id.clone() }).collect(),
        choice_idx: 0, after_action: after.map(String::from),
    });
    s.mode = Mode::Dialogue;
}

/// Everything a conversation can end in and every answer the code has a name for, from every
/// state, with the flags it asks about and without.
fn ends(c: &mut Corpus, bases: &[GameState]) {
    let mut dice = Rng::new(23);
    let story = flags();
    let afters: Vec<String> = actions().into_iter().chain(["door_met", "start_door_note", "wedding_cake", "nothing", ""].map(String::from)).collect();
    let mut said: Vec<String> = replies();
    said.extend([
        "door:walk", "door:skip", "door:friend", "door:challenge", "door:journal", "door:", "graph:keep", "graph:x", "graph:3", "leave", "",
        "wed:spoon", "wed:stone", "wed:", "buy:biscuit", "buy:nothing", "first:grown", "first:sky", "trace:stone", "trace:quiet_rim",
        "make:hydra:nothing", "tell:hydra:0",
    ].map(String::from));
    for (i, base) in bases.iter().enumerate() {
        for k in 0..6 {
            let mut change = |s: &mut GameState| {
                if k > 0 {
                    stir(s, &mut dice);
                }
                if k > 1 {
                    story.iter().for_each(|f| set(s, f, dice.chance(50)));
                    s.run.act_told = dice.range(1, 3) as u8;
                }
                if k == 3 {
                    s.party.clear();
                    s.run.closed.insert("stray_name".into());
                }
                for tag in TAGS {
                    if dice.chance(60) {
                        let mut of = || [0, -3, 5, -60, 90][dice.range(0, 4) as usize];
                        s.run.omens.insert(tag.into(), Omen { trust: of(), hp: of(), atk: of() });
                    }
                }
                for id in 0..64 {
                    if dice.chance(50) {
                        s.run.memories.insert(id, [Memory::LeftFree, Memory::Dealt, Memory::Pressed][dice.range(0, 2) as usize]);
                    }
                }
            };
            for a in &afters {
                let mut s = base.clone();
                change(&mut s);
                talk(&mut s, &[], Some(a));
                Player::new("every ending of a talk", s).all(c, [Command::Confirm, Command::Confirm, Command::Confirm]);
            }
            for id in &said {
                let mut s = base.clone();
                change(&mut s);
                talk(&mut s, &["leave".into(), id.clone()], [None, Some("heal_all"), Some("grant_spore")][k % 3]);
                if i % 3 == 0 {
                    s.player.map_id = "doorstep".into();
                }
                Player::new("every other answer", s).all(c, [
                    Command::Move(Dir::Up), Command::Move(Dir::Down), Command::Move(Dir::Right), Command::Move(Dir::Left), Command::Select(7),
                    Command::OpenMenu, Command::Select(1), Command::Confirm, Command::Confirm, Command::Cancel,
                ]);
            }
        }
    }
}

/// Every lesson that can be asked for, by everybody, and what is asked for that cannot be.
fn lessons(c: &mut Corpus, bases: &[GameState]) {
    let mut dice = Rng::new(29);
    for round in 0..12 {
        for base in bases {
            let mut s = base.clone();
            stir(&mut s, &mut dice);
            if round % 4 == 0 {
                s.player.map_id = "doorstep".into();
            }
            for comp in &mut s.party {
                comp.lessons = [[0, 0, 0], [5, 0, 0], [1, 2, 1], [2, 2, 1]][dice.range(0, 3) as usize];
                comp.roads = Distinctive::ALL.into_iter().filter(|_| dice.chance([10, 50, 100][round % 3])).collect();
                comp.refit();
            }
            s.lesson_due = round % 5 != 4;
            let mut ids: BTreeSet<String> = ["none", "who", "", "x", "99", "300", ":", "who:1"].map(|w| format!("lesson:{w}")).into();
            for id in s.party.iter().map(|x| x.species_id) {
                ids.insert(format!("lesson:{id}"));
                for w in ["0", "1", "2", "3", "+1", "-1", "x", "", "roads", "road", "road:", "road:nothing", "roads:0"] {
                    ids.insert(format!("lesson:{id}:{w}"));
                }
                for d in Distinctive::ALL {
                    ids.insert(format!("lesson:{id}:road:{}", d.name()));
                }
            }
            for id in ids {
                let mut s = s.clone();
                talk(&mut s, &[id], None);
                Player::new("lessons", s).all(c, [Command::Select(0), Command::Select(1), Command::Select(0)]);
            }
            // Lying down, and what is asked afterwards.
            s.rested = true;
            s.mode = Mode::Menu;
            Player::new("lessons", s).all(c, [Command::Cancel, Command::Select(0), Command::Select(3), Command::Select(1), Command::Cancel]);
        }
    }
}

/// Battles as they are spoken to and as they are closed, over every way one ends.
fn battles(c: &mut Corpus, bases: &[GameState]) {
    let ends = [
        BattleOutcome::Ongoing, BattleOutcome::WonFight, BattleOutcome::WonBefriend, BattleOutcome::Fled, BattleOutcome::Defeated, BattleOutcome::Parted,
    ];
    let mut dice = Rng::new(31);
    for (i, base) in bases.iter().enumerate() {
        for id in 0..64u8 {
            for (k, end) in ends.iter().enumerate() {
                let mut s = base.clone();
                stir(&mut s, &mut dice);
                if (i + k) % 3 == 0 {
                    s.player.map_id = ["doorstep", "deep"][k % 2].into();
                }
                if dice.chance(80) {
                    s.set_flag("mentor_met");
                }
                begin_battle(&mut s, id, 2, false, None, "Somewhere".into());
                let b = s.battle.as_mut().unwrap();
                b.outcome = end.clone();
                b.spoken = dice.chance(20);
                let cmd = [Command::Confirm, Command::Cancel, Command::Select(4), Command::BattleAction(BattleAction::Speak), Command::Move(Dir::Up)][(id as usize + k) % 5].clone();
                let speak = Command::BattleAction(BattleAction::Speak);
                Player::new("battles met and left", s).all(c, if k == 0 { vec![speak.clone(), Command::Cancel, speak, Command::OpenMenu] } else { vec![cmd, Command::Confirm] });
            }
        }
    }
}

// ---------- Anything at all ----------

fn anything(dice: &mut Rng, s: &GameState) -> Command {
    let mut of = |n: u32| dice.range(0, n - 1) as usize;
    if s.mode == Mode::Battle && of(2) == 0 {
        return Command::BattleAction(match of(9) {
            0 | 1 => BattleAction::Speak,
            2 => BattleAction::Befriend,
            3 => BattleAction::Act(ActKind::ALL[of(5)]),
            4 => BattleAction::Flee,
            5 => BattleAction::Skill,
            6 => BattleAction::Item(ItemKind::ALL[of(4)]),
            7 => BattleAction::SwapCompanion(of(4)),
            _ => BattleAction::Fight,
        });
    }
    match of(100) {
        0..=39 => Command::Move(DIRS[of(4)]),
        40..=64 => Command::Confirm,
        65..=74 => Command::Interact(DIRS[of(4)]),
        75..=84 => Command::Select(of(5)),
        85..=86 => Command::Cancel,
        87 => Command::OpenMenu,
        88 => Command::MenuTab(of(6)),
        89..=90 => Command::TendCompanion { index: of(4), kind: TendKind::Feed },
        91..=92 => Command::SwapParty { party_idx: of(4), sanctuary_idx: of(3) },
        93..=95 => Command::Lead(of(4)),
        96..=98 => Command::UseFieldItem(ItemKind::ALL[of(4)]),
        _ => Command::ContinueAfterVictory,
    }
}

/// Travellers who do anything at all, each set down beside somebody or something.
pub fn wander(c: &mut Corpus, half: usize) {
    let world = World::shared();
    let bases = bases();
    let maps: Vec<&String> = world.maps.keys().collect();
    for n in (0..1400usize).filter(|n| n % 2 == half) {
        let mut dice = Rng::new(n as u64 ^ 0xB1_00D);
        let mut s = bases[n / 2 % bases.len()].clone();
        let m = world.map(maps[n % maps.len()]);
        stood(&mut s, &m.id, m.spawn_x, m.spawn_y);
        if n % 3 == 0 {
            stir(&mut s, &mut dice);
        }
        s.run.clock = (n % 13 > 0).then_some(dice.range(0, 2400));
        let marks: Vec<(i32, i32)> = s.run.marks.iter().filter(|k| k.map == m.id).map(|k| (k.x, k.y)).collect();
        let people: Vec<(i32, i32)> = folk::people(&s, m).map(|p| (p.x, p.y)).collect();
        let near = if n % 4 == 0 && !marks.is_empty() { &marks } else { &people };
        if !near.is_empty() {
            let (x, y) = near[dice.range(0, near.len() as u32 - 1) as usize];
            if let Some((x, y, d)) = beside(&s, x, y) {
                (s.player.x, s.player.y, s.player.facing) = (x, y, d);
            }
        }
        let mut p = Player::new("anything at all", s);
        for _ in 0..60 {
            let cmd = anything(&mut dice, &p.game.state);
            if !p.take(c, cmd) {
                break;
            }
        }
        p.end(c);
    }
}

/// What the corpus came to, for gate.mjs to print and to be held to.
pub fn told(c: &Corpus) -> serde_json::Value {
    let all: usize = nodes().map(|(.., n)| n.choices.len()).sum();
    serde_json::json!({
        "steps": c.steps, "turns": c.turns, "fought": c.fought, "unmet": c.unmet, "halves": c.halves, "answered": c.answered.len(), "answers": all,
        "events": c.events.iter().map(|(k, v)| (k.clone(), *v)).collect::<BTreeMap<_, _>>(),
    })
}
