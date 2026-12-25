//! Laws for Phase 8: per-local standing variation, paired-condition partial
//! consequences in field-note voice, no spine gate asking for two distinctives,
//! Act III teaching no new rule, and writing guards.

use std::collections::{BTreeSet, HashSet};
use std::mem::discriminant;

use strata_core::folk::{self, HOUR};
use strata_core::graph::{self, graph, Anchor, Cond, Term};
use strata_core::pilot::crossings;
use strata_core::state::Companion;
use strata_core::{Chime, Distinctive, Game, GameState, ALL_SPECIES};

fn with_lead(s: &mut GameState, d: Distinctive) {
    let sp = ALL_SPECIES.iter().find(|sp| sp.distinctive == d).unwrap();
    s.party = vec![Companion::new(sp.id, 1, 0, "shallows")];
}

fn set_hour(s: &mut GameState, hour: folk::Hour) {
    let offset = match hour {
        folk::Hour::Morning => 0,
        folk::Hour::Noon => 1,
        folk::Hour::Evening => 2,
    };
    s.run.clock = Some(offset * HOUR);
}

#[test]
fn every_local_in_each_country_opens_with_a_distinct_further_line() {
    let countries: &[(&str, u32, &[&str])] = &[
        ("shallows", 0, &["hydra", "catena", "oniscus", "nodus", "anulus"]),
        ("grown", 0, &["filix", "clathrus", "arum"]),
        ("stone", 3 * HOUR, &["lacuna", "rota", "hydra"]),
        ("deep", 6 * HOUR, &["polypus", "stilla", "nodus", "anulus"]),
        ("sky", 3 * HOUR, &["cometes", "nodus", "anulus"]),
    ];
    for &(country, clock, ids) in countries {
        let mut opens = BTreeSet::new();
        let mut mores = BTreeSet::new();
        for &id in ids {
            let mut g = Game::ashore(42);
            let s = &mut g.state;
            s.player.map_id = country.into();
            s.run.clock = Some(clock);
            s.run.standing.insert(country.into(), 1);
            folk::heard(s, id);
            let d = folk::talk(s, id).expect("local should talk on second stop");
            let open = d.lines.join(" ");
            assert!(
                opens.insert(open.clone()),
                "duplicate opening line in {country} for {id}: {open}"
            );
            let more_id = format!("tell:{id}:more");
            assert!(
                d.choices.iter().any(|c| c.next_id == more_id),
                "{country}/{id} missing follow-up choice"
            );
            let (more, _) = folk::answer(s, &more_id).unwrap();
            let follow = more.lines.join(" ");
            assert!(
                mores.insert(follow.clone()),
                "duplicate follow-up line in {country} for {id}: {follow}"
            );
        }
    }
}

#[test]
fn paired_conditions_show_partial_field_notes_and_open_when_both_hold() {
    // (hub, lead_d, hour_opt, market_opt, min_chimes)
    let cases: &[(&str, Distinctive, Option<folk::Hour>, Option<bool>, usize)] = &[
        ("root_door", Distinctive::Somnus, Some(folk::Hour::Evening), None, 0),
        ("spore_cloud", Distinctive::Sonus, Some(folk::Hour::Noon), None, 0),
        ("half_statue", Distinctive::Gravitas, None, Some(true), 0),
        ("echo_well", Distinctive::Sonus, None, None, 2),
        ("drowned_stair", Distinctive::Silentium, Some(folk::Hour::Evening), None, 0),
        ("lantern_field", Distinctive::Vigilia, Some(folk::Hour::Evening), None, 0),
        ("wind_toll", Distinctive::Sonus, None, None, 3),
        ("fallen_ember", Distinctive::Gravitas, Some(folk::Hour::Morning), None, 0),
    ];
    let all_chimes = [Chime::Growth, Chime::Stone, Chime::Deep, Chime::Sky];

    for &(hub_id, lead_d, hour_opt, market_opt, min_chimes) in cases {
        let hub = graph().hub(hub_id).unwrap();
        let other_d = Distinctive::ALL.into_iter().find(|&d| d != lead_d).unwrap();
        let wrong_hour = hour_opt.map(|h| match h {
            folk::Hour::Morning => folk::Hour::Noon,
            folk::Hour::Noon => folk::Hour::Evening,
            folk::Hour::Evening => folk::Hour::Morning,
        });

        let state_for = |have_a: bool, have_b: bool| {
            let mut s = GameState::new(42);
            with_lead(&mut s, if have_a { lead_d } else { other_d });
            if let Some(h) = hour_opt {
                set_hour(&mut s, if have_b { h } else { wrong_hour.unwrap() });
            } else if let Some(want_m) = market_opt {
                s.run.clock = Some(if have_b == want_m { 3 * HOUR } else { 0 });
            } else {
                s.run.clock = Some(0);
            }
            if min_chimes > 0 {
                let count = if have_b { min_chimes } else { min_chimes - 1 };
                s.player.chimes.extend(all_chimes.iter().copied().take(count));
            }
            s
        };

        let only_a = state_for(true, false);
        let only_b = state_for(false, true);
        let both = state_for(true, true);

        let start = hub.node("start").unwrap();
        let asides = |s: &GameState| -> Vec<&str> {
            start
                .asides
                .iter()
                .filter(|(c, _)| graph::holds(s, c))
                .map(|(_, l)| l.as_str())
                .collect()
        };
        let a_lines = asides(&only_a);
        let b_lines = asides(&only_b);
        assert_eq!(a_lines.len(), 1, "{hub_id} only_a asides: {a_lines:?}");
        assert_eq!(b_lines.len(), 1, "{hub_id} only_b asides: {b_lines:?}");
        assert_ne!(a_lines, b_lines, "{hub_id} partial asides should differ");
        // Field-note voice: no digits in partial observation asides.
        for line in a_lines.iter().chain(&b_lines) {
            assert!(
                !line.chars().any(|c| c.is_ascii_digit()),
                "{hub_id} field-note aside contains a digit: {line}"
            );
        }

        let count_choices = |s: &GameState| graph::available(s, start).len();
        assert!(
            count_choices(&both) > count_choices(&only_a)
                && count_choices(&both) > count_choices(&only_b),
            "{hub_id} paired choice did not unlock only when both held"
        );
    }

}

/// How many things a crossing asks for: what has to be learned, and what has to have
/// happened. Coming ashore through the threshold is the same for every road out of the
/// village, and is not one of them.
fn asks(gift: Option<Distinctive>, flags: &[&str]) -> usize {
    usize::from(gift.is_some()) + flags.iter().filter(|&&f| f != "threshold_crossed").count()
}

/// Decision 12: spine gates keep to one condition each. The stair to the Rim asked for
/// two before the arc began, and the decision left it as it was. Nothing may join it.
#[test]
fn no_spine_gate_asks_for_two_things() {
    let two: Vec<_> = crossings()
        .filter(|(_, _, gift, flags)| asks(*gift, flags) > 1)
        .map(|(from, to, gift, flags)| (from, to, gift, flags))
        .collect();
    assert_eq!(
        two,
        [("sky", "quiet_rim", Some(Distinctive::Silentium), vec!["threshold_crossed", "excubitor_open"])],
    );
    assert!(crossings().filter(|(_, _, gift, flags)| asks(*gift, flags) == 1).count() >= 6);
    // A gate with a second condition is counted as one, whichever kind it is.
    assert_eq!(asks(Some(Distinctive::Vigilia), &["threshold_crossed"]), 1);
    assert_eq!(asks(Some(Distinctive::Vigilia), &["threshold_crossed", "root_open"]), 2);
    assert_eq!(asks(None, &["door_journal", "limen_met"]), 2);
}

/// What an aside shown at half a condition may not do: end by naming the other half, or
/// tell the player to wait for it.
fn tells_to_wait(line: &str) -> bool {
    let low = line.to_lowercase();
    let last = low
        .trim_end_matches(['.', '!', '?', '"'])
        .rsplit(['.', '!', '?'])
        .next()
        .unwrap()
        .to_string();
    let named = last.split(|c: char| !c.is_alphabetic()).any(|w| {
        matches!(
            w,
            "chime" | "chimes" | "note" | "notes" | "hour" | "morning" | "noon" | "evening" | "dusk"
                | "market" | "growth" | "until" | "wait" | "waits" | "once"
        )
    });
    named || low.contains("wait until") || low.contains("wait for")
}

#[test]
fn half_a_condition_gives_a_field_note_and_not_a_refusal() {
    let (mut seen, mut yet) = (0, 0);
    for h in &graph().hubs {
        for (cond, line) in h.nodes.iter().flat_map(|n| &n.asides) {
            let missing = cond.literals().any(|l| {
                (l.negated || l.at_most) && matches!(l.term, Term::Chimes(_) | Term::Hour(_) | Term::Market)
            });
            if missing {
                seen += 1;
                assert!(!tells_to_wait(line), "{}: {line}", h.id);
            }
            yet += usize::from(line.contains(", yet ") || line.contains(", though "));
        }
    }
    assert!(seen >= 73, "only {seen} looked at");
    assert!(yet <= 3, "{yet} asides turn on the same word");
    // The lines the review quoted, and two that name it without the word.
    for old in [
        "Quiet steadies the paper corners, yet the crease stays closed. Wait for both chimes to equalize the room's air.",
        "Your watcher notes one tilted cap nodding off, yet the count stays deadlocked. Nothing shifts until the wood answers back.",
        "Quiet leaves the cuffs hanging loose, yet the buttons stay warm. Wait until the first chime stirs the clearing.",
        "Your companion hums low, yet the puffball stays taut in the bright air. By evening it usually dares to let go.",
        "Your heavy lead rests a palm on the shoulder, yet the quarry stays stiff. On market day the stone warms with voices.",
        "Weight keeps your boots planted, yet the drizzle patters loose. Three chimes steady the cloud layer above the ridge.",
        "Your lead checks the stalk weight; the stems lean slightly north. By the third note they usually turn fully toward the wind.",
    ] {
        assert!(tells_to_wait(old), "the guard would pass: {old}");
    }
}

#[test]
fn act_three_teaches_no_new_condition_rule() {
    let mut earlier_terms = HashSet::new();
    let mut rim_terms = HashSet::new();
    let collect = |cond: &Cond, into: &mut HashSet<_>| {
        for lit in cond.literals() {
            into.insert(discriminant(&lit.term));
        }
    };
    for h in &graph().hubs {
        let is_rim = match &h.anchor {
            Anchor::Mark { map } => map == "quiet_rim",
            _ => graph::hub_map(h) == Some("quiet_rim"),
        };
        let target = if is_rim { &mut rim_terms } else { &mut earlier_terms };
        collect(&h.when, target);
        for n in &h.nodes {
            for (c, _) in &n.asides {
                collect(c, target);
            }
            for ch in &n.choices {
                collect(&ch.cond, target);
            }
        }
    }
    // Note: Term::Kith, Term::Tally, and Term::Story were already used by the
    // original Rim checks on kith_road, road_shadow, and waking. Every other
    // condition term used in rim.graph must already appear in Acts I-II.
    for t in rim_terms {
        if t == discriminant(&Term::Kith(0))
            || t == discriminant(&Term::Tally(strata_core::graph::Lean::Rest, 0))
            || t == discriminant(&Term::Story(String::new()))
        {
            continue;
        }
        assert!(earlier_terms.contains(&t), "Act III introduces a new Term discriminant");
    }
}

#[test]
fn writing_guards_keep_hardship_from_becoming_verdict_or_favour() {
    let banned = [
        "was for the best",
        "is for the best",
        "all for the best",
        "meant to suffer",
        "deserved it",
        "taught you a lesson",
        "punishment for",
        "blessed because",
        "hardship builds",
        "lucky because",
    ];
    let graph_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/graph");
    for entry in std::fs::read_dir(graph_dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("graph") {
            continue;
        }
        let raw = std::fs::read_to_string(&path).unwrap();
        for (i, line) in raw.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            let lower = line.to_lowercase();
            for phrase in banned {
                assert!(!lower.contains(phrase), "{}:{}: {phrase}", path.display(), i + 1);
            }
        }
    }
    let folk = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/folk.rs"),
    )
    .unwrap();
    let lower = folk.to_lowercase();
    for phrase in banned {
        assert!(!lower.contains(phrase), "folk.rs contains {phrase}");
    }
}
