# Longwatch meets Switchback

## Watch two rounds

Run `just watch-picks` from the repo. Each round opens paused at 2×.
Press **Space** to start. At the end, press **G** to play the same round
from the other side. Colours stay with the gates, so follow the names in
the top right. Close the window after the second leg to move on.
Use **R** to replay the current leg and **[** to slow down.

| Play just one | What to watch | Both legs at 2× |
| --- | --- | ---: |
| `just watch-round 1119 1-2` | Watch how close Switchback's beam groups get to the guns through Longwatch's barrage. Compare the approaches after the swap. There are 77 lobs and 11 reboots between the two legs. | 56 s |
| `just watch-round 1117 2-3` | Watch the first few seconds by the top gate. Then keep an eye on how much the losing side scores in each leg. This is the closest of the 96 rounds. | 49 s |

<details>
<summary>After watching · both scorecards</summary>

The viewer scores each leg. Add the two scores for each team to get the round result.

| Seed | Team | First leg | Return leg | Total |
| --- | --- | ---: | ---: | ---: |
| 1119 | Longwatch | 1,988.0 | 676.9 | **2,664.9** |
| 1119 | Switchback | 349.2 | 1,990.0 | 2,339.2 |
| 1117 | Longwatch | 618.1 | 1,988.0 | 2,606.1 |
| 1117 | Switchback | 1,885.0 | 724.0 | **2,609.0** |

Gate 1 won both legs of 1119. Switchback's valid beam hits went from
19 to 53 after the swap. On 1117 both winners collected the same survivor
bonus. Switchback needed more than 721.1 in the return leg and got 724.

</details>

## Who won?

**Longwatch took 52 rounds to Switchback's 44. Switchback won 110 of
the 192 individual games.** Each experimental round adds the scores
from both assignments of one gate pair on one seed. The teams split 50
rounds. Longwatch won its rounds by 1,054 points on average and
Switchback by 1,856.

| Gates | Longwatch game wins, listed / swapped (each of 32) | Round wins, Longwatch–Switchback | Mean Longwatch round margin |
| --- | ---: | ---: | ---: |
| 1–2 | 18 / 6 | 19–13 | −527.0 |
| 1–3 | 22 / 16 | 24–8 | +689.9 |
| 2–3 | 13 / 7 | 9–23 | −1,002.9 |
| All pairs equally weighted | 53 / 29 (each of 96) | **52–44** | **−280.0** |

Longwatch averaged +11.7 in combat and −291.7 in survivor bonuses.
The 95% interval for its overall margin runs from −675.5 to +115.5.
These development games give us no clear favourite.

The distinction matters for the league. As an exploratory check, add all
six games on each seed before awarding a point, as [§1](../../sprints/planning/ruleset/ruleset.md)
would require with three eligible gates. Switchback edges that count
17–15. These are the same games regrouped, with no official league result.

## What continued coaching adds

Hold the opposing team at full strength. Compare the same opening with
and without further orders. Wins are out of 96 rounds. The other columns
give the average change per round, with 95% intervals for margin and
placement. Combat plus the survivor bonus gives the change in margin.

| Coach | Wins, opening only → full | Margin | Placement points | Combat | Survivor bonus |
| --- | ---: | ---: | ---: | ---: | ---: |
| Longwatch | 20 → 52 | +1,724.7 [1,231.0, 2,218.3] | +0.333 [0.204, 0.463] | +537.2 | +1,187.5 (69%) |
| Switchback | 21 → 44 | +1,463.7 [952.2, 1,975.2] | +0.240 [0.109, 0.370] | +515.8 | +947.9 (65%) |

Longwatch gained margin on 29 of the 32 seeds and its interval cleared
zero on each gate pair. Switchback gained on 27 seeds, with its largest
effect on 2–3. For Switchback only that pair's margin interval cleared
zero. Its gain also varied by side, averaging +272.1 in the listed leg
and +1,191.6 in the return leg.

### How much the whole coach adds

The [secondary comparison](../../crates/krobots-eval/README.md#the-experiment)
in the frozen harness starts from autonomous play, including no opening
orders. The opponent still plays at full strength.

| Coach | Wins, autonomous → full | Margin | Placement points | Combat | Survivor bonus |
| --- | ---: | ---: | ---: | ---: | ---: |
| Longwatch | 14 → 52 | +1,763.2 [1,303.2, 2,223.2] | +0.396 [0.258, 0.534] | +617.4 | +1,145.8 (65%) |
| Switchback | 30 → 44 | +797.3 [170.0, 1,424.5] | +0.146 [−0.027, 0.318] | +255.6 | +541.7 (68%) |

**Switchback did better with no orders than with opening orders alone**
against full Longwatch. Part of the larger gain over opening orders alone
is recovery from that weaker result. For the whole coach, Switchback's
placement interval includes zero. The experiment cannot tell us why
leaving its opening orders in place hurt.

| Longwatch wins out of 96 | Switchback full | Opening only | Autonomous |
| --- | ---: | ---: | ---: |
| Longwatch full | 52 | 75 | 66 |
| Opening only | 20 | 42 | 18 |
| Autonomous | 14 | 18 | 21 |

## The Hunter check

Fable asked for the common reference on the same build. We repeated the
full and autonomous Hunter games with each team as entrant 1. All 2,304
game records matched the earlier development runs after accounting for
the different pairing numbers. These repetitions add no independent seeds.

Against **full Hunter** there was little room to gain wins. The interval
for Switchback's gain in margin barely cleared zero, by just 1.9 points.
The links give each gate pair,
both assignments and the autonomous Hunter stress test.

| Coach | Wins, opening only → full | Margin | Placement points | Combat | Survivor bonus |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Longwatch](2026-12-29-longwatch-hunter.md) | 96 → 96 | +1,146.3 [996.4, 1,296.2] | 0 [0, 0] | +385.8 | +760.4 (66%) |
| [Switchback](2026-12-29-switchback-hunter.md) | 95 → 96 | +125.1 [1.9, 248.3] | +0.010 [−0.011, 0.032] | +52.1 | +72.9 (58%) |

Each figure is rounded separately. The earlier [Switchback analysis](../../sprints/013-switchback.md#headline-development-matrix--keep-version-2)
also reports the subset of development seeds left out of its tuning.

## How to check the result

Ken froze both teams, their ordered rosters and the [experiment plan](README.md#plan-for-the-council-teams-experiment)
at `council-freeze-01` (`6f83a9ce49f69b9e3b2b39259f8c5305116a690f`)
before play. Longwatch v1 was entrant 1 and Switchback v2 entrant 2.
Listed means Longwatch at the lower numbered gate. Swapping gates keeps
entrant numbers and their random streams with the teams. The experiment
does not test reversing those numbers.

The [full cross-team report](2026-12-29-council.md) includes both
assignments, each gate pair, the pooled comparisons and all nine pairings.
Run `20261229T195222Z-18718ef0-22268-0` completed 1,728 games and
1,704,183 ticks without failure. All 1,152 opening checks matched.
The viewer test checks the four featured games against their recorded
final state hashes.

Each seed contributes the mean of its three gate pairs. Intervals use
Student's t over 32 development seeds. Many comparisons share those
seeds, some used in tuning. There is no adjustment for multiple
comparisons. At this point all 100 reserved seeds were still unused.
See the subsequent [held-out experiment](2026-12-29-heldout.md).
