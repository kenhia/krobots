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
