# Play a league round

From the repository root, run Longwatch and Switchback on Crossroads
with development seed 1119.

```sh
cargo run --release -p krobots-run -- round --seed 1119 --team 1:longwatch@Longwatch --team 2:switchback@Switchback --jobs 3
```

Add `--team 3:hunter@Balanced` for a three-way game. Both rounds play six
games. With two teams one of the three gates sits empty in each game.
With three teams every gate is occupied. One **round** awards placement
once across all six games. The [evaluation harness](../krobots-eval/README.md)
can separately compare pairs of gates in two-game experimental rounds.

## Read the result

The header fixes the competition seed, field, eligible gates and entries.
Each `--team` is `ID:program@Roster`. Quote the entire value for a roster
with spaces. Keep the same numeric IDs when reordering the arguments.
Use `krobots-run --help` for names. Programs can play more than once with
different IDs. Each starts fresh in every game.

Each `assignment` lists gates **in ascending entrant ID order**. The
ordinary segment report follows, including the build, versions, derived
seed and final state hash. Each `exact entrant` line gives gross hostile
credit, combat after deductions, survival bonus and raw score as exact
numbers. The last lines show round totals and placement by entrant.

A team gets a point for each opponent it beats on summed raw score
(combat plus bonus). A tie gives each half a point unless both earned
zero gross hostile credit over the entire round, in which case neither
gets a point. Only the displayed decimals are rounded. The runner uses
the [league schedule and scoring rules](../../sprints/planning/ruleset/ruleset.md)
for development. The segment label `score: official` identifies a
completed competitive simulation. These unmetered runs do not enter
season standings.

## Replay one game

Use the same build and round inputs, adding the desired assignment.
For example, give Longwatch gate 2 and Switchback gate 1.

```sh
cargo run --release -p krobots-run -- round --seed 1119 --team 1:longwatch@Longwatch --team 2:switchback@Switchback --assignment 2,1 --records .scratch/replay.jsonl
```

The optional `--records` writes the random draws and orders for that game
to the named file, replacing its contents. Compare the segment seed and
final state hash to the original. Replaying one assignment awards no
placement. To replay a whole round omit `--assignment` and `--records`.

## Schedule and accounting

- The CLI uses all three Crossroads gates by default. Fix a subset with
  `--gates 1,3` before play. The field itself stays intact. The library
  accepts other fields for two to five entrants. With G eligible gates and
  N entrants it plays G!/(G−N)! assignments.
- `--jobs` limits concurrency, default one, capped at available parallelism.
  The record order stays the same. Redirect stdout to keep a complete
  development record. On failure check stderr and the nonzero exit code.
  Missing, failed or noncompetitive games invalidate the entire round.
- Use development seeds. Follow the [ledger guide](../krobots-eval/README.md)
  to count games and replays with `krobots-eval import`. Capture elapsed
  time separately. The round reports total ticks. Include failed attempts
  and use `unknown` for unmeasured costs.
