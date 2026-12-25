//! Battles that few journeys come to: every creature met by every kind of companion, battles
//! played by chance to whatever end they come to, and battles stood at each of their edges.
//! Together they have to hear every line `battle.rs` can say.
use std::collections::BTreeSet;

use strata_core::battle::begin_battle;
use strata_core::distinctive::REASONS;
use strata_core::raising::LESSONS;
use strata_core::rng::Rng;
use strata_core::state::{BattleState, Companion, Memory, Mood, Omen};
use strata_core::{
    ActKind, BattleAction, BattleOutcome, Command, GameState, ItemKind, KeyItem, Mode, ALL_SPECIES,
};

use crate::corpus::Corpus;
use crate::play::{bases, stir, Player, TAGS};
use crate::prose::{bare, is_line, quotes, BATTLE};

const HELD: [KeyItem; 3] = [KeyItem::FieldGlass, KeyItem::StrataCharm, KeyItem::OwlFeather];

/// Everything there is to do in a battle.
fn actions() -> Vec<BattleAction> {
    let mut all = vec![BattleAction::Fight, BattleAction::Befriend, BattleAction::Skill, BattleAction::Flee, BattleAction::Speak];
    all.extend(ActKind::ALL.map(BattleAction::Act));
    all.extend(ItemKind::ALL.map(BattleAction::Item));
    all.extend([0, 1, 2, 3, 9].map(BattleAction::SwapCompanion));
    all
}

/// One creature of each distinctive with each skill it comes with, and nobody.
fn leads() -> Vec<Option<u8>> {
    let mut seen = BTreeSet::new();
    std::iter::once(None)
        .chain(ALL_SPECIES.iter().filter(|s| seen.insert((s.distinctive, format!("{:?}", s.skill_kind)))).map(|s| Some(s.id)))
        .collect()
}

fn ongoing(s: &GameState) -> bool {
    s.battle.as_ref().is_some_and(|b| b.outcome == BattleOutcome::Ongoing)
}

/// Some of the three things that make Trust quicker.
fn hold(s: &mut GameState, which: usize) {
    HELD.into_iter().enumerate().for_each(|(i, k)| if which >> i & 1 == 1 { s.add_key(k) } else { s.remove_key(k) });
}

/// Whose battle it is: anybody's, a guardian's, or one of the Doorstep's own.
fn tag(n: usize) -> (Option<String>, bool) {
    match n % 5 {
        0 | 1 => (None, false),
        2 | 3 => (Some(TAGS[n / 5 % 9].into()), true),
        _ => (Some(["doorstep_fern", "doorstep_note", "nothing"][n / 5 % 3].into()), n % 2 == 0),
    }
}

/// Every creature against every kind of companion, with everything done to it once, beginning
/// somewhere else each time.
fn everybody(c: &mut Corpus, half: usize, bases: &[GameState]) {
    // Whatever ends a battle comes last.
    let ends = [BattleAction::Befriend, BattleAction::Flee];
    let all: Vec<BattleAction> = actions().into_iter().filter(|a| !ends.contains(a)).collect();
    let leads = leads();
    for foe in 0..ALL_SPECIES.len() {
        for (k, lead) in leads.iter().enumerate() {
            let n = foe * leads.len() + k;
            if n % 2 != half {
                continue;
            }
            let mut s = bases[n / 2 % bases.len()].clone();
            s.party = lead.iter().chain(&[(foe as u8 + 1) % 64, 7]).map(|id| Companion::new(*id, 1 + n as u32 % 4, 0, "Somewhere")).collect();
            if lead.is_none() {
                s.party.iter_mut().for_each(|c| c.hp = 0);
            } else if n % 3 == 0 {
                s.party[0].mood = Mood::Eager;
            }
            ItemKind::ALL.into_iter().for_each(|i| s.add_item(i, 2));
            (s.player.hp, s.player.sp) = (s.player.max_hp, s.player.max_sp);
            hold(&mut s, n / 2);
            let (tag, boss) = tag(n);
            begin_battle(&mut s, foe as u8, 1 + n as u32 % 7, boss, tag, "Somewhere".into());
            let b = s.battle.as_mut().unwrap();
            // Long enough to be seen through.
            (b.enemy_hp, b.enemy_max_hp) = (b.enemy_max_hp * 3, b.enemy_max_hp * 3);
            let mut p = Player::new("a battle with everybody", s);
            for action in (0..all.len()).map(|i| all[(i + n * 7) % all.len()]).chain(ends) {
                if !ongoing(&p.game.state) || !p.take(c, Command::BattleAction(action)) {
                    break;
                }
                // Heard out, and left as it was.
                if p.game.state.mode == Mode::Dialogue {
                    p.take(c, Command::Cancel);
                }
            }
            p.take(c, Command::Confirm);
            p.end(c);
        }
    }
}

/// Somebody who does one thing more than the rest, until it is over and they have walked off.
fn by_chance(c: &mut Corpus, half: usize, bases: &[GameState]) {
    let all = actions();
    for n in (0..64 * 16usize).filter(|n| n % 2 == half) {
        let mut dice = Rng::new(n as u64 ^ 0xF1_6875);
        let mut s = bases[n / 2 % bases.len()].clone();
        stir(&mut s, &mut dice);
        hold(&mut s, dice.range(0, 7) as usize);
        if dice.chance(25) {
            s.player.map_id = "doorstep".into();
        }
        if dice.chance(50) {
            s.set_flag("mentor_met");
        }
        let foe = (n % 64) as u8;
        let (tag, boss) = tag(dice.range(0, 200) as usize);
        if let Some(tag) = tag.as_ref().filter(|_| dice.chance(50)) {
            let mut of = || [0, -3, 5, -60, 90][dice.range(0, 4) as usize];
            s.run.omens.insert(tag.clone(), Omen { trust: of(), hp: of(), atk: of() });
        }
        if dice.chance(50) {
            s.run.memories.insert(foe, [Memory::LeftFree, Memory::Dealt, Memory::Pressed][dice.range(0, 2) as usize]);
        }
        if dice.chance(20) {
            s.party.push(Companion::new(foe, 1, 0, "Somewhere"));
            s.party.truncate(3);
        }
        begin_battle(&mut s, foe, 1 + dice.range(0, 11), boss, tag, "Somewhere".into());
        let often = [
            Some(BattleAction::Fight), Some(BattleAction::Skill), Some(BattleAction::Befriend), Some(BattleAction::Speak),
            Some(BattleAction::Act(ALL_SPECIES[foe as usize].preferred_acts[0])), None,
        ][n / 64 % 6];
        let mut p = Player::new("a battle to its end", s);
        for _ in 0..90 {
            let s = &p.game.state;
            let cmd = if s.battle.is_none() {
                break;
            } else if s.mode == Mode::Dialogue {
                [Command::Confirm, Command::Confirm, Command::Select(dice.range(0, 3) as usize)][dice.range(0, 2) as usize].clone()
            } else if ongoing(s) && s.battle.as_ref().unwrap().trust >= 75 && dice.chance(30) {
                Command::BattleAction(BattleAction::Befriend)
            } else {
                match often {
                    Some(action) if dice.chance(60) => Command::BattleAction(action),
                    _ if dice.chance(10) => [Command::Confirm, Command::Cancel, Command::Move(strata_core::Dir::Up)][dice.range(0, 2) as usize].clone(),
                    _ => Command::BattleAction(all[dice.range(0, all.len() as u32 - 1) as usize]),
                }
            };
            if !p.take(c, cmd) {
                break;
            }
        }
        p.end(c);
    }
}

/// A battle stood where the next turn decides something, and each thing done there, twice.
fn edges(c: &mut Corpus, half: usize, bases: &[GameState]) {
    type Edge = fn(&mut GameState, &mut BattleState);
    let edges: [Edge; 27] = [
        |_, b| b.enemy_hp = 1,
        |_, b| (b.enemy_hp, b.boss_tag, b.is_boss) = (1, Some("ordeal".into()), true),
        |_, b| b.trust = 24,
        |_, b| b.trust = 25,
        |_, b| b.trust = 49,
        |_, b| b.trust = 74,
        |_, b| b.trust = 75,
        |_, b| (b.trust, b.tidestone_used) = (74, true),
        |_, b| (b.trust, b.tidestone_used) = (75, true),
        |_, b| b.trust = 99,
        |_, b| b.trust = 100,
        |s, b| (s.player.hp, b.enemy_atk) = (1, 60),
        |s, b| {
            s.player.map_id = "doorstep".into();
            (s.player.hp, b.enemy_atk) = (1, 60);
        },
        |s, b| {
            s.party.iter_mut().for_each(|c| c.hp = 1);
            b.enemy_atk = 60;
        },
        |s, b| {
            s.party.iter_mut().skip(1).for_each(|c| c.hp = 0);
            s.party.iter_mut().take(1).for_each(|c| c.hp = 1);
            b.enemy_atk = 40;
        },
        |s, _| s.party.clear(),
        |s, _| s.player.sp = 3,
        |s, _| s.player.sp = 4,
        |s, _| s.inventory.clear(),
        |s, b| {
            s.inventory = ItemKind::ALL.into_iter().map(|i| (i, 1)).collect();
            (b.ward_turns, b.soften_turns) = (1, 1);
        },
        |_, b| (b.ward_turns, b.soften_turns, b.enemy_atk) = (3, 2, 1),
        |s, b| {
            // Full, and about to meet somebody already known, or somebody new.
            while s.party.len() < 3 {
                s.party.push(Companion::new(40 + s.party.len() as u8, 1, 0, "Somewhere"));
            }
            b.trust = 100;
        },
        |s, b| {
            let id = b.enemy_id;
            s.sanctuary.push(Companion::new(id, 1, 0, "Somewhere"));
            b.trust = 100;
        },
        |s, b| {
            // Several levels at once, for everybody.
            (b.enemy_hp, b.enemy_level, s.player.xp) = (1, 60, 0);
        },
        // What only a save tampered with could hold. The browser's arithmetic wraps.
        |_, b| b.enemy_atk = i32::MAX,
        |_, b| b.enemy_def = i32::MIN,
        |_, b| (b.enemy_atk, b.enemy_def, b.turn_in_battle) = (i32::MIN, i32::MAX, u32::MAX),
    ];
    let all = actions();
    for (e, edge) in edges.iter().enumerate() {
        for (a, action) in all.iter().enumerate() {
            for t in 0..8 {
                let n = (e * all.len() + a) * 8 + t;
                if n % 2 != half {
                    continue;
                }
                let mut dice = Rng::new(n as u64 ^ 0xED6E);
                let mut s = bases[(n / 2 + a) % bases.len()].clone();
                stir(&mut s, &mut dice);
                for c in &mut s.party {
                    c.lessons = [0, dice.range(0, 2), dice.range(0, LESSONS - 2)];
                    c.refit();
                    c.mood = [Mood::Calm, Mood::Eager, Mood::Tired][dice.range(0, 2) as usize];
                }
                hold(&mut s, dice.range(0, 7) as usize);
                let (tag, boss) = tag([0, 1, n / 8 * 5 + 2, n / 8 * 5 + 4][t % 4]);
                begin_battle(&mut s, dice.range(0, 63) as u8, 1 + dice.range(0, 5), boss, tag, "Somewhere".into());
                let mut b = s.battle.take().unwrap();
                edge(&mut s, &mut b);
                s.battle = Some(b);
                let mut p = Player::new("a battle at its edges", s);
                for cmd in [Command::BattleAction(*action), Command::BattleAction(*action), Command::Confirm, Command::Cancel] {
                    if !p.take(c, cmd) {
                        break;
                    }
                }
                p.end(c);
            }
        }
    }
}

/// Whether a line has all the pieces of one of Rust's, in their order.
fn is_said(line: &str, by: &str) -> bool {
    let mut at = 0;
    by.split('_').all(|piece| line[at..].find(piece).map(|i| at += i + piece.len()).is_some())
}

pub fn all(c: &mut Corpus, half: usize) {
    let bases = bases();
    everybody(c, half, &bases);
    by_chance(c, half, &bases);
    edges(c, half, &bases);
    // What is said in Rust's battles is said here, in either half. The last three are no line of
    // a log.
    let lines: BTreeSet<String> = quotes(BATTLE).into_iter().map(|q| bare(&q.says)).filter(|l| is_line(l)).collect();
    let elsewhere = ["handled above", "By the water. Rested.", "By the Roundel. Rested."];
    let unsaid: Vec<&String> = lines.iter()
        .filter(|l| !elsewhere.contains(&l.as_str()) && !c.logs.iter().any(|said| is_said(said, l))).collect();
    assert!(unsaid.is_empty(), "no battle here says {unsaid:#?}");
    // Each reason is given both ways: to whoever strikes hard, and to whoever falters.
    for (hard, soft, why) in REASONS {
        for how in [" It lands hard. ", " It barely lands. "] {
            assert!(c.logs.iter().any(|l| l.contains(&format!("{how}{why}"))), "{how}{why} is never said of {hard:?} and {soft:?}");
        }
    }
}
