//! Reads the `.graph` data files. The format, by example:
//!
//! ```text
//! @mark root_door map=grown always
//! title The Root Door
//! when chimes>=1 & !root_shut|story:mola_awake
//! :start
//! > A line of text.
//! * A choice [condition] -> node {effect, effect}
//! * A gamble -> ?good/bad/odd
//! * Decide -> end
//! * Not yet -> leave
//! ```
//!
//! `@graft id on=<dialogue id> always|sometimes` adds answers to an existing
//! conversation (or to each of several, with commas between), and `@creature <slug>` is the short form for a wild species.
//! `@talk id with=<person>` is a question for one of `folk`'s people, worded by its `ask` line.
//! `@gather id` draws threads that were one thing all along under one line of
//! their own, on the stair only: `line ...` and `threads a b c`.
//!
//! A line may have a condition, `> [hour:evening] It is out.`, and is then said after the plain
//! ones if it holds. `lead:sonus` is the nature of whoever is in front and `road:sonus` what they
//! have been taught. `hour:noon` and `market` are the same in every seed.

use alloc::{string::{String, ToString}, vec::Vec};
use super::model::*;
use crate::distinctive::Distinctive;
use crate::folk::Hour;
use crate::species::species_by_slug;
use crate::state::ItemKind;

type Res<T> = Result<T, String>;

pub fn slug_id(slug: &str) -> Res<u8> {
    species_by_slug(slug)
        .map(|s| s.id)
        .ok_or_else(|| format!("unknown species '{slug}'"))
}

fn item_kind(s: &str) -> Res<ItemKind> {
    Ok(match s {
        "salt_biscuit" => ItemKind::SaltBiscuit,
        "prism_biscuit" => ItemKind::PrismBiscuit,
        "tidestone" => ItemKind::Tidestone,
        "strata_tonic" => ItemKind::StrataTonic,
        _ => return Err(format!("unknown item '{s}'")),
    })
}

pub(super) fn nature(s: &str) -> Res<Distinctive> {
    Distinctive::ALL
        .into_iter()
        .find(|d| d.name().eq_ignore_ascii_case(s))
        .ok_or_else(|| format!("unknown distinctive '{s}'"))
}

fn num(s: &str) -> Res<i32> {
    s.trim()
        .trim_start_matches('+')
        .parse()
        .map_err(|_| format!("bad number '{s}'"))
}

/// Splits `name+3` / `name-3` into the name and the signed amount.
fn signed(s: &str) -> Res<(&str, i32)> {
    let at = s
        .rfind(['+', '-'])
        .ok_or_else(|| format!("expected an amount in '{s}'"))?;
    Ok((&s[..at], num(&s[at..])?))
}

pub fn parse_cond(raw: &str) -> Res<Cond> {
    let mut clauses = Vec::new();
    for clause in raw.split('&') {
        let mut lits = Vec::new();
        for lit in clause.split('|') {
            lits.push(parse_literal(lit.trim())?);
        }
        clauses.push(lits);
    }
    Ok(Cond { clauses })
}

fn parse_literal(raw: &str) -> Res<Literal> {
    let (negated, body) = match raw.strip_prefix('!') {
        Some(rest) => (true, rest.trim()),
        None => (false, raw),
    };
    if body.is_empty() {
        return Err("empty condition".to_string());
    }
    let (name, amount, at_most) = if let Some((n, v)) = body.split_once(">=") {
        (n.trim(), Some(num(v)?), false)
    } else if let Some((n, v)) = body.split_once("<=") {
        (n.trim(), Some(num(v)?), true)
    } else {
        (body, None, false)
    };
    let term = match (name, amount) {
        ("chimes", Some(n)) => Term::Chimes(n),
        ("party", Some(n)) => Term::Party(n),
        ("pebbles", Some(n)) => Term::Pebbles(n),
        ("kith", Some(n)) => Term::Kith(n),
        ("fights", Some(n)) => Term::Fights(n),
        (other, Some(n)) => {
            if let Some(item) = other.strip_prefix("item:") {
                Term::Item(item_kind(item)?, n)
            } else if let Some(l) = Lean::from_key(other) {
                Term::Tally(l, n)
            } else {
                return Err(format!("unknown measure '{other}'"));
            }
        }
        (other, None) => {
            if let Some(l) = other.strip_prefix("lean:") {
                Term::Leaning(Lean::from_key(l).ok_or_else(|| format!("unknown lean '{l}'"))?)
            } else if let Some(f) = other.strip_prefix("story:") {
                Term::Story(f.to_string())
            } else if let Some(s) = other.strip_prefix("with:") {
                Term::With(slug_id(s)?)
            } else if let Some(s) = other.strip_prefix("friend:") {
                Term::Friend(slug_id(s)?)
            } else if let Some(s) = other.strip_prefix("lead:") {
                Term::Lead(nature(s)?)
            } else if let Some(s) = other.strip_prefix("road:") {
                Term::Road(nature(s)?)
            } else if let Some(s) = other.strip_prefix("hour:") {
                Term::Hour(match s {
                    "morning" => Hour::Morning,
                    "noon" => Hour::Noon,
                    "evening" => Hour::Evening,
                    _ => return Err(format!("unknown hour '{s}'")),
                })
            } else if other == "market" {
                Term::Market
            } else if other.contains(':') || other.contains(' ') {
                return Err(format!("unknown condition '{other}'"));
            } else {
                Term::Flag(other.to_string())
            }
        }
    };
    Ok(Literal {
        negated,
        at_most,
        term,
    })
}

pub fn parse_effects(raw: &str) -> Res<Vec<Effect>> {
    raw.split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(parse_effect)
        .collect()
}

fn parse_effect(raw: &str) -> Res<Effect> {
    match raw {
        "heal" => return Ok(Effect::Heal),
        "join" => return Ok(Effect::JoinFoe),
        "part" => return Ok(Effect::PartFoe),
        "kith" => return Ok(Effect::Kith),
        "unpick" => return Ok(Effect::Unpick),
        _ => {}
    }
    if let Some((kind, rest)) = raw.split_once(':') {
        return Ok(match kind {
            "flag" => Effect::Flag(rest.to_string()),
            "join" => Effect::Join(slug_id(rest)?),
            "win" => Effect::Win(rest.to_string()),
            "fight" => Effect::Fight(rest.to_string()),
            "shut" => Effect::Shut(rest.to_string()),
            "item" => {
                let (n, v) = signed(rest)?;
                Effect::Item(item_kind(n)?, v)
            }
            "standing" => {
                let (n, v) = signed(rest)?;
                Effect::Standing(n.to_string(), v)
            }
            "stray" => {
                let (map, slug) = rest
                    .split_once(':')
                    .ok_or_else(|| format!("bad stray '{raw}'"))?;
                Effect::Stray(map.to_string(), slug_id(slug)?)
            }
            "spar" => {
                let (slug, lvl) = rest
                    .split_once(':')
                    .ok_or_else(|| format!("bad spar '{raw}'"))?;
                Effect::Spar(slug_id(slug)?, num(lvl)? as u32)
            }
            "omen" => {
                let (tag, what) = rest
                    .split_once(':')
                    .ok_or_else(|| format!("bad omen '{raw}'"))?;
                let (n, v) = signed(what)?;
                let k = match n {
                    "trust" => OmenKind::Trust,
                    "hp" => OmenKind::Hp,
                    "atk" => OmenKind::Atk,
                    _ => return Err(format!("bad omen '{raw}'")),
                };
                Effect::Omen(tag.to_string(), k, v)
            }
            _ => return Err(format!("unknown effect '{raw}'")),
        });
    }
    let (n, v) = signed(raw)?;
    Ok(match n {
        "pebbles" => Effect::Pebbles(v),
        "hp" => Effect::Hp(v),
        "xp" => Effect::Xp(v as u32),
        "bond" => Effect::Bond(v as u32),
        "trust" => Effect::Trust(v),
        "ire" => Effect::Ire(v),
        "hurt" => Effect::Hurt(v),
        _ => match Lean::from_key(n) {
            Some(l) if v > 0 => Effect::Tally(l, v as u32),
            _ => return Err(format!("unknown effect '{raw}'")),
        },
    })
}

/// `text {effects}` into its two halves.
fn split_effects(raw: &str) -> Res<(&str, Vec<Effect>)> {
    match raw.split_once('{') {
        Some((head, tail)) => {
            let body = tail
                .trim_end()
                .strip_suffix('}')
                .ok_or_else(|| format!("unclosed effects in '{raw}'"))?;
            Ok((head.trim(), parse_effects(body)?))
        }
        None => Ok((raw.trim(), Vec::new())),
    }
}

fn parse_choice(raw: &str) -> Res<Choice> {
    let (head, effects) = split_effects(raw)?;
    let (left, target) = head
        .rsplit_once("->")
        .ok_or_else(|| format!("choice without a target: '{raw}'"))?;
    let left = left.trim();
    let (label, cond) = match left.split_once('[') {
        Some((l, c)) => (
            l.trim(),
            parse_cond(
                c.strip_suffix(']')
                    .ok_or_else(|| format!("unclosed condition in '{raw}'"))?,
            )?,
        ),
        None => (left, Cond::default()),
    };
    let target = match target.trim() {
        "end" => Target::End,
        "leave" => Target::Leave,
        t => match t.strip_prefix('?') {
            Some(list) => Target::Roll(list.split('/').map(|s| s.trim().to_string()).collect()),
            None => Target::Node(t.to_string()),
        },
    };
    Ok(Choice {
        label: label.to_string(),
        cond,
        target,
        effects,
    })
}

pub fn parse_into(graph: &mut Graph, file: &str, raw: &str) -> Res<()> {
    let mut block: Vec<(usize, &str)> = Vec::new();
    let at = |n: usize, e: String| format!("{file}:{n}: {e}");
    for (i, line) in raw.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if line.starts_with('@') && !block.is_empty() {
            parse_block(graph, &block).map_err(|(n, e)| at(n, e))?;
            block.clear();
        }
        block.push((i + 1, line));
    }
    if !block.is_empty() {
        parse_block(graph, &block).map_err(|(n, e)| at(n, e))?;
    }
    Ok(())
}

fn parse_block(graph: &mut Graph, block: &[(usize, &str)]) -> Result<(), (usize, String)> {
    let (n0, head) = block[0];
    let mut words = head.split_whitespace();
    let kind = words.next().unwrap_or("");
    let id = words
        .next()
        .ok_or((n0, "block without a name".to_string()))?
        .to_string();
    let rest: Vec<&str> = words.collect();
    let opt = |key: &str| rest.iter().find_map(|w| w.strip_prefix(key));
    let body = &block[1..];
    match kind {
        "@mark" | "@graft" | "@talk" => {
            let optional = match (rest.contains(&"always"), rest.contains(&"sometimes")) {
                (false, false) if kind == "@talk" => false,
                (true, false) => false,
                (false, true) => true,
                _ => return Err((n0, "say 'always' or 'sometimes'".to_string())),
            };
            let mut hub = Hub {
                id,
                title: String::new(),
                who: None,
                anchor: Anchor::Creature(0),
                optional,
                when: Cond::default(),
                nodes: Vec::new(),
            };
            let mut keep = String::new();
            for &(n, line) in body {
                parse_hub_line(&mut hub, &mut keep, line).map_err(|e| (n, e))?;
            }
            hub.anchor = if kind == "@talk" {
                Anchor::Talk {
                    person: opt("with=").ok_or((n0, "talk with nobody".to_string()))?.to_string(),
                    ask: keep,
                }
            } else if kind == "@mark" {
                Anchor::Mark {
                    map: opt("map=").ok_or((n0, "mark without a map".to_string()))?.to_string(),
                }
            } else {
                Anchor::Graft {
                    dialogue: opt("on=")
                        .ok_or((n0, "graft without a conversation".to_string()))?
                        .to_string(),
                    keep,
                }
            };
            graph.hubs.push(hub);
        }
        "@creature" => {
            let hub = parse_creature(&id, body)?;
            graph.hubs.push(hub);
        }
        "@tells" => {
            for &(n, line) in body {
                let text = line
                    .strip_prefix("> ")
                    .ok_or((n, "a tell is a '>' line".to_string()))?;
                graph.tells.push((id.clone(), text.to_string()));
            }
        }
        "@thread" if rest.is_empty() => {
            let thread = super::threads::parse_thread(graph, id, body, n0)?;
            graph.threads.push(thread);
        }
        "@gather" if rest.is_empty() => {
            let mut gather = Gather { id, line: String::new(), threads: Vec::new() };
            for &(n, line) in body {
                let (k, v) = line
                    .split_once(' ')
                    .ok_or((n, format!("bad gather line '{line}'")))?;
                match k {
                    "line" if gather.line.is_empty() => gather.line = v.to_string(),
                    "threads" if gather.threads.is_empty() => {
                        gather.threads = v.split_whitespace().map(String::from).collect();
                    }
                    _ => return Err((n, format!("unknown or repeated gather line '{k}'"))),
                }
            }
            if gather.line.is_empty()
                || gather.line.ends_with('?')
                || gather.line.chars().count() > 215
                || gather.threads.len() < 2
                || gather.threads.len() > 5
                || gather.threads.iter().any(|t| graph.threads.iter().all(|x| x.id != *t))
            {
                return Err((n0, format!("incomplete gather {}", gather.id)));
            }
            if graph.gathers.iter().any(|g| {
                g.id == gather.id || g.threads.iter().any(|t| gather.threads.contains(t))
            }) {
                return Err((n0, format!("repeated gather or thread in {}", gather.id)));
            }
            graph.gathers.push(gather);
        }
        "@ending" => {
            let mut e = Ending {
                id,
                title: String::new(),
                when: Cond::default(),
                hum: String::new(),
                homecoming: Vec::new(),
                close: Vec::new(),
                takes: String::new(),
                echo: String::new(),
            };
            for &(n, line) in body {
                let (k, v) = line
                    .split_once(' ')
                    .ok_or((n, format!("bad ending line '{line}'")))?;
                match k {
                    "title" => e.title = v.to_string(),
                    "when" => e.when = parse_cond(v).map_err(|x| (n, x))?,
                    "hum" => e.hum = v.to_string(),
                    "home" => e.homecoming.push(v.to_string()),
                    "close" => e.close.push(v.to_string()),
                    "takes" if e.takes.is_empty() => e.takes = v.to_string(),
                    "echo" => e.echo = v.to_string(),
                    _ => return Err((n, format!("unknown ending line '{k}'"))),
                }
            }
            if e.takes.chars().count() > 215 || e.takes.ends_with('?') {
                return Err((n0, format!("the ending {} takes up too much", e.id)));
            }
            graph.endings.push(e);
        }
        _ => return Err((n0, format!("unknown block '{kind}'"))),
    }
    Ok(())
}

fn parse_hub_line(hub: &mut Hub, keep: &mut String, line: &str) -> Res<()> {
    if let Some(id) = line.strip_prefix(':') {
        if matches!(id.trim(), "end" | "leave") {
            return Err(format!("'{id}' is a way out, not a node name"));
        }
        hub.nodes.push(Node {
            id: id.trim().to_string(),
            who: hub.who,
            lines: Vec::new(),
            asides: Vec::new(),
            choices: Vec::new(),
        });
        return Ok(());
    }
    if let Some(text) = line.strip_prefix("> ") {
        let node = hub.nodes.last_mut().ok_or("text before any node")?;
        match text.strip_prefix('[') {
            Some(_) if node.lines.is_empty() => return Err("a node needs a plain line first".into()),
            Some(rest) => {
                let (cond, text) = rest.split_once("] ").ok_or("unclosed condition")?;
                node.asides.push((parse_cond(cond)?, text.to_string()));
            }
            None => node.lines.push(text.to_string()),
        }
        return Ok(());
    }
    if let Some(choice) = line.strip_prefix("* ") {
        let c = parse_choice(choice)?;
        hub.nodes
            .last_mut()
            .ok_or("choice before any node")?
            .choices
            .push(c);
        return Ok(());
    }
    let (k, v) = line
        .split_once(' ')
        .ok_or_else(|| format!("bad line '{line}'"))?;
    match k {
        "title" => hub.title = v.to_string(),
        "keep" | "ask" => *keep = v.to_string(),
        "when" => hub.when = parse_cond(v)?,
        "who" => {
            let id = Some(slug_id(v)?);
            match hub.nodes.last_mut() {
                Some(n) => n.who = id,
                None => hub.who = id,
            }
        }
        _ => return Err(format!("unknown line '{k}'")),
    }
    Ok(())
}

/// A wild species in short form: an opening, three approaches of which one is
/// right this run, terms if you read it well, and trouble if you did not.
fn parse_creature(slug: &str, body: &[(usize, &str)]) -> Result<Hub, (usize, String)> {
    let n0 = body.first().map(|b| b.0).unwrap_or(0);
    let sp = species_by_slug(slug).ok_or((n0, format!("unknown species '{slug}'")))?;
    let blank = |id: &str| Node {
        id: id.to_string(),
        who: Some(sp.id),
        lines: Vec::new(),
        asides: Vec::new(),
        choices: Vec::new(),
    };
    let (mut start, mut near, mut turn) = (blank("start"), blank("near"), blank("turn"));
    let mut extra: Vec<Node> = Vec::new();
    for &(n, line) in body {
        if let Some(id) = line.strip_prefix(':') {
            let id = id.trim();
            if matches!(id, "end" | "leave" | "start" | "near" | "turn") {
                return Err((n, format!("'{id}' cannot be an extra creature node")));
            }
            extra.push(blank(id));
            continue;
        }
        if let Some(text) = line.strip_prefix("> ") {
            let node = extra.last_mut().unwrap_or(&mut start);
            match text.strip_prefix('[') {
                Some(_) if node.lines.is_empty() => {
                    return Err((n, "a node needs a plain line first".into()));
                }
                Some(rest) => {
                    let (cond, body) = rest
                        .split_once("] ")
                        .ok_or((n, "unclosed condition".into()))?;
                    node.asides
                        .push((parse_cond(cond).map_err(|e| (n, e))?, body.to_string()));
                }
                None => node.lines.push(text.to_string()),
            }
            continue;
        }
        if let Some(choice) = line.strip_prefix("* ") {
            let c = parse_choice(choice).map_err(|e| (n, e))?;
            let node = extra.last_mut().unwrap_or(&mut start);
            node.choices.push(c);
            continue;
        }
        let (k, v) = line
            .split_once(' ')
            .ok_or((n, format!("bad line '{line}'")))?;
        let (text, extra_eff) = split_effects(v).map_err(|e| (n, e))?;
        let push = |node: &mut Node, target: Target, base: Vec<Effect>| {
            let mut effects = base;
            effects.extend(extra_eff.clone());
            node.choices.push(Choice {
                label: text.to_string(),
                cond: Cond::default(),
                target,
                effects,
            });
        };
        match k {
            "near" => near.lines.push(v.to_string()),
            "turn" => turn.lines.push(v.to_string()),
            "give" => push(&mut start, Target::Read(Appetite::Hungry), vec![]),
            "ask" => push(&mut start, Target::Read(Appetite::Lonely), vec![]),
            "wait" => push(&mut start, Target::Read(Appetite::Wary), vec![]),
            "walk" => push(
                &mut near,
                Target::End,
                vec![Effect::JoinFoe, Effect::Tally(Lean::Listen, 1)],
            ),
            "free" => push(
                &mut near,
                Target::End,
                vec![Effect::Kith, Effect::Tally(Lean::Hush, 1)],
            ),
            "deal" => push(
                &mut near,
                Target::End,
                vec![Effect::PartFoe, Effect::Tally(Lean::Bargain, 1)],
            ),
            "amend" => push(&mut turn, Target::End, vec![Effect::Trust(30)]),
            "press" => push(
                &mut turn,
                Target::End,
                vec![
                    Effect::Hurt(14),
                    Effect::Ire(2),
                    Effect::Tally(Lean::Strike, 1),
                ],
            ),
            _ => return Err((n, format!("unknown creature line '{k}'"))),
        }
    }
    if start.choices.len() < 3 || near.choices.len() != 3 || turn.choices.len() != 2 {
        return Err((n0, format!("creature '{slug}' is missing an answer")));
    }
    let mut nodes = vec![start, near, turn];
    nodes.extend(extra);
    Ok(Hub {
        id: format!("creature:{slug}"),
        title: sp.name.to_string(),
        who: Some(sp.id),
        anchor: Anchor::Creature(sp.id),
        optional: false,
        when: Cond::default(),
        nodes,
    })
}
