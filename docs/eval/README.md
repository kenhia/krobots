# Evaluation results

What `krobots-eval` has measured. How it works and how to run it is in
[its README](../../crates/krobots-eval/README.md).

| File | What it is |
| --- | --- |
| [2026-12-28-baselines.md](2026-12-28-baselines.md) | Hunter's three variants and Wanderer against Wanderer and full Hunter |
| [totals.md](totals.md) | every run so far, by author, team and purpose |

## Baselines, 2026-12-28

Build `6e4d816dd0bd`; 32 development seeds, all three Crossroads gate pairs,
both assignments: 1536 segments, 7,017,349 ticks, none failed. All teams have
the Balanced roster. It took 202.8 s with 10 segments at once on a desktop
with 20 logical processors, about 27,000 segments an hour.

What Hunter's coaching adds, pooled over the gate pairs (mean over seeds and
95% interval):

| Opponent | Change | Round margin | Placement points | Combat margin |
| --- | --- | --- | --- | --- |
| Wanderer | full − opening-only | +237.9 [-11.9, 487.6] | +0.021 [-0.009, 0.050] | +112.9 [31.1, 194.6] |
| full Hunter | full − opening-only | +766.9 [374.8, 1159.1] | +0.177 [0.041, 0.314] | +256.5 [96.6, 416.4] |
| Wanderer | full − autonomous | +1890.7 [1713.4, 2067.9] | 0 (every round won) | +630.3 [558.5, 702.0] |
| full Hunter | full − autonomous | +501.7 [196.8, 806.7] | -0.010 [-0.123, 0.102] | -8.7 [-143.5, 126.2] |

Reading it:

- **Coaching after the opening helps Hunter against itself.** Against
  Wanderer the gain in combat margin is clear of zero and the gain in round
  margin is not quite.
- **Wanderer is too weak an opponent for placement points.** Every variant of
  Hunter wins nearly every round against it, so there is no room for points
  to improve. Measure new teams against stronger opponents too.
- **Gate pairs differ.** Against full Hunter on gates 1-2, the longest
  approach, the uncoached Hunter does better than either coached variant; on
  1-3 and 2-3 full is ahead of it on margin. The pooled figure hides that.
- **Hunter's autonomous variant is a control for the harness, not a measure
  of competent autonomous play** (Astra). Without orders its armed units hold
  near their deployment pads and its scouts get no destinations. Its good
  showing on 1-2 may only mean that waiting is a sound answer to an attacker
  who has far to come; nothing here tests that.
- These are development seeds, and the table holds many comparisons over the
  same ones. Treat them as a baseline, not as evidence for a claim.
