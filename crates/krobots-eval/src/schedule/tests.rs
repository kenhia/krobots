use super::*;
use krobots_sim::segment::segment_seed;

fn entry(s: &str) -> Entry {
    Entry::parse(s).unwrap()
}

fn entries(s: &[&str]) -> Vec<Entry> {
    s.iter().map(|x| entry(x)).collect()
}

fn hunters() -> Vec<Entry> {
    entries(&[
        "hunter:autonomous@Balanced",
        "hunter:opening-only@Balanced",
        "hunter:full@Balanced",
    ])
}

const FIXTURE: Option<u32> = Some(1);

#[test]
fn council_entries_keep_their_program_and_roster_in_every_variant() {
    for (program, roster) in [
        (Program::Longwatch, council::longwatch()),
        (Program::Switchback, council::switchback()),
        (Program::Firefly, council::firefly()),
        (Program::Pharos, council::pharos()),
    ] {
        for variant in Variant::ALL {
            let label = format!("{}:{}@{}", program.name(), variant.name(), roster.name);
            let e = entry(&label);
            assert_eq!(e.program, Team::Registered(program));
            assert_eq!(e.variant, variant);
            assert_eq!(e.roster, roster);
            assert_eq!(e.label(), label);
        }
    }
    // Published lineups can also be used with an independent program.
    assert_eq!(entry("hunter@Switchback").roster, council::switchback());
}

#[test]
fn an_entry_reads_back_from_its_label() {
    let e = entry("hunter@Scout net");
    assert_eq!(e.variant, Variant::Full);
    assert_eq!(e.label(), "hunter:full@Scout net");
    for e in hunters() {
        assert_eq!(entry(&e.label()), e);
    }
    for bad in [
        "hunter",
        "nobody@Balanced",
        "hunter:half@Balanced",
        "hunter@Nowhere",
    ] {
        assert!(Entry::parse(bad).is_err(), "{bad}");
    }
}

/// Ruleset §10.3: a segment's seed comes from "the competition seed, the
/// field identifier and the gate assignment". The entrant identity goes with
/// the team, so swapping the gates exchanges the identities at them.
#[test]
fn identities_move_with_their_teams() {
    let s = Schedule::new(
        &entries(&["hunter@Balanced"]),
        &entries(&["wanderer@Scout net"]),
        vec![(1, 2), (2, 3)],
        vec![7],
        FIXTURE,
    )
    .unwrap();
    let mut seen = BTreeSet::new();
    for job in s.jobs() {
        let segment = s.set_up(&job).unwrap();
        let (a, b) = job.gates;
        let (assignment, hunter_gate) = match job.assignment {
            Assignment::Listed => ([(a, 1), (b, 2)], a),
            Assignment::Swapped => ([(a, 2), (b, 1)], b),
        };
        assert_eq!(segment.seed(), segment_seed(7, "Crossroads", &assignment));
        assert!(seen.insert(segment.seed()), "every assignment differs");
        for t in segment.teams() {
            let hunter = t.program.as_deref() == Some("hunter");
            assert_eq!(t.entrant, if hunter { 1 } else { 2 });
            assert_eq!(t.gate == hunter_gate, hunter);
            assert_eq!(t.roster, if hunter { "Balanced" } else { "Scout net" });
        }
    }
    assert_eq!(seen.len(), 4);
}

/// A variant change, on either side, changes no seed.
#[test]
fn variants_of_a_team_play_under_the_same_segment_seeds() {
    let s = Schedule::new(
        &hunters(),
        &hunters(),
        vec![(1, 2), (1, 3), (2, 3)],
        vec![3, 4],
        FIXTURE,
    )
    .unwrap();
    let seeds = |pairing| -> Vec<u64> {
        s.jobs()
            .iter()
            .filter(|j| j.pairing == pairing)
            .map(|j| s.set_up(j).unwrap().seed())
            .collect()
    };
    let one = seeds(0);
    assert_eq!(one.len(), 12);
    for p in 1..9 {
        assert_eq!(seeds(p), one);
    }
}

#[test]
fn a_comparison_changes_one_team_on_one_side() {
    let mut first = hunters();
    first.push(entry("hunter:full@Swarm"));
    let s = Schedule::new(
        &first,
        &entries(&["wanderer@Balanced", "hunter@Balanced"]),
        vec![(1, 2)],
        vec![1],
        FIXTURE,
    )
    .unwrap();
    let found = s.comparisons();
    // Three pairs of variants against each of two opponents. Hunter with
    // Swarm is other hardware, so it is compared with nothing.
    assert_eq!(found.len(), 6);
    for c in &found {
        assert_eq!(c.side, 0);
        let (a, b) = (&s.pairings[c.more], &s.pairings[c.less]);
        assert_eq!(a.teams[1], b.teams[1]);
        assert!(a.teams[0].same_team(&b.teams[0]));
        assert!(a.teams[0].variant > b.teams[0].variant);
    }
    // The primary comparison comes first.
    let c = found[0];
    assert_eq!(s.pairings[c.more].teams[0].variant, Variant::Full);
    assert_eq!(s.pairings[c.less].teams[0].variant, Variant::OpeningOnly);
}

#[test]
fn a_schedule_refuses_what_it_cannot_play_or_would_count_twice() {
    let h = hunters();
    let w = entries(&["wanderer@Balanced"]);
    let new = |a: &[Entry], b: &[Entry], gates: &[(u32, u32)], seeds: &[u64], ticks| {
        Schedule::new(a, b, gates.to_vec(), seeds.to_vec(), ticks)
    };
    assert!(new(&h, &w, &[(1, 2)], &[1], None).is_ok());
    assert!(new(&[], &w, &[(1, 2)], &[1], None).is_err());
    assert!(new(&[h[0].clone(), h[0].clone()], &w, &[(1, 2)], &[1], None).is_err());
    assert!(new(&h, &w, &[(1, 2), (1, 2)], &[1], None).is_err());
    assert!(new(&h, &w, &[(2, 1)], &[1], None).is_err());
    assert!(new(&h, &w, &[(1, 4)], &[1], None).is_err());
    assert!(new(&h, &w, &[(1, 2)], &[1, 1], None).is_err());
    assert!(new(&h, &w, &[(1, 2)], &[1], Some(0)).is_err());
    // No armed unit: not a competitive entry (ruleset v12 §3.1).
    let wall = entries(&["wanderer@Unarmed wall"]);
    assert!(new(&h, &wall, &[(1, 2)], &[1], None)
        .unwrap_err()
        .contains("NoArmedUnit"));
}

/// Variants on both sides: three by three, every cell compared both ways.
#[test]
fn a_nine_cell_matrix_gives_eighteen_comparisons() {
    let second = entries(&[
        "wanderer:autonomous@Swarm",
        "wanderer:opening-only@Swarm",
        "wanderer:full@Swarm",
    ]);
    let s = Schedule::new(&hunters(), &second, vec![(1, 2)], vec![1], FIXTURE).unwrap();
    let found = s.comparisons();
    let shown: std::collections::BTreeSet<_> = found
        .iter()
        .map(|c| {
            let v = |p: usize, side: usize| s.pairings[p].teams[side].variant;
            assert_eq!(v(c.more, 1 - c.side), v(c.less, 1 - c.side));
            (
                c.side,
                v(c.more, c.side),
                v(c.less, c.side),
                v(c.more, 1 - c.side),
            )
        })
        .collect();
    let mut wanted = std::collections::BTreeSet::new();
    for side in SIDES {
        for opponent in Variant::ALL {
            wanted.insert((side, Variant::Full, Variant::OpeningOnly, opponent));
            wanted.insert((side, Variant::Full, Variant::Autonomous, opponent));
            wanted.insert((side, Variant::OpeningOnly, Variant::Autonomous, opponent));
        }
    }
    assert_eq!(found.len(), 18);
    assert_eq!(shown, wanted);
    assert!(found.iter().all(|c| c.against == Against::CrossTeam));
}

#[test]
fn what_an_opponent_is_to_a_comparison() {
    let s = Schedule::new(
        &hunters(),
        &entries(&["wanderer@Balanced", "hunter@Balanced", "hunter@Swarm"]),
        vec![(1, 2)],
        vec![1],
        FIXTURE,
    )
    .unwrap();
    for c in s.comparisons() {
        let wanted = match s.pairings[c.more].teams[1].label().as_str() {
            "hunter:full@Balanced" => Against::SelfPlay,
            _ => Against::CommonOpponent,
        };
        assert_eq!(c.against, wanted);
    }
}

#[test]
fn a_label_names_one_entry() {
    let plain = entry("wanderer@Balanced");
    let mut other = plain.clone();
    other.roster.units.pop();
    use std::slice::from_ref;
    let new = |a: &Entry, b: &Entry| {
        Schedule::new(from_ref(a), from_ref(b), vec![(1, 2)], vec![1], FIXTURE)
    };
    assert!(new(&plain, &plain).is_ok());
    let e = new(&plain, &other).unwrap_err();
    assert!(e.contains("two different entries"), "{e}");
}
