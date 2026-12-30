use krobots_run::league::{Entrant, Round};
use krobots_sim::{council, field::Field, reference};
use krobots_teams::Program;

const USAGE: &str =
    "krobots-run round --seed N --team ID:PROGRAM@ROSTER --team ID:PROGRAM@ROSTER ...
    [--gates 1,2,3] [--jobs N] [--assignment 1,2 [--records FILE]]
Crossroads development round. Use 2 or 3 unique numeric entrant IDs.
Defaults to all gates and one worker. --assignment replays just the gates
listed in ascending entrant ID order, without round placement.
Example: krobots-run round --seed 1119 --team 1:longwatch@Longwatch --team 2:switchback@Switchback";

fn team(value: &str) -> Result<Entrant, String> {
    let usage = "--team needs ID:PROGRAM@ROSTER";
    let (id, rest) = value.split_once(':').ok_or(usage)?;
    let (program, name) = rest.split_once('@').ok_or(usage)?;
    if reference::is_diagnostic(name) {
        return Err(format!("{name} is diagnostic only"));
    }
    Ok(Entrant {
        id: id.parse().map_err(|_| usage)?,
        program: Program::named(program).ok_or_else(|| format!("unknown program {program}"))?,
        roster: council::fieldable()
            .into_iter()
            .find(|r| r.name == name)
            .ok_or_else(|| format!("unknown roster {name}"))?,
    })
}

fn numbers(value: &str) -> Result<Vec<u32>, String> {
    value
        .split(',')
        .map(|s| s.parse().map_err(|_| format!("invalid gate {s:?}")))
        .collect()
}

pub fn run(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let field = Field::crossroads();
    let mut gates = field.gates.iter().map(|g| g.number).collect();
    let mut entrants = vec![];
    let mut seed = None;
    let mut jobs = 1;
    let mut assignment = None;
    let mut records = None;
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--seed" => seed = Some(value()?.parse().map_err(|e| format!("--seed: {e}"))?),
            "--team" => entrants.push(team(&value()?)?),
            "--gates" => gates = numbers(&value()?)?,
            "--jobs" => {
                jobs = value()?.parse().map_err(|e| format!("--jobs: {e}"))?;
                if jobs == 0 {
                    return Err("--jobs must be positive".into());
                }
            }
            "--assignment" => assignment = Some(numbers(&value()?)?),
            "--records" => records = Some(value()?),
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(format!("unknown argument {arg}\n{USAGE}")),
        }
    }
    let round = Round::new(field, seed.ok_or("--seed required")?, entrants, gates)?;
    if let Some(assignment) = assignment {
        let (report, log) = round.replay(&assignment, records.as_deref())?;
        if let (Some(path), Some(log)) = (records, log) {
            std::fs::write(&path, log).map_err(|e| format!("{path}: {e}"))?;
        }
        print!("{report}");
    } else {
        if records.is_some() {
            return Err("--records requires --assignment".into());
        }
        print!("{}", round.play(jobs)?.record);
    }
    Ok(())
}
