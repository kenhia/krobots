# Sprint 013 — Switchback

## A beam team with a decision to make

I wanted to see whether a coach could bring enough guns to the same
fight without draining the Runners on the way. I kept the [published
roster and deployment](planning/ruleset/reviews/ken-1220b-astra.md#my-team--switchback)
exactly. Four 147-credit Lookouts and five 80-credit Runners cost 988.
The existing Twin-beam runner has exactly the required parts. Two
Lookouts, two Runners, two more Lookouts and three more Runners give
each wing eyes early and leave one Runner in reserve.

The [team](../crates/krobots-teams/src/internal/switchback/README.md)
is registered as `switchback`, with the named roster `Switchback`.
Both wings patrol and fight on their own. With no coach, each pilot
uses its roster position to pick a lane, follows the shared evidence,
routes around observed blocks, crosses enemy lines of fire and manages
its own charge. It predicts the firing position after movement and
checks the lane for friendlies. The same pilot runs in all three variants.

Every 20 ticks the captain can redirect the search, concentrate on
a contact, set approach points on opposite flanks, commit the reserve,
relieve a Runner or reassign a separated unit. The opening draw swaps
the two search sides. Search orders last up to 360 ticks in the pilot.
Tactical orders expire after 40. The opening-only control still reacts
to enemies and can patrol indefinitely.

Two details differ from the sketch. I left out the unused stationary
defence mode because the captain never asks for it. I used charge
thresholds for relief instead of a fixed withdrawal timer. A Runner
drops back below 22 energy and rejoins at 60. The captain remembers
who is recovering. That lets a unit that fired on the way out take
longer to recover. The commitment itself has a 100-tick clock.

## Development on 2026-12-28

Version 1 could already beat full Hunter on all four opening seeds with
or without a coach. In self-play its adaptive orders gained some mean
margin but lost placement points. That gave me little reason to send
a distant wing charging into every fight.

Version 2 estimates the sprint to 135 m at top speed. A distant Runner
must have time left in the commitment and enough energy for the net
sprint cost (0.62 per tick), one twin volley (16) and an exit (20).
Otherwise it stages at cruise. I also narrowed the flanks, let Lookouts
close farther, reduced repeated search orders, spread the search over
distinct broadcast cells and checked the full beam lane for stale or XS
aims. These changed together, so this comparison cannot isolate a
single tuning change.

All runs used `krobots-eval`, build `65f26a05170b-dirty`, ten workers,
the first N seeds of `dev-32`, all three Crossroads gate pairs and both
assignments. Each ran autonomous, opening-only and full Switchback as
entrant 1 against each listed opponent as entrant 2. Hunter and
Wanderer used Balanced. Switchback always used its own roster.

| Run | ID | Version | Purpose | N | Segments | Ticks | Wall seconds |
| --- | --- | ---: | --- | ---: | ---: | ---: | ---: |
| A | `20261228T203235Z-f7df01e9-31000-0` | 1 | development | 4 | 72 | 64,604 | 8.458 |
| B | `20261228T203255Z-deec6f8e-42872-0` | 1 | tuning | 4 | 144 | 127,951 | 8.137 |
| C | `20261228T203436Z-62d9a68c-43908-0` | 2 | tuning | 8 | 432 | 375,521 | 23.873 |
| D | `20261228T203752Z-b0b04edb-47040-0` | 2 | development | 8 | 432 | 375,547 | 19.466 |

The ledger has four starts and four completions, 1,080 segments,
943,623 ticks and 59.934 wall seconds. No failures, interruptions,
imports or unentered games. All 360 matched full and opening-only
openings agreed on orders and draws. The summaries show no refused
Switchback orders or controller faults.

### Paired changes for Switchback

Each row holds the opponent fixed. Figures are the difference of the
two variants' round results averaged equally over gate pairs within
each seed, then over seeds, with 95% paired intervals. Combat excludes
the survivor bonus. The same small seed prefixes recur across these
runs. These are development measurements.

| Run | Opponent | Switchback change | Round margin | Placement | Combat margin |
| --- | --- | --- | ---: | ---: | ---: |
| A | hunter full | full − opening-only | +291.5 [-421.8, 1004.7] | +0.000 [0.000, 0.000] | +41.5 [-178.9, 261.9] |
| A | hunter full | full − autonomous | +252.3 [-441.6, 946.2] | +0.000 [0.000, 0.000] | +85.6 [-95.9, 267.1] |
| A | hunter full | opening-only − autonomous | -39.2 [-1265.3, 1186.9] | +0.000 [0.000, 0.000] | +44.1 [-309.3, 397.5] |
| B | hunter autonomous | full − opening-only | +616.8 [-1371.7, 2605.3] | +0.000 [-0.433, 0.433] | +116.8 [-583.4, 817.0] |
| B | hunter autonomous | full − autonomous | -70.6 [-489.6, 348.3] | +0.000 [0.000, 0.000] | -70.6 [-489.6, 348.3] |
| B | hunter autonomous | opening-only − autonomous | -687.5 [-2433.3, 1058.4] | +0.000 [-0.433, 0.433] | -187.5 [-677.2, 302.3] |
| B | switchback full | full − opening-only | +129.3 [-3627.2, 3885.9] | -0.167 [-0.851, 0.518] | -37.3 [-1035.3, 960.6] |
| B | switchback full | full − autonomous | +862.2 [-1883.8, 3608.3] | +0.000 [-0.750, 0.750] | +195.6 [-615.0, 1006.1] |
| B | switchback full | opening-only − autonomous | +732.9 [-793.1, 2258.9] | +0.167 [-0.140, 0.473] | +232.9 [17.8, 448.1] |
| C | hunter full | full − opening-only | +387.5 [70.7, 704.4] | +0.000 [0.000, 0.000] | +137.5 [39.9, 235.2] |
| C | hunter autonomous | full − opening-only | +1057.2 [191.6, 1922.7] | +0.083 [-0.114, 0.280] | +390.5 [177.3, 603.7] |
| C | hunter full | full − autonomous | -81.8 [-221.1, 57.5] | +0.000 [0.000, 0.000] | -81.8 [-221.1, 57.5] |
| C | hunter autonomous | full − autonomous | +431.0 [34.2, 827.9] | +0.083 [-0.046, 0.212] | +264.4 [84.5, 444.2] |
| C | hunter full | opening-only − autonomous | -469.4 [-805.2, -133.5] | +0.000 [0.000, 0.000] | -219.4 [-330.6, -108.1] |
| C | hunter autonomous | opening-only − autonomous | -626.2 [-1650.5, 398.1] | +0.000 [-0.211, 0.211] | -126.2 [-447.6, 195.2] |
| C | switchback full | full − opening-only | -104.8 [-1222.0, 1012.5] | +0.042 [-0.365, 0.448] | -21.4 [-472.7, 429.8] |
| C | switchback full | full − autonomous | +1234.8 [-146.2, 2615.8] | +0.208 [-0.155, 0.571] | +484.8 [-36.8, 1006.4] |
| C | switchback full | opening-only − autonomous | +1339.5 [320.0, 2359.1] | +0.167 [-0.044, 0.377] | +506.2 [184.4, 828.0] |
| D | wanderer full | full − opening-only | -51.1 [-378.9, 276.6] | +0.000 [0.000, 0.000] | -134.5 [-293.6, 24.6] |
| D | wanderer full | full − autonomous | -186.5 [-316.1, -56.9] | +0.000 [0.000, 0.000] | -186.5 [-316.1, -56.9] |
| D | wanderer full | opening-only − autonomous | -135.4 [-456.3, 185.6] | +0.000 [0.000, 0.000] | -52.0 [-197.3, 93.2] |
| D | switchback autonomous | full − opening-only | +424.0 [-757.3, 1605.3] | +0.042 [-0.191, 0.274] | +174.0 [-151.7, 499.7] |
| D | switchback opening-only | full − opening-only | +108.8 [-996.9, 1214.5] | +0.083 [-0.164, 0.330] | +108.8 [-286.2, 503.9] |
| D | switchback autonomous | full − autonomous | +640.3 [-547.6, 1828.2] | +0.000 [-0.298, 0.298] | +223.6 [-145.3, 592.6] |
| D | switchback opening-only | full − autonomous | +367.5 [-1453.3, 2188.3] | +0.208 [-0.047, 0.464] | +200.8 [-383.7, 785.3] |
| D | switchback autonomous | opening-only − autonomous | +216.3 [-1105.9, 1538.6] | -0.042 [-0.318, 0.235] | +49.6 [-268.0, 367.3] |
| D | switchback opening-only | opening-only − autonomous | +258.7 [-1262.5, 1779.9] | +0.125 [-0.171, 0.421] | +92.0 [-425.5, 609.5] |

### What to test next

Against full Hunter in C, every variant won all 24 rounds. Full beat
opening-only on mean margin in all eight seeds, gaining 137.5 in
combat and another 250 through the bonus. But opening-only had given
up 469.4 against autonomous. Even with all the captain's later calls,
the team averaged 81.8 below autonomous. The full minus opening-only
round margin was +771.7 on gates 1–2, +324.6 on 1–3 and +66.3 on 2–3.
Each pair's interval still includes zero.

Against autonomous Hunter, full went 23–1 to the other variants'
21–3. Against Wanderer all three went 24–0 and full lost 186.5
points of mean margin to autonomous. Against full Switchback the
adaptive orders lost 104.8 to opening-only on margin but picked up
one more win in 24 rounds. The self-play intervals are wide. I would
keep the independent patrol as a serious alternative to the coach's
opening, and look at arrival charge and the cost of the wider flank
before attributing the gains to any particular order.

The clean-commit development matrix and the other council team's
matchups remain separate steps under the [experiment plan](../docs/eval/README.md#plan-for-the-council-teams-experiment).
No held-out seeds were played.

## Verification

Offline `just check` passed with 614 tests passing and the scout
benchmark ignored as usual. All four pinned machine replays passed
unchanged. Seven Switchback tests cover autonomous pursuit and fire,
friendly lanes and energy, observed stun timing, wing assignments and
relief, sprint timing and cost, order expiry, and route invalidation.
