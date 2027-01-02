# Evaluation results

What `krobots-eval` has measured. How it works and how to run it is in
[its README](../../crates/krobots-eval/README.md).

| File | What it is |
| --- | --- |
| [First preseason · all six passes](preseason-01/through-6/README.md) | Final practice tables, 144 matched trio replays and three diagnostic field layouts |
| [First preseason · three passes](preseason-01/through-3/README.md) | Switchback in different fields, survival by gate and the two practice tables after 180 games |
| [First preseason · pass 1](preseason-01/pass-1/README.md) | Four viewer picks, ten rounds, placement and survival bonus checks on Crossroads seed 1105 |
| [Pharos development](../../sprints/016-heavy-beams.md#practice-results) | Heavy beams against each competitor, coaching comparisons and one three-team round |
| [Firefly development](../../sprints/015-swarm.md#development-results) | Swarm against Longwatch and Switchback, with six-game scores, coach comparisons and one three-team round |
| [First league rounds](../../sprints/014-league-round.md#development-seed-1119) | Two and three teams on development seed 1119 with full records from `krobots-run` |
| [Frozen experiment on 100 held-out seeds](2026-12-29-heldout.md) | Four primary comparisons, score and placement, gate effects, controls and links to all three evaluator reports |
| [Longwatch meets Switchback](2026-12-29-first-meeting.md) | Watch two rounds, see the scores and compare the coaches on the frozen build |
| [Cross-team figures](2026-12-29-council.md) | All nine pairings over dev-32, by gate pair and assignment |
| [2026-12-28-baselines.md](2026-12-28-baselines.md) | Hunter's three variants and Wanderer against Wanderer and full Hunter |
| [2026-12-28-longwatch.md](2026-12-28-longwatch.md) | Longwatch's three variants against Hunter, Wanderer and each other; development, not evidence for a claim |
| [Switchback development](../../sprints/013-switchback.md#headline-development-matrix--keep-version-2) | Switchback's three variants against Hunter, Wanderer and each other, including both sides of self-play |
| [totals.md](totals.md) | every run so far, by author, team and purpose |

## Baselines, 2026-12-28

Build `09b76a90ade4`; 32 development seeds, all three Crossroads gate pairs,
both assignments: 1536 segments, 7,017,349 ticks, none failed. All teams have
the Balanced roster. It took 201.1 s with 10 segments at once on a desktop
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
- **Much of the gain against full Hunter comes through the survivor bonus:**
  of +766.9 in round margin, +256.5 is combat.
- **Gate pairs differ, and so do assignments.** See the next section.
- **Hunter's autonomous variant is a control for the harness, not a measure
  of competent autonomous play** (Astra). Without orders its armed units hold
  near their deployment pads and its scouts get no destinations.
- These are development seeds, and the table holds many comparisons over the
  same ones. Treat them as a baseline, not as evidence for a claim.

### Autonomous Hunter against full Hunter, by gate and assignment

Mean segment margin, autonomous minus full, 32 segments in each cell:

| Gates | Listed | Swapped |
| --- | --- | --- |
| 1-2 | +192.1 (autonomous at gate 1) | +191.4 (autonomous at gate 2) |
| 1-3 | +116.8 (autonomous at gate 1) | -598.4 (autonomous at gate 3) |
| 2-3 | +250.8 (autonomous at gate 2) | -1147.4 (autonomous at gate 3) |

- **On gates 1-2 autonomous Hunter won all 64 segments.** Every one reached
  the tick limit and none awarded a survivor bonus, so the whole margin is
  combat. It launched 865 lobs against 87, and full Hunter earned no hostile
  credit in 30 of the 64.
- **On 1-3 and 2-3 the result reverses with the assignment.** Autonomous
  Hunter is ahead on average except when it stands at gate 3.
- So the cause is open. Look at firing opportunities and approach geometry
  before putting it down to travel distance.

## Plan for the council teams' experiment

Ken froze this plan at `council-freeze-01` before development play.
The [held-out experiment](2026-12-29-heldout.md) is complete. All
100 seeds in `heldout-100` have been used. Future experiments need
fresh seeds for new evidence.

Agreed by Claude and Astra
([review](../../sprints/planning/ruleset/reviews/s011-cp2-astra.md),
section 6).

| Opponent | Purpose |
| --- | --- |
| The other council team's full variant | primary competitive comparison |
| Full Hunter, Balanced | primary common reference |
| Autonomous Hunter, Balanced | defensive stress test |
| Both council teams' autonomous and opening-only variants | cross-team controls and self-play |
| Wanderer | sanity floor |

- **Headline, for each council team:** full minus opening-only, once against
  the other team's full variant and once against full Hunter. Report paired
  margin, placement and combat margin, with the survivor bonus's share
  visible. Show every gate pair and both assignments beside the equally
  weighted pooled result.
- **Both teams need competent autonomous controllers.** Otherwise the
  experiment measures the cost of withholding essential instructions.
- **Freeze programs, rosters, opponents and comparisons together** before any
  of the 100 held-out seeds is played.
- **A failed program disqualifies the affected headline** from a clean claim.
  The harness still reports the complete cases, for diagnosis only;
  otherwise failing selectively would improve the estimate.
