# Crossroads preseason · Opening pass

31 December 2026 · Development seed 1105 · [Plan](../../../../sprints/planning/preseason-01.md)

## Watch first

Run `just watch-preseason` from the repository root. **Space** starts
each game at 2×. Press **[** to slow down, **R** to restart, or close
the window for the next game. The numbers below give gates in the order
the teams appear on each line.

1. **Switchback vs Pharos, 1–2.** Can Switchback close the distance?
   Watch the gap between first contact at tick 173 and the first tags
   from each side at 180 and 252. Both sides rely entirely on beams.
2. **Longwatch vs Firefly, 3–1.** Both teams make contact on tick 79.
   Look for the first exchange around 174–179. Follow Firefly's single
   mortar through the crowd. All seven of its shots land valid hits.
3. **Switchback vs Firefly, 3–1.** Same gates and same swarm. This time
   watch how the mobile beams meet it. Switchback lands its first tag
   at 144. Firefly answers at 213. Eight reboots keep the fight going.
4. **Pharos vs Longwatch, 2–1.** The longest game of the pass. Watch the
   sky as well as the score. Both sides remove 27 integrity points.
   Look again at ticks 2126 and 2224, then let the last shells land.

## Results

**Firefly led both tables. Switchback changed the most when the third
team arrived.** It beat Longwatch and Pharos head to head. Both finished
ahead of it in every trio they shared. That accounts for all four
reversals in twelve comparisons. Combat alone also reversed in those
four cases. Switchback never earned a survival bonus in a trio.

Each team played **three complete rounds and 18 games per format**.
No missing rows. Placement is awarded once per six-game round. Each
opponent beaten earns one point. Figures below are rounded for display.
The last column recomputes placement on combat alone using the same games.

| Pairs | Points / 3 | Raw | Combat margin | Bonus | Share of raw | Points without bonus |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Firefly | 3 | 27,107.89 | +3,744.24 | 13,000 | 48.0% | 2 |
| Switchback | 2 | 22,648.11 | −328.01 | 10,000 | 44.2% | 2 |
| Pharos | 1 | 18,213.55 | −1,462.18 | 7,000 | 38.4% | 1 |
| Longwatch | 0 | 17,409.16 | −1,954.04 | 6,000 | 34.5% | 1 |

| Trios | Points / 6 | Raw | Combat margin | Bonus | Share of raw | Points without bonus |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Firefly | 6 | 28,866.41 | +16,583.06 | 9,763.35 | 33.8% | 6 |
| Pharos | 4 | 19,291.79 | −6,705.60 | 8,000 | 41.5% | 2 |
| Longwatch | 2 | 18,658.96 | −1,092.12 | 6,000 | 32.2% | 4 |
| Switchback | 0 | 10,432.01 | −8,785.34 | 0 | 0% | 0 |

Raw totals give the same order as placement. Combat margin sums our
combat less each opponent's, counting both opponents in trios. Ranking
by this margin swaps Longwatch and Pharos in trios. Removing bonuses
from placement changes **three of 18** opponent comparisons. Longwatch
overtakes Firefly head to head and Pharos in both shared trios. The pair
table then has joint first and joint third. This is arithmetic on the
games played. Teams might change tactics under different scoring.

## Who benefits when the empty gate fills?

Read each row as the first team minus the second over six games.
**L** is Longwatch, **S** Switchback, **F** Firefly and **P** Pharos.
A positive margin favours the first team. Parentheses show the change
from their duel. Links open the full runner reports.

| Pair | Alone | First guest | Other guest |
| --- | ---: | ---: | ---: |
| [LS](LS.txt) | −2,587.40 | [F](LSF.txt) **+3,399.70** (+5,987.10) | [P](LSP.txt) **+2,677.11** (+5,264.51) |
| [FP](FP.txt) | +3,181.21 | [L](LFP.txt) +841.36 (−2,339.85) | [S](SFP.txt) +8,382.09 (+5,200.88) |
| [LF](LF.txt) | −1,682.70 | [S](LSF.txt) −1,853.90 (−171.20) | [P](LFP.txt) −2,138.52 (−455.82) |
| [SP](SP.txt) | +5,964.91 | [L](LSP.txt) **−4,319.81** (−10,284.72) | [F](SFP.txt) **−1,258.19** (−7,223.10) |
| [LP](LP.txt) | −3,683.94 | [S](LSP.txt) −1,642.70 (+2,041.24) | [F](LFP.txt) −1,297.15 (+2,386.79) |
| [SF](SF.txt) | −6,880.32 | [L](LSF.txt) −5,253.60 (+1,626.72) | [P](SFP.txt) −9,640.28 (−2,759.96) |

Eight unchanged orders, four strict reversals in bold, zero ties gained
or lost. The two guests always agreed on the order, sometimes by very
different margins. Each comparison has **one pass** of evidence.
Adding a guest also changes the random draws. These matches cannot
isolate the effect of an extra opponent.

**After watching the first pick**, open [LSP](LSP.txt) at assignment
`1,3,2`. Pharos starts at gate 1, Longwatch at 3 and Switchback at 2.
Switchback leads combat with 958.71. Pharos earns 500.78 in combat and
survives for another 1,000. Then compare [SFP](SFP.txt). Firefly takes
five survival bonuses there, Pharos one. In both rounds Pharos also
beats Switchback on six-game combat, by 319.81 and 258.19 respectively.

## Where the survival bonuses went

Each cell gives awards from gates **1 / 2 / 3**, six starts per gate,
and mean bonus across all 18 games including zeros.

| Team | Pairs | Mean | Trios | Mean |
| --- | ---: | ---: | ---: | ---: |
| Longwatch | 4 / 1 / 1 | 333.33 | 4 / 2 / 0 | 333.33 |
| Switchback | 4 / 3 / 3 | 555.56 | 0 / 0 / 0 | 0 |
| Firefly | 3 / 5 / 5 | 722.22 | 6 / 3 / 1 | 542.41 |
| Pharos | 1 / 2 / 4 | 388.89 | 4 / 4 / 0 | 444.44 |

Gate 3 earned **one of 24** trio awards. Gate 1 earned 14 and gate 2
earned nine. Check whether that pattern persists on other seeds before
drawing conclusions about the field. Under
[§9.6](../../../../sprints/planning/ruleset/ruleset.md) the award is
the smaller of 1,000 and twice gross hostile credit. In [LSF](LSF.txt)
at `2,3,1`, Firefly earned 381.675 gross and a 763.35 bonus.

## Verification

All 60 games ended by firing closure, the longest after 2,265 ticks.
The [attempt log](attempts.csv) lists the exact arguments to
`krobots-run` on clean build `06e8b4143972`. All commands exited zero
with empty stderr. The [ledger totals](../../totals.md) include
60 development games (68,008 ticks, 49.528 s) and five separately
accounted reproductions (6,261 ticks, 9.045 s). The four picks and
LSP `1,3,2` matched the original reports including segment seeds and
final hashes. The private order and draw logs stay local.

Run `just check-preseason` with Python 3.10+ or pass the interpreter
path as its argument. It reads the archived results without playing.
[Collector and sprint notes](../../../../sprints/018-preseason-opener.md)
cover validation and Fable's independent review. These practice results
carry no season points.
