//! The shell that is typed at. It knows the game by the seam and by nothing else.
use std::io::{self, BufRead, Write};

use strata_core::seam::{
    ActKind, BattleAction, Command, Dir, GameView, ItemKind, MapEntityView, Session, TendKind,
    TileKind, ViewWriter,
};

fn in_battle(g: &Session) -> bool {
    g.glance().mode == "battle"
}

pub fn play(seed: u64, describe: bool, ashore: bool) {
    let mut g = if ashore { Session::ashore(seed) } else { Session::new(seed) };
    if !ashore {
        g.tell(Command::Confirm);
    }
    show(&g, describe);
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    loop {
        print!("strata> ");
        let _ = stdout.flush();
        let mut line = String::new();
        if stdin.lock().read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let act = |a| Command::BattleAction(BattleAction::Act(a));
        let trimmed = line.trim();
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        let cmd = match parts.as_slice() {
            ["n" | "u" | "up"] => Command::Move(Dir::Up),
            ["s" | "d" | "down"] => Command::Move(Dir::Down),
            ["w" | "l" | "left"] => Command::Move(Dir::Left),
            ["e" | "r" | "right"] => Command::Move(Dir::Right),
            ["a" | "ok" | "enter" | "confirm"] => Command::Confirm,
            ["b" | "cancel"] => Command::Cancel,
            ["m" | "menu"] => Command::OpenMenu,
            ["fight"] => Command::BattleAction(BattleAction::Fight),
            ["speak"] => Command::BattleAction(BattleAction::Speak),
            ["befriend"] => Command::BattleAction(BattleAction::Befriend),
            ["skill"] => Command::BattleAction(BattleAction::Skill),
            ["flee"] => Command::BattleAction(BattleAction::Flee),
            ["inspect"] => act(ActKind::Inspect),
            ["listen"] => act(ActKind::Listen),
            ["offer"] => act(ActKind::Offer),
            ["mirror"] => act(ActKind::Mirror),
            ["soothe"] => act(ActKind::Soothe),
            ["use" | "item", rest @ ..] => {
                let query = rest.join(" ");
                let Some(kind) = parse_item(&query) else {
                    println!("Items: salt (Salt Biscuit), prism (Prism Biscuit), tidestone, tonic (Strata Tonic)");
                    continue;
                };
                if in_battle(&g) {
                    Command::BattleAction(BattleAction::Item(kind))
                } else {
                    Command::UseFieldItem(kind)
                }
            }
            ["lead", slot] => match slot.parse::<usize>() {
                Ok(n) if n >= 1 => {
                    if in_battle(&g) {
                        Command::BattleAction(BattleAction::SwapCompanion(n - 1))
                    } else {
                        Command::Lead(n - 1)
                    }
                }
                _ => {
                    println!("Usage: lead <party slot 1-3>");
                    continue;
                }
            },
            ["feed"] => Command::TendCompanion {
                index: 0,
                kind: TendKind::Feed,
            },
            ["feed", slot] => match slot.parse::<usize>() {
                Ok(n) if n >= 1 => Command::TendCompanion {
                    index: n - 1,
                    kind: TendKind::Feed,
                },
                _ => {
                    println!("Usage: feed [party slot 1-3]");
                    continue;
                }
            },
            ["swap", p, s] => match (p.parse::<usize>(), s.parse::<usize>()) {
                (Ok(pi), Ok(si)) if pi >= 1 && si >= 1 => Command::SwapParty {
                    party_idx: pi - 1,
                    sanctuary_idx: si - 1,
                },
                _ => {
                    println!("Usage: swap <party slot> <sanctuary slot>");
                    continue;
                }
            },
            ["party"] => {
                show_party(&g.view());
                continue;
            }
            ["bag"] => {
                show_bag(&g.view());
                continue;
            }
            ["journal"] => {
                show_journal(&g.view());
                continue;
            }
            ["json"] => {
                let mut text = String::new();
                ViewWriter::default().write(&g, &mut text);
                println!("{text}");
                continue;
            }
            ["look"] => {
                look(&g);
                continue;
            }
            ["quit" | "q"] => break,
            _ => match trimmed.parse::<usize>() {
                Ok(n) if n >= 1 => Command::Select(n - 1),
                _ => {
                    println!(
                        "Commands: n/s/e/w, a (confirm), b (cancel), m (menu), 1-9 (answer), \
                         look (what is on this map, nearest first), party, bag, journal, \
                         use <item>, lead <slot>, feed [slot], swap <party> <sanctuary>, json, quit\n\
                         In battle: fight, speak, inspect, listen, offer, mirror, soothe, \
                         befriend, skill, item <name>, lead <slot>, flee"
                    );
                    continue;
                }
            },
        };
        g.tell(cmd);
        show(&g, describe);
    }
}

fn parse_item(query: &str) -> Option<ItemKind> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    match q.as_str() {
        "salt" | "salt biscuit" | "salt_biscuit" => Some(ItemKind::SaltBiscuit),
        "prism" | "prism biscuit" | "prism_biscuit" => Some(ItemKind::PrismBiscuit),
        "tide" | "tidestone" => Some(ItemKind::Tidestone),
        "tonic" | "strata tonic" | "strata_tonic" => Some(ItemKind::StrataTonic),
        _ => ItemKind::ALL
            .into_iter()
            .find(|it| it.name().to_ascii_lowercase().starts_with(&q)),
    }
}

fn show_party(v: &GameView) {
    if v.party.is_empty() {
        println!("Party: none");
    } else {
        println!("Party:");
        for (i, c) in v.party.iter().enumerate() {
            let lead = if i == 0 { " [lead]" } else { "" };
            let roads = if c.roads.is_empty() {
                String::new()
            } else {
                format!(" | roads: {}", c.roads.join(", "))
            };
            println!(
                "  {}. {} ({}) Lv {} HP {}/{} {} ({}/{} lessons){lead}{roads}",
                i + 1,
                c.name,
                c.distinctive,
                c.level,
                c.hp,
                c.max_hp,
                c.mood,
                c.lessons,
                c.lessons_max
            );
        }
    }
    if !v.sanctuary.is_empty() {
        println!("Sanctuary:");
        for (i, c) in v.sanctuary.iter().enumerate() {
            println!(
                "  {}. {} ({}) Lv {} HP {}/{}",
                i + 1,
                c.name,
                c.distinctive,
                c.level,
                c.hp,
                c.max_hp
            );
        }
    }
}

fn show_bag(v: &GameView) {
    println!("Bag ({} pebbles):", v.pebbles);
    for it in &v.items {
        println!("  {} ×{} — {}", it.name, it.qty, it.desc);
    }
    if !v.key_items.is_empty() {
        println!(
            "Key items: {}",
            v.key_items
                .iter()
                .map(|k| k.name)
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if !v.abilities.is_empty() {
        println!("Abilities: {}", v.abilities.join(", "));
    }
    if !v.chimes.is_empty() {
        println!("Chimes: {}", v.chimes.join(", "));
    }
}

fn beat_total(v: &GameView) -> &'static str {
    if v.act.starts_with("III") { "/12" } else { "" }
}

fn show_journal(v: &GameView) {
    println!(
        "Beat {}{}: {} ({})",
        v.current_beat_index, beat_total(v), v.current_beat_label, v.act
    );
    if let Some(when) = &v.when {
        println!("{when}");
    }
    for t in &v.threads {
        let edge = match t.status {
            "gone-by" => "·",
            "tied" => "║",
            _ => "┊",
        };
        println!("{edge} {} — {}", t.place, t.question);
        if let Some(line) = t.kept {
            println!("{edge} {line}");
        }
    }
    for b in v.beats.iter().filter(|b| !b.label.is_empty()) {
        println!("{} — {}", b.label, b.summary);
    }
    if v.flags.iter().any(|f| f == "called_to_adventure") {
        println!("{}", v.hum);
    }
    for d in &v.decisions {
        let note = if d.unpicked { " (unpicked)" } else { "" };
        println!("  {} — {}{note}", d.place, d.choice);
    }
}

fn show_menu(v: &GameView) {
    let tabs = ["Party", "Bag", "Bestiary", "Journal"];
    let bar: Vec<String> = tabs
        .iter()
        .enumerate()
        .map(|(i, name)| {
            if i == v.menu_tab {
                format!("[{name}]")
            } else {
                (*name).to_string()
            }
        })
        .collect();
    println!("Menu: {} (e/w tab, b close)", bar.join(" · "));
    match v.menu_tab {
        0 => show_party(v),
        1 => show_bag(v),
        2 => {
            println!(
                "Bestiary: seen {}/{}, befriended {}/{}",
                v.seen_count, v.total_species, v.befriend_count, v.total_species
            );
            let seen: Vec<String> = v
                .bestiary
                .iter()
                .filter(|b| b.seen)
                .map(|b| {
                    if b.befriended {
                        format!("{}*", b.name)
                    } else {
                        b.name.to_string()
                    }
                })
                .collect();
            if !seen.is_empty() {
                println!("  {}", seen.join(", "));
            }
        }
        _ => show_journal(v),
    }
}

fn show(g: &Session, describe: bool) {
    let v = g.view();
    if let Some(d) = &v.dialogue {
        println!("{}: {}", d.speaker, d.text);
        for (i, c) in d.choices.iter().enumerate() {
            println!("  {}. {c}", i + 1);
        }
    } else if let Some(b) = &v.battle {
        let lead_str = v.party.first().map_or_else(
            || String::new(),
            |c| format!(" | Lead: {} ({}) HP {}/{}", c.name, c.distinctive, c.hp, c.max_hp),
        );
        println!(
            "{} ({}) HP {}/{} Trust {}/{} | You HP {}/{} SP {}{lead_str}",
            b.enemy_name,
            b.distinctive,
            b.enemy_hp,
            b.enemy_max_hp,
            b.trust,
            b.trust_needed,
            v.hp,
            v.max_hp,
            v.sp
        );
        let mut hints = Vec::new();
        if b.strikes != "even" || b.struck != "even" {
            hints.push(format!("strikes {}, struck {}", b.strikes, b.struck));
        }
        if !b.preferred_acts.is_empty() {
            hints.push(format!("prefers {}", b.preferred_acts.join(", ")));
        }
        if b.can_speak {
            hints.push("speak available".to_string());
        }
        if !hints.is_empty() {
            println!("  [{}]", hints.join(" | "));
        }
        for l in &b.log {
            println!("  {l}");
        }
    } else if v.mode == "menu" {
        show_menu(&v);
    } else if let ("victory", Some(e)) = (v.mode, &v.ending) {
        println!("{}", e.title);
        for l in &e.lines {
            println!("  {l}");
        }
        println!("  Seed {}, {} turns", v.seed, v.turn);
    } else if describe {
        println!("{} ({}, {}), facing {}. HP {}/{} SP {}/{} Lv {} | Beat {}{}: {}",
            v.map.name, v.player_x, v.player_y, v.facing, v.hp, v.max_hp,
            v.sp, v.max_sp, v.level, v.current_beat_index, beat_total(&v), v.current_beat_label);
        for (direction, dx, dy) in [
            ("North", 0, -1), ("East", 1, 0), ("South", 0, 1), ("West", -1, 0),
        ] {
            let (x, y) = (v.player_x + dx, v.player_y + dy);
            let mut detail = g.tile(x, y).as_str().replace('_', " ");
            if !g.walkable(x, y) {
                detail.push_str(" (blocked)");
            }
            for e in v.map.entities.iter().filter(|e| e.x == x && e.y == y) {
                if let Some(name) = label(e) {
                    detail.push_str(&format!(", {name}"));
                }
            }
            println!("{direction} {detail}");
        }
    } else {
        println!("{}", ascii(g, &v));
    }
    if let Some(t) = &v.toast {
        println!("* {t}");
    }
}

/// The whole map in characters: the ground, and over it whoever and whatever is there.
fn ascii(g: &Session, v: &GameView) -> String {
    let mut out = format!(
        "[{} — {}] HP {}/{} SP {}/{} Lv {} | Beat {}{}: {}\n",
        v.map.region, v.map.name, v.hp, v.max_hp, v.sp, v.max_sp, v.level,
        v.current_beat_index, beat_total(v), v.current_beat_label
    );
    for y in 0..v.map.height {
        for x in 0..v.map.width {
            let is = |kind: &str| v.map.entities.iter().any(|e| (e.x, e.y) == (x, y) && e.kind == kind && e.active);
            out.push(if (x, y) == (v.player_x, v.player_y) {
                '@'
            } else if v.map.entities.iter().any(|e| (e.x, e.y) == (x, y) && matches!(e.kind, "npc" | "prop")) {
                'N'
            } else if is("mark") {
                '?'
            } else if is("chest") {
                'C'
            } else {
                g.tile(x, y).to_char()
            });
        }
        out.push('\n');
    }
    out
}

/// What to call something on the map. An opened cache or a creature that has gone is nothing.
fn label(e: &MapEntityView) -> Option<String> {
    match (e.active, e.kind) {
        (true, _) => Some(e.name.to_string()),
        (false, "portal") => Some(format!("{} (locked)", e.name)),
        _ => None,
    }
}

/// The ASCII map in words: people, caches, marks, doors and shrines, each by its way from here.
fn look(g: &Session) {
    let v = g.view();
    let mut found: Vec<(i32, i32, String)> = v
        .map
        .entities
        .iter()
        .filter_map(|e| Some((e.x - v.player_x, e.y - v.player_y, label(e)?)))
        .collect();
    for y in 0..v.map.height {
        for x in 0..v.map.width {
            if g.tile(x, y) == TileKind::Shrine {
                found.push((x - v.player_x, y - v.player_y, "Shrine".to_string()));
            }
        }
    }
    found.sort_by_key(|(dx, dy, _)| dx.abs() + dy.abs());
    println!("{}, {} to find", v.map.name, found.len());
    for (dx, dy, name) in found {
        let ways = [(-dy, "north"), (dy, "south"), (dx, "east"), (-dx, "west")];
        let way: Vec<String> =
            ways.iter().filter(|(n, _)| *n > 0).map(|(n, d)| format!("{n} {d}")).collect();
        println!("  {name}: {}", if way.is_empty() { "here".to_string() } else { way.join(", ") });
    }
}
