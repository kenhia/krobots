# First preseason · Why gate 3 keeps going out

[Gate investigation](#the-opening-fight) · [Field tests](#what-changed-when-we-moved-the-starts) · [Standings](#final-practice-tables) · [Evidence](#reproducibility)

**Gate 3 was in the opening fight in all 144 three-team games.**
By the first elimination, both opponents had hit its armed robots
in 121 games. The effect survived removing every obstacle. Moving the
starts on the open field changed who fought first and who survived.

Six public development seeds (1105–1110), four teams, every pair and
trio, all six assignments per round. All 360 scheduled games finished.
No missing rounds or failures. Only those games enter the practice tables.
The field tests below are separate diagnostics.

## The opening fight

On Crossroads, gate 3 is about 688 m from each other gate, measured
centre to centre. Gates 1 and 2 are 1,160 m apart. See the
[field definition](../../../../crates/krobots-sim/src/field.rs).
Gates 1 and 2 face each other. Gate 3 faces down from the top edge.
The left and right routes have different obstacles.

**Follow one game.** Open [1105 LSF](../pass-1/LSF.txt), assignment
`1,3,2`. Switchback at gate 3 takes an armed-unit hit from Firefly at
tick 129 and from Longwatch at 152. It returns a hit on Firefly at 199.
By the time Switchback goes out at 550, its armed robots have taken
31 hits. Firefly's have taken 20. Longwatch's have taken zero.
Longwatch remains at the end.

For this study a hit means a valid hostile hit **on an armed target**.
Scout hits, friendly hits and invalid hits do not count. We stop
strictly before the first elimination tick, excluding simultaneous
finishing hits. A two-opponent count means each landed at least one
hit on that team's armed force. They need not have hit the same robot
or fired at the same moment.

| Across 144 starts per gate | Gate 1 | Gate 2 | Gate 3 |
| --- | ---: | ---: | ---: |
| Took a hit before tick 300 | 54 | 92 | 134 |
| Hit by both opponents before tick 300 | 0 | 0 | 31 |
| Hit by both before tick 400 | 13 | 15 | 78 |
| Hit by both before first elimination | 63 | 77 | 121 |
| Median hits taken before first elimination | 5.5 | 13 | 24 |
| Eliminated first | 22 | 37 | 85 |
| Led individual games on combat | 29 | 69 | 46 |
| Earned survival bonus | 79 | 57 | 7 |

The fixed cutoffs are exploratory checks. The earliest elimination
was tick 404, so every game contributes the same observation time at
both cutoffs. At gate 3, two opponents hit Longwatch in 33 of 36
starts before anyone went out, Switchback in 28, Firefly in 30 and
Pharos in 30. All four teams went out first most often at gate 3.

**Gate 3 often started the fight itself.** It dealt the first hit in
68 games, received it in 75, and traded hits in one. In 114 games,
both pairings involving gate 3 exchanged at least one hit in either
direction before a hit between gates 1 and 2. In some of these games
the latter never occurred before elimination. This fits early exposure
to two opponents. It gives no evidence of coordinated targeting.

Taking fire from both sides cannot by itself explain survival.
Gate 3 still earned a bonus only seven times in the 59 games where
it got past the first elimination. On [1110 LFP](../pass-6/LFP.txt)
at `3,2,1`, Pharos at 3 and Longwatch at 1 both reached the 6,000-tick
limit. Neither received a bonus. All other scheduled games ended by
firing closure.

| Seed | First out, gates 1 / 2 / 3 | Bonuses, gates 1 / 2 / 3 | Gate 3 hit by both |
| --- | ---: | ---: | ---: |
| 1105 | 4 / 5 / 15 | 14 / 9 / 1 | 21/24 |
| 1106 | 5 / 5 / 14 | 15 / 8 / 1 | 21/24 |
| 1107 | 3 / 9 / 12 | 14 / 10 / 0 | 21/24 |
| 1108 | 4 / 4 / 16 | 12 / 10 / 2 | 19/24 |
| 1109 | 2 / 7 / 15 | 14 / 9 / 1 | 19/24 |
| 1110 | 4 / 7 / 13 | 10 / 11 / 2 | 20/24 |

In duels the same gates earned **71 / 76 / 69** bonuses in 144 starts
each. With gate 1 empty, gate 2 beat gate 3 on survival awards 42–30.
With gate 2 empty, gate 3 led gate 1 by 39–33. With gate 3 empty,
gate 1 led gate 2 by 38–34.

## What changed when we moved the starts

We replayed all 144 trios and matched their segment seeds and final
hashes. Then we ran 144 **diagnostic** games per variant. We kept the
same entrant assignments, team releases, competition and derived seeds,
pad grids and headings. Each row is a matched set on the same six seeds.

| Field | First fight 1–2 / 1–3 / 2–3 | Gate 3 hit by both | Gate 3 first out | Bonuses 1 / 2 / 3 |
| --- | ---: | ---: | ---: | ---: |
| Crossroads | 0 / 50 / 94 | 121 | 85 | 79 / 57 / 7 |
| Reflect only the obstacles left to right | 0 / 110 / 34 | 130 | 87 | 38 / 100 / 6 |
| Open field, original starts | 0 / 93 / 51 | 108 | 88 | 51 / 86 / 7 |
| Open field, 800 m between every pair | 62 / 48 / 34 | 87 | 44 | 37 / 47 / 60 |

**Cover changes which side engages first.** Reflecting it flipped the
more frequent opening from 2–3 to 1–3. Removing cover left gate 3 in
every opening and barely changed its survival. Even without obstacles,
the two sides differ. Launch order, team behaviour and orientation
remain possible contributors.

**Starting layout had the larger effect on gate 3.** On open ground
we held gate 3 at (700, 80) and moved the side gates from (120, 450)
and (1280, 450) to approximately (300, 773) and (1100, 773). Gate 3
went from 1–2 bonuses per pass to 9–11. This intervention also changed
approach angles and room behind the teams. Gate 3 alone faced the new
triangle's centre. One game on that field had two simultaneous first
eliminations, counted for both gates.

**Keep the test field out of competition.** Gate 3 now led survival.
Switchback collected zero bonuses across all 108 of its starts on
the equilateral layout, including 72 at the side gates. A fix for one
gate could put a particular style at a disadvantage.

The next useful test is to vary side-gate position in smaller steps
on open ground, holding one coordinate fixed at a time. Compare the
first engagement, two-opponent exposure, and survival by team and gate.
Keep the score formula fixed. The present results show a layout effect
on these teams. They cannot establish that placement is fair or unfair
for all teams. The six passes are the replications. Games within a pass
reuse derived seeds.

## Final practice tables

Each team played 18 six-game rounds in each format, 108 games per
format and 36 starts at each gate. Placement awards one point per
opponent beaten on six-game raw score. All comparisons were strict.
The last column awards placement on combat alone within the same rounds.

| Pairs | Points / 18 | Raw | Combat margin | Bonus | Share | Without bonus |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Firefly | 18 | 175,533.47 | +31,538.69 | 86,000 | 49.0% | 15 |
| Switchback | 8 | 135,575.99 | −775.01 | 61,000 | 45.0% | 8 |
| Pharos | 6 | 101,966.98 | −13,684.76 | 37,000 | 36.3% | 6 |
| Longwatch | 4 | 98,648.69 | −17,078.91 | 32,000 | 32.4% | 7 |

| Trios | Points / 36 | Raw | Combat margin | Bonus | Share | Without bonus |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Firefly | 28 | 146,636.64 | +65,835.47 | 43,991.53 | 30.0% | 32 |
| Pharos | 20 | 116,453.04 | −40,443.21 | 49,656.39 | 42.6% | 11 |
| Longwatch | 15 | 111,487.32 | −16,918.21 | 37,401.39 | 33.5% | 13 |
| Switchback | 9 | 87,798.89 | −8,474.05 | 10,000 | 11.4% | 16 |

Raw totals rank teams in placement order. Combat margin sums the team's
combat less each opponent's across the rounds. It preserves pair ranks
and orders the trios Firefly, Switchback, Longwatch, Pharos. Removing
the bonus changes **19 of 108** within-round opponent comparisons.
Longwatch and Pharos trade third and fourth in pairs. Switchback and
Pharos trade second and fourth in trios. The teams might play differently
under different incentives.

| Team | Pair awards 1 / 2 / 3 | Mean bonus | Trio awards 1 / 2 / 3 | Mean bonus |
| --- | ---: | ---: | ---: | ---: |
| Firefly | 25 / 30 / 31 | 796.30 | 25 / 17 / 3 | 407.33 |
| Switchback | 23 / 20 / 18 | 564.81 | 5 / 5 / 0 | 92.59 |
| Pharos | 10 / 12 / 15 | 342.59 | 27 / 20 / 3 | 459.78 |
| Longwatch | 13 / 14 / 5 | 296.30 | 22 / 15 / 1 | 346.31 |

Means include zero awards. The bonus is capped at 1,000 or twice
gross hostile credit, whichever is smaller. Fourteen awards were
partial, 13 at gate 1 and one at gate 2.

### When the third team joined

**Switchback beat Pharos in all six duels.** Firefly's arrival reversed
their order five times. Switchback finished last in 10 of the 12 trio
rounds it shared with Firefly. It took first in three of the six
Longwatch–Switchback–Pharos rounds. Firefly swept its 18 duels, yet
Pharos led it five times when Longwatch was the third team.

The first team minus the second gives each margin in
[all 72 comparisons](comparisons.csv). The table counts strict
reversals, out of six for each guest. There were 24 reversals,
48 unchanged orders and no ties gained or lost.

| Pair | Guest | Reversals | Other guest | Reversals |
| --- | --- | ---: | --- | ---: |
| Longwatch–Switchback | Firefly | 2 | Pharos | 3 |
| Firefly–Pharos | Longwatch | 5 | Switchback | 0 |
| Longwatch–Firefly | Switchback | 1 | Pharos | 1 |
| Switchback–Pharos | Longwatch | 2 | Firefly | 5 |
| Longwatch–Pharos | Switchback | 4 | Firefly | 0 |
| Switchback–Firefly | Longwatch | 1 | Pharos | 0 |

## Reproducibility

- [Sprint notes and run accounting](../../../../sprints/020-preseason-gate-three.md)
  · [Plan](../../../../sprints/planning/preseason-01.md)
  · [First three passes](../through-3/README.md).
- [Round totals](rounds.csv) · [Every appearance](appearances.csv)
  · [Entrant ID comparisons](by-id.csv). Read assignment digits in
  ascending ID order. Every pair used each ID order three times and
  every trio used every order once. ID and seed change together.
- [Opening hits](opening.csv) give the first hit from each source gate
  and the number taken before first elimination. Blank means no such hit.
  [Diagnostic matches](diagnostics.csv) use the same assignment keys.
  Each hit column gives the first tick for that ordered pair of gates
  before the first elimination. A blank exit means the team stayed in.
- Run `just check-preseason` with Python 3.10+ to verify the archives
  without playing. See the [two viewer picks](../through-3/README.md#watch-the-same-gates-twice)
  for the same duel at the same gates on two seeds.
