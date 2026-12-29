//! The command line.

use crate::playback::SPEEDS;
use krobots_teams::Program;
use std::path::PathBuf;

pub const USAGE: &str = "\
krobots [--seed N] [--gate1 ROSTER] [--gate2 ROSTER] [--program1 PROGRAM] [--program2 PROGRAM]
        [--gates A-B]
        [--ticks N] [--diagnostic] [--speed 0.5|1|2|4|8|16] [--paused] [--size WIDTHxHEIGHT]
        [--screenshot FILE.png [--at-tick T] [--fight | --view X,Y,SCALE]]...

Plays one Crossroads segment live, as krobots-run plays it headless.
--gates A-B assigns entrants 1 and 2 to two different gates (default 1-2).
The program and roster options keep their entrant numbers. For example,
--gates 3-2 puts --program1 with --gate1 at gate 3.
--screenshot runs unattended: it plays to each shot's tick (the segment's
end if none), saves the frame and exits after the last. --fight frames the
latest fight; --view centres on X,Y metres at SCALE points a metre.
--diagnostic plays a diagnostic run, as krobots-run's: it admits Unarmed
wall and other rosters with no armed unit, and its result is never official.

Keys: Space pause, Right or . single step, [ and ] slower and faster,
F fit the field, R restart, G swap gates and restart, Tab or Esc settings (pauses).
Mouse: drag to pan, wheel to zoom about the pointer.";

/// How a screenshot frames the field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShotView {
    /// The whole field.
    Fit,
    /// The latest fight.
    Fight,
    /// Centre (metres) and scale (points a metre).
    At([f64; 2], f64),
}

/// One screenshot to take.
#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
    pub file: PathBuf,
    /// The tick count to have played; `None` for the segment's end.
    pub at_tick: Option<u32>,
    pub view: ShotView,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub seed: u64,
    /// Physical gates for entrants 1 and 2, in that order.
    pub gates: [u32; 2],
    pub gate1: String,
    pub gate2: String,
    pub programs: Vec<Program>,
    pub ticks: Option<u32>,
    /// A diagnostic run (ruleset v12 §3.1).
    pub diagnostic: bool,
    pub speed: f64,
    pub paused: bool,
    pub size: [f32; 2],
    pub shots: Vec<Shot>,
    pub help: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            seed: 1,
            gates: [1, 2],
            gate1: "Balanced".into(),
            gate2: "Scout net".into(),
            programs: vec![Program::Wanderer, Program::Hunter],
            ticks: None,
            diagnostic: false,
            speed: 1.0,
            paused: false,
            size: [1600.0, 900.0],
            shots: Vec::new(),
            help: false,
        }
    }
}

impl Options {
    /// A run nobody is watching.
    pub fn unattended(&self) -> bool {
        !self.shots.is_empty()
    }
}

fn parse_size(v: &str) -> Option<[f32; 2]> {
    let (w, h) = v.split_once(['x', 'X'])?;
    let (w, h) = (w.parse::<f32>().ok()?, h.parse::<f32>().ok()?);
    (w >= 200.0 && h >= 150.0).then_some([w, h])
}

fn parse_view(v: &str) -> Option<ShotView> {
    let parts: Vec<f64> = v
        .split(',')
        .map(|x| x.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .ok()?;
    match parts[..] {
        [x, y, s] if s > 0.0 && x.is_finite() && y.is_finite() && s.is_finite() => {
            Some(ShotView::At([x, y], s))
        }
        _ => None,
    }
}

pub fn parse(args: &[String]) -> Result<Options, String> {
    let mut o = Options::default();
    let mut it = args.iter();
    while let Some(key) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{key} needs a value"));
        let last_shot = |o: &mut Options| {
            o.shots
                .len()
                .checked_sub(1)
                .ok_or_else(|| format!("{key} must follow --screenshot"))
        };
        match key.as_str() {
            "--seed" => o.seed = value()?.parse().map_err(|e| format!("--seed: {e}"))?,
            "--gates" => {
                let v = value()?;
                o.gates = v
                    .split_once('-')
                    .and_then(|(a, b)| Some([a.parse().ok()?, b.parse().ok()?]))
                    .filter(|[a, b]| a != b && (1..=3).contains(a) && (1..=3).contains(b))
                    .ok_or(format!(
                        "--gates {v}: two distinct Crossroads gates, e.g. 2-3"
                    ))?;
            }
            "--gate1" => o.gate1 = value()?.clone(),
            "--gate2" => o.gate2 = value()?.clone(),
            "--program1" | "--program2" => {
                let name = value()?;
                let p = Program::named(name).ok_or(format!(
                    "{key}: no program named {name:?} ({})",
                    Program::names()
                ))?;
                o.programs[usize::from(key == "--program2")] = p;
            }
            "--ticks" => {
                let n: u32 = value()?.parse().map_err(|e| format!("--ticks: {e}"))?;
                krobots_run::check_ticks(n)?;
                o.ticks = Some(n);
            }
            "--diagnostic" => o.diagnostic = true,
            "--speed" => {
                let v = value()?;
                let s: f64 = v
                    .parse()
                    .map_err(|_| format!("--speed {v}: not a number"))?;
                if !SPEEDS.contains(&s) {
                    return Err(format!("--speed {v}: one of 0.5, 1, 2, 4, 8, 16"));
                }
                o.speed = s;
            }
            "--paused" => o.paused = true,
            "--size" => {
                let v = value()?;
                o.size = parse_size(v).ok_or(format!("--size {v}: WIDTHxHEIGHT, e.g. 1600x900"))?;
            }
            "--screenshot" => o.shots.push(Shot {
                file: PathBuf::from(value()?),
                at_tick: None,
                view: ShotView::Fit,
            }),
            "--at-tick" => {
                let v = value()?;
                let t: u32 = v.parse().map_err(|e| format!("--at-tick {v}: {e}"))?;
                let i = last_shot(&mut o)?;
                o.shots[i].at_tick = Some(t);
            }
            "--fight" => {
                let i = last_shot(&mut o)?;
                o.shots[i].view = ShotView::Fight;
            }
            "--view" => {
                let v = value()?;
                let view = parse_view(v).ok_or(format!("--view {v}: X,Y,SCALE"))?;
                let i = last_shot(&mut o)?;
                o.shots[i].view = view;
            }
            "--help" | "-h" => o.help = true,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn defaults_match_krobots_run() {
        let o = parse(&[]).unwrap();
        assert_eq!(o.gates, [1, 2]);
        assert_eq!(
            (o.seed, o.gate1.as_str(), o.gate2.as_str()),
            (1, "Balanced", "Scout net")
        );
        assert_eq!(o.programs, vec![Program::Wanderer, Program::Hunter]);
        assert!(!o.unattended());
    }

    #[test]
    fn gates_are_in_entrant_order() {
        for (pair, want) in [("1-3", [1, 3]), ("3-2", [3, 2]), ("2-1", [2, 1])] {
            assert_eq!(parse(&args(&["--gates", pair])).unwrap().gates, want);
        }
        for bad in ["0-1", "3-4", "2-2", "1", "1-2-3", "a-b"] {
            assert!(parse(&args(&["--gates", bad])).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_match_options_parse() {
        let o = parse(&args(&[
            "--seed",
            "7",
            "--gate1",
            "Scout net",
            "--program1",
            "hunter",
            "--program2",
            "wanderer",
            "--ticks",
            "300",
            "--speed",
            "0.5",
            "--paused",
            "--size",
            "1280x720",
        ]))
        .unwrap();
        assert_eq!(o.seed, 7);
        assert_eq!(o.gate1, "Scout net");
        assert_eq!(o.programs, vec![Program::Hunter, Program::Wanderer]);
        assert_eq!(o.ticks, Some(300));
        assert_eq!(o.speed, 0.5);
        assert!(o.paused);
        assert_eq!(o.size, [1280.0, 720.0]);
    }

    #[test]
    fn diagnostic_is_an_option_and_off_by_default() {
        assert!(!parse(&[]).unwrap().diagnostic);
        assert!(parse(&args(&["--diagnostic"])).unwrap().diagnostic);
    }

    #[test]
    fn screenshots_collect_their_own_options() {
        let o = parse(&args(&[
            "--screenshot",
            "a.png",
            "--at-tick",
            "1500",
            "--screenshot",
            "b.png",
            "--at-tick",
            "1500",
            "--fight",
            "--screenshot",
            "c.png",
            "--view",
            "700,450,4",
        ]))
        .unwrap();
        assert!(o.unattended());
        assert_eq!(
            o.shots,
            vec![
                Shot {
                    file: "a.png".into(),
                    at_tick: Some(1500),
                    view: ShotView::Fit
                },
                Shot {
                    file: "b.png".into(),
                    at_tick: Some(1500),
                    view: ShotView::Fight
                },
                Shot {
                    file: "c.png".into(),
                    at_tick: None,
                    view: ShotView::At([700.0, 450.0], 4.0)
                },
            ]
        );
    }

    #[test]
    fn bad_options_are_refused() {
        for bad in [
            &["--speed", "3"][..],
            &["--ticks", "0"],
            &["--size", "big"],
            &["--at-tick", "5"],
            &["--fight"],
            &["--screenshot", "a.png", "--view", "1,2"],
            &["--program1", "camper"],
            &["--seed"],
            &["--frobnicate"],
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad:?}");
        }
    }
}
