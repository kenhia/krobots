# 014 · One result per field

Work item 5700, proposal 5701. The two-team evaluation counts gate
pairs separately. In the first [coach experiment](../docs/eval/2026-12-29-heldout.md)
Longwatch won 152 of those 300 rounds. Summing all six games per seed
instead would have given Switchback 55 of 100. A league round needs
its own boundary around all eligible assignments.

## Before implementation

Use ruleset §1 as amended for extra gates and §10.3 for replay. Keep
the evaluator's experimental rounds intact. Use the same simulator,
registered programs, score arithmetic and seed derivation. The viewer
is a separate line of work. Crossroads has three gates, so use fixture
fields to test larger schedules without inventing new league fields.

## Building the runner

Fable challenged the seed key and eligible gates before implementation.
The simulator already sorts gate and entrant ID pairs when deriving each
seed. The runner fixes a distinct eligible subset up front and leaves
all gates in the field. Each game gets fresh programs and simulator
state. Workers fill disjoint slices in canonical order.

The [round command](../crates/krobots-run/README.md) preserves the
single-game report and adds exact scores by entrant. A replay uses
ascending entrant ID order and can also emit the order and draw log.
Only a complete schedule of competitive games earns placement. These
are development runs. The original evaluator still scores each gate
pair separately and shares the exact placement function with the runner.

Fable accepted the implementation with a request to strengthen the
counterexample. The test now scores the same six games both ways.
A wins two pairs to one. The two teams tie on combat and B wins the
full round by 1/50,000 on bonuses. Other tests cover silent ties,
failure and replay, shuffled inputs and the complete schedules for
two to five entrants on a test field. A runner panic now names the
affected assignment and a missing score identifies its entrant and gate.

## Development seed 1119

On Crossroads, build `dc1107521ecc`, all three gates eligible. Entries
in ID order were Longwatch, Switchback and, in the second round only,
Hunter with the Balanced roster. Each round played six assignments.
The linked records include exact fractions and final state hashes.
These figures are rounded to three places.

| Round | Entrant | Combat | Survival bonus | Raw | Placement |
| --- | --- | ---: | ---: | ---: | ---: |
| [Two teams](../docs/eval/round-1119-two.txt) | Longwatch | 5030.300 | 4000 | 9030.300 | 1 |
| | Switchback | 3882.900 | 2000 | 5882.900 | 0 |
| [Three teams](../docs/eval/round-1119-three.txt) | Longwatch | 5476.888 | 3000 | 8476.888 | 2 |
| | Switchback | 6619.846 | 1000 | 7619.846 | 1 |
| | Hunter | 1357.800 | 1130.500 | 2488.300 | 0 |

With Hunter on the field, Switchback led Longwatch by about 1,143
combat points. Longwatch collected 2,000 more in survival bonuses
and won by about 857. Hunter outlasted both opponents in the two
games where it started at gate 1. Both times it scored less than
at least one eliminated opponent, even with the bonus.

That gives the council an example to revisit in the preseason
analysis (work item 5677). We need more teams and seeds to measure
how often the bonus changes the winner and how that varies by gate.
The scoring rule stays as written.

## Verification

- All six two-team games matched the first development experiment
  on derived seed, final state hash, ticks and exact hostile credit,
  combat, bonus and raw score. The experiment used the same IDs and
  programs on the earlier frozen build.
- Both reports were byte-identical with one and three workers.
  Independent sums of the exact per-game scores reproduced both
  placements. Fable also verified both standings and the replay.
- Replaying `--assignment 3,1,2` with reordered team arguments gave
  the same 1,411 ticks and final state hash `0x4f3859f23b6dd7b5`.
  The log contained 62 draws and 1,038 orders. The initial report
  incorrectly said the file was unwritten. Build `f1a52b2c417d`
  fixes that line and tests missing entrant IDs. The repeated replay
  named the correct file. Only the build ID changed in the log.
- The [run totals](../docs/eval/totals.md) include the twelve games,
  twelve serial reproductions and both replays, 39,010 ticks in all.
  Only development seed 1119 was used for these runs.
- `just check` passed on `f1a52b2c417d` with 637 tests passing.
  The release-only scout benchmark is ignored by the ordinary suite.
