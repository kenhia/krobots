# 018 · Opening day on Crossroads

> Agreed. Ship sprint 017, verify the results collector, then let's play the first 60 games and pick a few interesting ones for me to watch.

## Before play

We built the release runner and evaluator on clean main at
`06e8b4143972` after [017](017-preseason-plan.md). The first ten
[rows](planning/preseason-01.csv) use development seed 1105.
Each round uses three workers on a 20-thread desktop. No changes to
teams, simulation or rules. The collector checks the roster order from
the published rounds and requires Longwatch v1, Switchback v2,
Firefly v2 and Pharos v4 on draft-12, ref-12, scout-2 and krobots-maths-1.
We stopped at the [first checkpoint](planning/preseason-01.md).

## Collector

The [reader](../tools/preseason.py) runs outside the Rust workspace
with Python's standard library. It keys scores by the round header,
recomputes segment seeds from the gate assignments, checks the gate
box scores and adds fractions exactly before awarding placement.
The ten saved reports and attempt log can be checked with
`just check-preseason` without any simulation.

Before play the [tests](../tools/test_preseason.py) caught an extra
mortar carrier in our expected Longwatch deployment. We corrected
the reader to match the five in the published roster. Both synthetic
LP orders gave Longwatch 120 to Pharos's 90 and the same +30 margin.
The reader rejected a mismatched header and reproduced the archived
014 pair and 016 trio. We also tested a normal tick-limit ending,
duplicate assignments, bad seeds, wrong totals and incorrect placement.

## Opening pass

[Watch notes, tables and reports](../docs/eval/preseason-01/pass-1/README.md)
cover all ten rounds. Run `just watch-preseason` for four pairs.
The first game puts Switchback against Pharos. Compare their result
with each of the two trios that include them.

Claude Fable independently checked the schedule, headers and exact
round totals. It reproduced both tables, all four reversals and three
changes when bonuses were removed. It asked about round tick counts
above 6,000 and a fractional bonus. The footer sums six games. No
single game exceeded 2,265 ticks. We added a check of the survival
formula against final contenders and gross hostile credit. All 60 pass.

The ledger counts `import-018-preseason01-pass1` once and links
`import-018-preseason01-replays` as a reproduction. The five replays
match their original game reports apart from the replay heading and
the line recording the private log destination. The updated ledger
totals also include four earlier viewer reproductions.

## Next

Both reviewers recommend continuing on the same build for 1106 and
1107. Check whether the Switchback reversals and the scarcity of trio
bonuses at gate 3 recur. The scoring review (work item 5677) stays open.
One seed cannot settle that question.
