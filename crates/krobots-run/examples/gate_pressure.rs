//! Replay one Crossroads trio and write valid hostile hit times to stdout.
//! The caller supplies entrant names in ID order, one gate per entrant,
//! and the seed and final hash from the original competitive report.
use krobots_run::{play, Match, Shuffle, Status};
use krobots_sim::{contention, council};
use krobots_sim::{
    field::{Field, Gate},
    geom::{ConvexPolygon, Rect, Shape, Vec2},
    segment::{Segment, TeamEntry},
    unit::Rules,
    validity::check_field,
};
use krobots_teams::Program;

// The original field name is part of the seed. Keep it as the RNG key only,
// identify the variant explicitly and never admit the result to the league.
fn variant(mode: &str) -> Field {
    let mut f = Field::crossroads();
    match mode {
        "mirror" => {
            for obstacle in &mut f.obstacles {
                match &mut obstacle.shape {
                    Shape::Circle(c) => c.centre.x = f.width - c.centre.x,
                    Shape::Polygon(p) => {
                        *p = ConvexPolygon::new(
                            p.vertices()
                                .iter()
                                .map(|v| Vec2::new(f.width - v.x, v.y))
                                .collect(),
                        )
                        .unwrap();
                    }
                }
            }
        }
        "open" => f.obstacles.clear(),
        "equal" => {
            f.obstacles.clear();
            // 800 m equilateral triangle. Preserve the headings and pad grid.
            let y = 80.0 + 692.820_323_027_550_9;
            for (g, x) in f.gates.iter_mut().take(2).zip([300.0, 1100.0]) {
                let area = Rect::from_corners(
                    Vec2::new(x - 90.0, y - 60.0),
                    Vec2::new(x + 90.0, y + 60.0),
                );
                *g = Gate::with_cell_pads(g.number, area, g.inward, 30.0);
            }
        }
        _ => panic!("unknown diagnostic"),
    }
    f
}

fn diagnostic(m: &Match, mode: &str) -> Segment {
    let entries = m
        .teams
        .iter()
        .zip(&m.programs)
        .map(|((id, g, roster), program)| TeamEntry {
            entrant: *id,
            gate: *g,
            roster: roster.clone(),
            program: program.build(false),
        })
        .collect();
    let mut s = Segment::diagnostic(Rules::ref9(), variant(mode), entries, m.seed).unwrap();
    s.run_to_end();
    assert_eq!(Status::of(&s), Status::Diagnostic);
    s
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["check-fields"] {
        for mode in ["mirror", "open", "equal"] {
            assert_eq!(
                check_field(&variant(mode), &Rules::ref9()),
                vec![],
                "{mode}"
            );
            println!("{mode} OK");
        }
        return;
    }
    assert_eq!(
        args.len(),
        9,
        "seed roster1 gate1 roster2 gate2 roster3 gate3 segment_seed hash"
    );
    let mut m = Match {
        seed: args[0].parse().unwrap(),
        programs: vec![],
        teams: vec![],
        hits: vec![],
        hold_fire: false,
        diagnostic: false,
        ticks: None,
    };
    for (i, pair) in args[1..7].as_chunks::<2>().0.iter().enumerate() {
        let roster = council::fieldable()
            .into_iter()
            .find(|r| r.name == pair[0])
            .expect("roster");
        m.teams
            .push((i as u64 + 1, pair[1].parse().unwrap(), roster));
        m.programs
            .push(Program::named(&pair[0].to_ascii_lowercase()).expect("program"));
    }
    let mode = args[8].as_str();
    let replay = mode.starts_with("0x");
    let s = if replay {
        play(&m, Shuffle::default()).unwrap()
    } else {
        diagnostic(&m, mode)
    };
    let hash = format!("{:#018x}", s.state_hash());
    assert_eq!(format!("{:#018x}", s.seed()), args[7]);
    if replay {
        assert_eq!(Status::of(&s), Status::Official);
        assert_eq!(hash, args[8]);
        println!("{},{},{}", krobots_run::BUILD, s.tick(), hash);
    } else {
        let out = [1, 2, 3].map(|g| {
            s.metrics()
                .eliminations
                .get(&g)
                .map_or(String::new(), |e| e.tick.to_string())
        });
        let winner = s.ending().unwrap().bonus.as_ref().map_or(0, |b| b.0);
        println!(
            "diagnostic,{mode},{},{},{hash},{winner},{}",
            krobots_run::BUILD,
            s.tick(),
            out.join(",")
        );
    }
    for hit in s.hits() {
        if hit.valid && hit.firer_gate != hit.target_gate {
            let target = s
                .unit_spec(hit.target_gate, hit.target_roster_index)
                .unwrap();
            println!(
                "{},{},{},{}",
                hit.tick,
                hit.firer_gate,
                hit.target_gate,
                u8::from(contention::armed(target))
            );
        }
    }
}
