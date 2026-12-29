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

Runs A–D used `krobots-eval`, build `65f26a05170b-dirty`, ten workers,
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

Through D the ledger had four starts and four completions, 1,080 segments,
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

## Verification

Offline `just check` passed with 614 tests passing and the scout
benchmark ignored as usual. All four pinned machine replays passed
unchanged. Seven Switchback tests cover autonomous pursuit and fire,
friendly lanes and energy, observed stun timing, wing assignments and
relief, sprint timing and cost, order expiry, and route invalidation.

## Headline development matrix — keep version 2

On 2026-12-28 I rebuilt from clean commit `02bda21dac79` and ran
`20261228T205035Z-6f6bbee7-39220-0` (schedule `6f6bbee759275b96`).
The harness recorded that commit without a dirty suffix. This is the
common-reference part of the [experiment plan](../docs/eval/README.md#plan-for-the-council-teams-experiment).
The other council team waits until both programs are frozen.

All 32 development seeds played all 18 pairings on Crossroads, gates
1–2, 1–3 and 2–3, both ways. Switchback version 2 used the Switchback
roster. Hunter version 2 and Wanderer version 3 used Balanced and
played as entrant 2. In self-play both entrants fielded all three
Switchback variants. I report the effect of changing each entrant's
coaching while holding the other entrant's variant fixed.
The harness checked 1,728 full and opening-only segment pairs across
the matrix. All matched on opening orders and draws.

**Four previous looks.** In runs A and B I saw the first four seeds
twice in total with version 1. C and D each used the first eight with
version 2. Thus seeds 1–4 by list position appeared in four earlier
runs, 5–8 in two, and 9–32 in none. Each run covered a subset of
opponents. The clean matrix alone supplies the figures below. The 864
segments overlapping C and D matched on scores, bonuses, Switchback
hostile credit, controller calls, faults, refused-order counts, beam
fouls and duration. No held-out seeds were played.

### What changed with 32 seeds

**Against full Hunter, the autonomous lead reversed.** Full won all
96 rounds, opening-only 95 and autonomous 94. Full beat opening-only
on pooled margin in 22 of 32 seeds. Its mean gain of 125.1 points
[1.9, 248.3] breaks down into 52.1 combat and 72.9 net survivor bonus,
about 58% from the bonus. The placement gain was just 0.010
[-0.011, 0.032]. Full led autonomous by 183.8 [-25.8, 393.4].

There is good reason to be cautious about that 125.1. The first eight
seeds gave 387.5. As a sensitivity check, on the remaining 24 the
gain was 37.6 [-83.1, 158.3], positive on 14 seeds. On those same 24,
full minus autonomous was 272.3 [0.6, 544.1]. This split is exploratory.
All three gate pairs favoured continued coaching on average against
full Hunter, but their individual intervals include zero and the
listed assignment on 1–2 went slightly the other way.

**Self-play gives no clear general advantage.** All 18 pooled
self-play round-margin intervals include zero. Full minus opening-only
was negative in five of the six comparisons. Against opening-only,
the estimate changed from +230.2 [-295.5, 755.8] as entrant 1 to
-405.9 [-940.7, 128.9] as entrant 2. Both combat and net bonus changed
sign. Against full, continued coaching cost 113.6 points as entrant 1
and 62.1 as entrant 2, but gained two wins in the first case and lost
five in the second. Even full minus autonomous against full changed
sign, from +378.0 to -114.9. The data leave substantial uncertainty
about the size and direction of the effect.

The clearest repeat is **starting at gate 1 against autonomous
Switchback at gate 2**. Full minus opening-only was -1373.3 points
[-1923.0, -823.6] as entrant 1 listed and -1140.7 [-1858.3, -423.0]
as entrant 2 swapped. Starting at gate 2 instead gave -165.3 and
+126.4, both intervals spanning zero. On gates 2–3 the round effect
was positive for both entrants. I would inspect that gate 1 approach
first. These comparisons share games and do not identify a cause.

The strongest gain came against defensive Hunter. It also varied by
gate pair. Against Wanderer all three variants swept every round.
Full finished in 1,037 ticks per segment on average against 1,247 for
opening-only, yet gave up 100.9 points of combat margin per round.

I am keeping version 2. The pilots are a credible control, the captain
has a measurable effect, and which orders pay depends on the opponent
and field position. The evidence does not justify a general claim that
continued coaching wins more often. Tuning a special case for one gate
pair on these seeds would make the next comparison harder to interpret.

### Round results

Each cell gives wins–draws–losses in 96 rounds, then mean round margin
and its 95% interval. The columns below vary entrant 1.

| Opponent | Autonomous | Opening-only | Full |
| --- | ---: | ---: | ---: |
| Full Hunter | 94–0–2 · 2887.1 [2691.2, 3083.1] | 95–0–1 · 2945.9 [2801.7, 3090.0] | 96–0–0 · 3070.9 [2959.2, 3182.6] |
| Autonomous Hunter | 89–0–7 · 2399.3 [2168.4, 2630.2] | 83–0–13 · 2103.4 [1818.9, 2387.8] | 91–0–5 · 2734.8 [2564.4, 2905.2] |
| Wanderer | 96–0–0 · 3466.0 [3433.3, 3498.8] | 96–0–0 · 3419.1 [3340.9, 3497.4] | 96–0–0 · 3328.6 [3258.8, 3398.5] |
| Autonomous Switchback | 47–0–49 · -63.8 [-441.3, 313.8] | 54–0–42 · 449.9 [20.7, 879.0] | 45–0–51 · 6.3 [-386.7, 399.3] |
| Opening-only Switchback | 42–0–54 · -498.4 [-891.8, -105.0] | 42–1–53 · -171.0 [-656.7, 314.6] | 47–0–49 · 59.1 [-378.6, 496.9] |
| Full Switchback | 41–0–55 · -256.8 [-649.7, 136.2] | 50–0–46 · 234.8 [-133.3, 603.0] | 52–0–44 · 121.3 [-229.3, 471.8] |

The next table shows the same self-play games from entrant 2's
perspective. Each row holds entrant 1 fixed.

| Opponent | Autonomous | Opening-only | Full |
| --- | ---: | ---: | ---: |
| Autonomous Switchback | 49–0–47 · 63.8 [-313.8, 441.3] | 54–0–42 · 498.4 [105.0, 891.8] | 55–0–41 · 256.8 [-136.2, 649.7] |
| Opening-only Switchback | 42–0–54 · -449.9 [-879.0, -20.7] | 53–1–42 · 171.0 [-314.6, 656.7] | 46–0–50 · -234.8 [-603.0, 133.3] |
| Full Switchback | 51–0–45 · -6.3 [-399.3, 386.7] | 49–0–47 · -59.1 [-496.9, 378.6] | 44–0–52 · -121.3 [-471.8, 229.3] |

### Paired differences by opponent

Each block changes only one entrant's coaching. Positive means the first
variant in the subtraction did better for that entrant. Brackets give 95% paired
Student intervals over 32 seeds. Each seed contributes one round per
gate pair. Pooled rows average the three pairs equally within each
seed before computing the interval. Rows reuse the same seeds and are
not independent tests. I made no adjustment for multiple comparisons.

- **Round margin** is the change in the varying entrant's score minus its
  opponent's, summed over both assignments.
- **Combat** and **bonus** split that change into combat margin and net
  survivor bonus. I computed bonus differences directly from both
  teams' `L` values in each segment and formed their own paired intervals.
- **Placement** is the change in round placement points, awarded after
  summing the two segments. It has no single-assignment counterpart.
- **Listed** puts entrant 1 at the lower numbered gate and entrant 2 at
  the higher. **Swapped** reverses those gates. The two segment-margin
  changes sum to the round change before rounding. Interval endpoints
  do not add.

Entrant identity fixes the team's random streams across gate swaps.
Changing which entrant gets the coaching comparison can therefore
change the estimate even after playing both ways. The two views reuse
the same 32 seeds and self-play games. I keep them separate.

### Varying entrant 1

#### Full Hunter

| Change | Gates | Round margin | Combat | Bonus | Placement | Listed | Swapped |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **full − opening-only** | **pooled** | 125.1 [1.9, 248.3] | 52.1 [-4.0, 108.3] | 72.9 [-12.0, 157.8] | 0.010 [-0.011, 0.032] | 19.4 [-119.5, 158.2] | 105.7 [6.6, 204.8] |
|  | 1-2 | 214.1 [-105.6, 533.7] | 89.1 [-43.3, 221.5] | 125.0 [-94.6, 344.6] | 0.031 [-0.032, 0.095] | -9.4 [-420.8, 402.0] | 223.5 [-53.2, 500.1] |
|  | 1-3 | 109.2 [-85.6, 304.0] | 46.7 [-64.4, 157.8] | 62.5 [-65.0, 190.0] | 0 [0, 0] | 32.4 [-33.1, 98.0] | 76.8 [-100.8, 254.3] |
|  | 2-3 | 51.9 [-75.5, 179.4] | 20.7 [-79.4, 120.7] | 31.3 [-32.5, 95.0] | 0 [0, 0] | 35.0 [-22.0, 92.0] | 16.9 [-109.8, 143.5] |
| **full − autonomous** | **pooled** | 183.8 [-25.8, 393.4] | 48.4 [-47.2, 144.0] | 135.4 [10.1, 260.8] | 0.021 [-0.009, 0.050] | 59.9 [-91.3, 211.1] | 123.9 [-21.9, 269.7] |
|  | 1-2 | 49.9 [-362.7, 462.4] | 18.6 [-129.1, 166.4] | 31.3 [-250.8, 313.3] | 0 [0, 0] | 45.4 [-340.9, 431.7] | 4.5 [-246.8, 255.7] |
|  | 1-3 | 474.3 [-58.4, 1007.0] | 161.8 [-61.5, 385.1] | 312.5 [-10.5, 635.5] | 0.031 [-0.032, 0.095] | 123.7 [-84.7, 332.1] | 350.6 [-48.0, 749.3] |
|  | 2-3 | 27.3 [-189.3, 243.8] | -35.3 [-155.2, 84.7] | 62.5 [-65.0, 190.0] | 0.031 [-0.032, 0.095] | 10.6 [-49.6, 70.7] | 16.7 [-194.8, 228.1] |
| **opening-only − autonomous** | **pooled** | 58.7 [-180.3, 297.7] | -3.8 [-99.0, 91.5] | 62.5 [-91.5, 216.5] | 0.010 [-0.027, 0.048] | 40.5 [-89.1, 170.1] | 18.2 [-163.4, 199.8] |
|  | 1-2 | -164.2 [-634.7, 306.3] | -70.5 [-249.5, 108.6] | -93.8 [-402.4, 214.9] | -0.031 [-0.095, 0.032] | 54.8 [-287.3, 397.0] | -219.0 [-502.1, 64.0] |
|  | 1-3 | 365.1 [-176.9, 907.1] | 115.1 [-91.7, 321.9] | 250.0 [-104.7, 604.7] | 0.031 [-0.032, 0.095] | 91.2 [-90.9, 273.4] | 273.9 [-159.5, 707.3] |
|  | 2-3 | -24.7 [-269.6, 220.3] | -55.9 [-178.0, 66.2] | 31.3 [-113.1, 175.6] | 0.031 [-0.032, 0.095] | -24.5 [-88.8, 39.9] | -0.2 [-229.2, 228.8] |

#### Autonomous Hunter

| Change | Gates | Round margin | Combat | Bonus | Placement | Listed | Swapped |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **full − opening-only** | **pooled** | 631.5 [297.0, 965.9] | 277.3 [156.9, 397.7] | 354.2 [125.9, 582.5] | 0.083 [-0.003, 0.170] | 400.3 [163.1, 637.6] | 231.1 [-37.4, 499.7] |
|  | 1-2 | 1775.7 [990.0, 2561.4] | 775.7 [516.8, 1034.6] | 1000.0 [450.5, 1549.5] | 0.313 [0.120, 0.505] | 1149.4 [588.9, 1709.8] | 626.3 [136.4, 1116.3] |
|  | 1-3 | -665.8 [-1225.7, -105.9] | -353.3 [-563.9, -142.7] | -312.5 [-683.8, 58.8] | -0.125 [-0.246, -0.004] | -65.7 [-435.2, 303.7] | -600.1 [-1089.2, -110.9] |
|  | 2-3 | 784.5 [347.7, 1221.4] | 409.5 [237.6, 581.4] | 375.0 [89.1, 660.9] | 0.063 [-0.026, 0.151] | 117.4 [67.2, 167.6] | 667.1 [244.6, 1089.7] |
| **full − autonomous** | **pooled** | 335.5 [59.6, 611.5] | 189.7 [84.8, 294.6] | 145.8 [-44.6, 336.3] | 0.021 [-0.040, 0.081] | 344.4 [127.4, 561.5] | -8.9 [-210.7, 192.9] |
|  | 1-2 | 1213.8 [619.7, 1808.0] | 588.8 [357.1, 820.5] | 625.0 [239.2, 1010.8] | 0.156 [-0.005, 0.318] | 934.2 [377.6, 1490.8] | 279.6 [63.9, 495.3] |
|  | 1-3 | -605.6 [-1220.9, 9.7] | -293.1 [-519.2, -67.0] | -312.5 [-726.5, 101.5] | -0.125 [-0.246, -0.004] | -26.8 [-409.8, 356.2] | -578.8 [-1062.0, -95.6] |
|  | 2-3 | 398.4 [125.5, 671.3] | 273.4 [143.3, 403.5] | 125.0 [-52.3, 302.3] | 0.031 [-0.032, 0.095] | 125.9 [60.9, 190.8] | 272.5 [14.0, 531.1] |
| **opening-only − autonomous** | **pooled** | -295.9 [-645.8, 53.9] | -87.6 [-199.9, 24.7] | -208.3 [-463.3, 46.6] | -0.063 [-0.134, 0.009] | -55.9 [-287.0, 175.2] | -240.0 [-484.7, 4.6] |
|  | 1-2 | -561.9 [-1521.6, 397.8] | -186.9 [-493.6, 119.8] | -375.0 [-1046.4, 296.4] | -0.156 [-0.363, 0.051] | -215.2 [-892.3, 461.9] | -346.7 [-877.5, 184.0] |
|  | 1-3 | 60.2 [-398.1, 518.6] | 60.2 [-99.4, 219.8] | 0.0 [-317.2, 317.2] | 0 [0, 0] | 39.0 [-353.0, 430.9] | 21.3 [-273.5, 316.0] |
|  | 2-3 | -386.1 [-897.1, 124.8] | -136.1 [-326.4, 54.2] | -250.0 [-604.7, 104.7] | -0.031 [-0.143, 0.080] | 8.5 [-77.5, 94.5] | -394.6 [-899.7, 110.5] |

#### Wanderer

| Change | Gates | Round margin | Combat | Bonus | Placement | Listed | Swapped |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **full − opening-only** | **pooled** | -90.5 [-197.5, 16.5] | -100.9 [-164.7, -37.1] | 10.4 [-54.2, 75.1] | 0 [0, 0] | -18.2 [-90.8, 54.4] | -72.3 [-148.9, 4.3] |
|  | 1-2 | -98.5 [-229.4, 32.4] | -129.7 [-218.7, -40.8] | 31.3 [-32.5, 95.0] | 0 [0, 0] | -105.8 [-163.9, -47.6] | 7.3 [-110.5, 125.1] |
|  | 1-3 | -158.6 [-338.3, 21.1] | -96.1 [-193.4, 1.3] | -62.5 [-190.0, 65.0] | 0 [0, 0] | -41.4 [-98.7, 16.0] | -117.2 [-290.0, 55.6] |
|  | 2-3 | -14.4 [-217.5, 188.7] | -76.9 [-186.3, 32.5] | 62.5 [-65.0, 190.0] | 0 [0, 0] | 92.5 [-99.7, 284.7] | -106.9 [-178.8, -35.0] |
| **full − autonomous** | **pooled** | -137.4 [-213.0, -61.8] | -116.6 [-171.4, -61.7] | -20.8 [-63.3, 21.7] | 0 [0, 0] | -35.7 [-68.3, -3.2] | -101.7 [-169.4, -34.0] |
|  | 1-2 | -175.7 [-246.2, -105.1] | -175.7 [-246.2, -105.1] | 0 [0, 0] | 0 [0, 0] | -105.5 [-156.1, -54.8] | -70.2 [-122.4, -18.0] |
|  | 1-3 | -296.8 [-468.4, -125.2] | -234.3 [-321.2, -147.4] | -62.5 [-190.0, 65.0] | 0 [0, 0] | -36.8 [-102.5, 28.9] | -260.0 [-444.6, -75.4] |
|  | 2-3 | 60.3 [-36.1, 156.7] | 60.3 [-36.1, 156.7] | 0 [0, 0] | 0 [0, 0] | 35.1 [-29.8, 100.0] | 25.2 [-41.1, 91.5] |
| **opening-only − autonomous** | **pooled** | -46.9 [-139.7, 45.8] | -15.7 [-75.6, 44.3] | -31.3 [-78.1, 15.6] | 0 [0, 0] | -17.5 [-86.1, 51.1] | -29.4 [-84.8, 26.0] |
|  | 1-2 | -77.2 [-205.0, 50.6] | -45.9 [-128.9, 37.0] | -31.3 [-95.0, 32.5] | 0 [0, 0] | 0.3 [-54.0, 54.6] | -77.5 [-187.2, 32.2] |
|  | 1-3 | -138.2 [-236.4, -40.1] | -138.2 [-236.4, -40.1] | 0 [0, 0] | 0 [0, 0] | 4.6 [-54.7, 63.8] | -142.8 [-228.7, -57.0] |
|  | 2-3 | 74.7 [-137.1, 286.5] | 137.2 [29.3, 245.1] | -62.5 [-190.0, 65.0] | 0 [0, 0] | -57.4 [-252.9, 138.1] | 132.1 [70.6, 193.6] |

#### Autonomous Switchback

| Change | Gates | Round margin | Combat | Bonus | Placement | Listed | Swapped |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **full − opening-only** | **pooled** | -443.5 [-915.3, 28.2] | -141.5 [-306.8, 23.9] | -302.1 [-621.3, 17.1] | -0.094 [-0.228, 0.040] | -354.3 [-686.1, -22.6] | -89.2 [-448.0, 269.6] |
|  | 1-2 | -1538.6 [-2432.8, -644.4] | -507.3 [-829.5, -185.1] | -1031.3 [-1621.1, -441.4] | -0.313 [-0.562, -0.063] | -1373.3 [-1923.0, -823.6] | -165.3 [-899.6, 569.1] |
|  | 1-3 | -640.3 [-1636.4, 355.8] | -202.8 [-543.7, 138.1] | -437.5 [-1116.3, 241.3] | -0.125 [-0.380, 0.130] | -556.6 [-1203.0, 89.9] | -83.8 [-817.2, 649.6] |
|  | 2-3 | 848.3 [-28.1, 1724.7] | 285.8 [-1.3, 572.9] | 562.5 [-51.4, 1176.4] | 0.156 [-0.051, 0.363] | 866.8 [189.5, 1544.2] | -18.6 [-689.1, 652.0] |
| **full − autonomous** | **pooled** | 70.1 [-454.8, 595.0] | 18.0 [-165.8, 201.8] | 52.1 [-298.8, 402.9] | -0.021 [-0.167, 0.125] | -242.4 [-654.5, 169.8] | 312.4 [-92.5, 717.4] |
|  | 1-2 | -1655.9 [-2655.6, -656.1] | -562.1 [-877.6, -246.7] | -1093.8 [-1799.3, -388.2] | -0.406 [-0.663, -0.150] | -1540.7 [-2233.3, -848.0] | -115.2 [-905.6, 675.2] |
|  | 1-3 | 403.2 [-457.6, 1264.0] | 153.2 [-129.0, 435.4] | 250.0 [-350.5, 850.5] | 0.156 [-0.070, 0.383] | -98.2 [-838.9, 642.5] | 501.4 [-291.4, 1294.2] |
|  | 2-3 | 1463.0 [589.6, 2336.3] | 463.0 [145.4, 780.5] | 1000.0 [420.8, 1579.2] | 0.188 [-0.062, 0.437] | 911.8 [377.6, 1446.0] | 551.2 [-229.6, 1332.0] |
| **opening-only − autonomous** | **pooled** | 513.6 [-81.6, 1108.9] | 159.5 [-27.6, 346.5] | 354.2 [-64.3, 772.6] | 0.073 [-0.059, 0.205] | 112.0 [-284.4, 508.4] | 401.6 [-22.9, 826.2] |
|  | 1-2 | -117.3 [-1024.2, 789.6] | -54.8 [-362.4, 252.8] | -62.5 [-683.2, 558.2] | -0.094 [-0.325, 0.137] | -167.4 [-1005.3, 670.5] | 50.1 [-673.0, 773.1] |
|  | 1-3 | 1043.5 [-136.7, 2223.7] | 356.0 [-27.8, 739.8] | 687.5 [-123.5, 1498.5] | 0.281 [0.003, 0.560] | 458.4 [-453.7, 1370.4] | 585.1 [-200.9, 1371.1] |
|  | 2-3 | 614.7 [-418.8, 1648.2] | 177.2 [-154.9, 509.3] | 437.5 [-289.0, 1164.0] | 0.031 [-0.235, 0.298] | 45.0 [-617.4, 707.3] | 569.7 [-245.6, 1385.1] |

#### Opening-only Switchback

| Change | Gates | Round margin | Combat | Bonus | Placement | Listed | Swapped |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **full − opening-only** | **pooled** | 230.2 [-295.5, 755.8] | 84.4 [-90.9, 259.7] | 145.8 [-219.1, 510.8] | 0.047 [-0.086, 0.179] | -277.6 [-695.4, 140.1] | 507.8 [106.0, 909.6] |
|  | 1-2 | -385.7 [-1603.7, 832.3] | -135.7 [-528.5, 257.1] | -250.0 [-1084.3, 584.3] | -0.078 [-0.346, 0.189] | -736.5 [-1528.0, 54.9] | 350.9 [-444.6, 1146.3] |
|  | 1-3 | 718.6 [-129.0, 1566.2] | 281.1 [-32.1, 594.2] | 437.5 [-133.9, 1008.9] | 0.188 [-0.045, 0.420] | -18.7 [-693.5, 656.0] | 737.3 [177.7, 1296.9] |
|  | 2-3 | 357.7 [-624.5, 1339.9] | 107.7 [-240.5, 456.0] | 250.0 [-404.0, 904.0] | 0.031 [-0.219, 0.282] | -77.6 [-784.6, 629.5] | 435.3 [-211.5, 1082.0] |
| **full − autonomous** | **pooled** | 557.5 [-11.8, 1126.9] | 182.5 [0.0039, 365.1] | 375.0 [-25.0, 775.0] | 0.052 [-0.054, 0.158] | 62.3 [-318.9, 443.5] | 495.2 [83.3, 907.2] |
|  | 1-2 | 41.5 [-950.6, 1033.7] | 41.5 [-289.3, 372.3] | 0.0 [-685.3, 685.3] | 0.031 [-0.113, 0.176] | -140.7 [-859.7, 578.2] | 182.3 [-537.3, 901.8] |
|  | 1-3 | 932.7 [37.4, 1828.1] | 370.2 [67.6, 672.9] | 562.5 [-51.4, 1176.4] | 0.156 [-0.051, 0.363] | -144.8 [-785.3, 495.7] | 1077.5 [316.6, 1838.5] |
|  | 2-3 | 698.3 [-135.5, 1532.2] | 135.8 [-133.2, 404.9] | 562.5 [-23.4, 1148.4] | -0.031 [-0.246, 0.183] | 472.4 [-200.6, 1145.5] | 225.9 [-322.1, 773.9] |
| **opening-only − autonomous** | **pooled** | 327.3 [-122.2, 776.8] | 98.2 [-51.5, 247.8] | 229.2 [-85.8, 544.1] | 0.005 [-0.113, 0.124] | 339.9 [72.1, 607.8] | -12.6 [-366.8, 341.7] |
|  | 1-2 | 427.2 [-662.8, 1517.3] | 177.2 [-183.4, 537.8] | 250.0 [-499.6, 999.6] | 0.109 [-0.132, 0.351] | 595.8 [-81.3, 1272.9] | -168.6 [-883.6, 546.5] |
|  | 1-3 | 214.2 [-854.7, 1283.1] | 89.2 [-276.9, 455.2] | 125.0 [-606.2, 856.2] | -0.031 [-0.282, 0.219] | -126.1 [-753.3, 501.2] | 340.3 [-374.8, 1055.3] |
|  | 2-3 | 340.6 [-569.1, 1250.4] | 28.1 [-288.8, 345.0] | 312.5 [-298.0, 923.0] | -0.063 [-0.321, 0.196] | 550.0 [-113.2, 1213.2] | -209.4 [-940.4, 521.7] |

#### Full Switchback

| Change | Gates | Round margin | Combat | Bonus | Placement | Listed | Swapped |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **full − opening-only** | **pooled** | -113.6 [-579.7, 352.5] | -9.4 [-180.1, 161.3] | -104.2 [-410.1, 201.8] | 0.021 [-0.125, 0.167] | 86.5 [-261.8, 434.7] | -200.0 [-542.4, 142.3] |
|  | 1-2 | -518.5 [-1574.2, 537.3] | -206.0 [-568.3, 156.3] | -312.5 [-1024.4, 399.4] | -0.063 [-0.351, 0.226] | -543.1 [-1202.7, 116.4] | 24.7 [-857.7, 907.1] |
|  | 1-3 | 343.2 [-762.8, 1449.2] | 155.7 [-221.3, 532.8] | 187.5 [-553.3, 928.3] | 0.125 [-0.146, 0.396] | 515.4 [-261.3, 1292.1] | -172.2 [-874.2, 529.8] |
|  | 2-3 | -165.4 [-893.5, 562.6] | 22.1 [-261.2, 305.3] | -187.5 [-649.4, 274.4] | 0.000 [-0.205, 0.205] | 287.1 [-411.9, 986.1] | -452.6 [-1120.3, 215.2] |
| **full − autonomous** | **pooled** | 378.0 [-200.8, 956.8] | 180.1 [-9.9, 370.1] | 197.9 [-201.1, 596.9] | 0.115 [-0.024, 0.253] | 369.5 [-37.3, 776.3] | 8.5 [-405.5, 422.5] |
|  | 1-2 | -184.8 [-1164.3, 794.8] | -28.5 [-344.2, 287.2] | -156.3 [-842.2, 529.7] | 0.063 [-0.211, 0.336] | 283.8 [-369.3, 936.9] | -468.5 [-1113.2, 176.1] |
|  | 1-3 | 757.1 [-212.9, 1727.2] | 319.6 [10.6, 628.7] | 437.5 [-241.3, 1116.3] | 0.156 [-0.051, 0.363] | 337.8 [-390.1, 1065.6] | 419.4 [-253.3, 1092.1] |
|  | 2-3 | 561.7 [-616.8, 1740.2] | 249.2 [-167.1, 665.5] | 312.5 [-466.9, 1091.9] | 0.125 [-0.146, 0.396] | 487.0 [-329.0, 1303.0] | 74.7 [-721.3, 870.7] |
| **opening-only − autonomous** | **pooled** | 491.6 [-49.6, 1032.7] | 189.5 [13.4, 365.5] | 302.1 [-73.5, 677.6] | 0.094 [-0.033, 0.220] | 283.0 [-86.2, 652.3] | 208.5 [-234.6, 651.6] |
|  | 1-2 | 333.7 [-622.8, 1290.2] | 177.4 [-136.0, 490.9] | 156.3 [-504.8, 817.3] | 0.125 [-0.113, 0.363] | 826.9 [130.0, 1523.9] | -493.2 [-1199.9, 213.4] |
|  | 1-3 | 413.9 [-720.1, 1547.9] | 163.9 [-187.9, 515.8] | 250.0 [-543.1, 1043.1] | 0.031 [-0.219, 0.282] | -177.7 [-909.9, 554.6] | 591.6 [-286.2, 1469.4] |
|  | 2-3 | 727.1 [-347.5, 1801.7] | 227.1 [-126.4, 580.6] | 500.0 [-232.6, 1232.6] | 0.125 [-0.095, 0.345] | 199.9 [-516.4, 916.1] | 527.3 [-242.7, 1297.2] |

### Varying entrant 2 in self-play

#### Autonomous Switchback fixed as entrant 1

| Change | Gates | Round margin | Combat | Bonus | Placement | Listed | Swapped |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **full − opening-only** | **pooled** | -241.6 [-859.6, 376.4] | -43.7 [-256.8, 169.4] | -197.9 [-610.7, 214.9] | 0.010 [-0.131, 0.152] | -40.4 [-452.1, 371.3] | -201.3 [-626.7, 224.2] |
|  | 1-2 | -1014.2 [-2134.3, 105.8] | -358.0 [-731.8, 15.8] | -656.3 [-1420.3, 107.8] | -0.219 [-0.489, 0.052] | 126.4 [-599.4, 852.3] | -1140.7 [-1858.3, -423.0] |
|  | 1-3 | 95.3 [-1038.4, 1229.1] | 95.3 [-298.2, 488.8] | 0.0 [-755.2, 755.2] | 0.094 [-0.201, 0.388] | 153.1 [-590.8, 897.1] | -57.8 [-909.0, 793.3] |
|  | 2-3 | 194.0 [-981.4, 1369.4] | 131.5 [-292.5, 555.4] | 62.5 [-703.3, 828.3] | 0.156 [-0.135, 0.447] | -400.7 [-1119.1, 317.7] | 594.7 [-169.3, 1358.7] |
| **full − autonomous** | **pooled** | 193.0 [-336.9, 722.9] | 99.2 [-80.8, 279.3] | 93.8 [-269.0, 456.5] | 0.063 [-0.072, 0.197] | 318.7 [-114.4, 751.8] | -125.7 [-511.9, 260.5] |
|  | 1-2 | 109.4 [-768.0, 986.9] | 78.2 [-216.6, 373.0] | 31.3 [-579.5, 642.0] | 0.094 [-0.186, 0.374] | 796.7 [75.0, 1518.5] | -687.3 [-1276.9, -97.7] |
|  | 1-3 | -32.8 [-838.3, 772.8] | 29.7 [-229.3, 288.8] | -62.5 [-626.6, 501.6] | -0.031 [-0.264, 0.202] | -133.6 [-797.2, 530.1] | 100.8 [-566.5, 768.1] |
|  | 2-3 | 502.3 [-585.9, 1590.5] | 189.8 [-182.8, 562.3] | 312.5 [-422.6, 1047.6] | 0.125 [-0.113, 0.363] | 292.8 [-454.9, 1040.5] | 209.5 [-512.7, 931.7] |
| **opening-only − autonomous** | **pooled** | 434.6 [-96.7, 965.9] | 143.0 [-44.8, 330.8] | 291.7 [-64.0, 647.3] | 0.052 [-0.078, 0.182] | 359.0 [-54.6, 772.6] | 75.6 [-316.3, 467.5] |
|  | 1-2 | 1123.7 [275.9, 1971.4] | 436.2 [134.7, 737.6] | 687.5 [119.7, 1255.3] | 0.313 [0.080, 0.545] | 670.3 [-41.2, 1381.8] | 453.4 [-201.8, 1108.5] |
|  | 1-3 | -128.1 [-1045.3, 789.1] | -65.6 [-402.5, 271.3] | -62.5 [-655.5, 530.5] | -0.125 [-0.363, 0.113] | -286.7 [-955.2, 381.8] | 158.6 [-618.1, 935.3] |
|  | 2-3 | 308.3 [-694.5, 1311.1] | 58.3 [-293.0, 409.5] | 250.0 [-429.2, 929.2] | -0.031 [-0.298, 0.235] | 693.5 [85.8, 1301.2] | -385.2 [-1238.6, 468.2] |

#### Opening-only Switchback fixed as entrant 1

| Change | Gates | Round margin | Combat | Bonus | Placement | Listed | Swapped |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **full − opening-only** | **pooled** | -405.9 [-940.7, 128.9] | -135.0 [-326.7, 56.7] | -270.8 [-626.1, 84.4] | -0.078 [-0.222, 0.066] | 16.5 [-305.9, 338.9] | -422.4 [-826.3, -18.5] |
|  | 1-2 | -920.7 [-2013.4, 172.0] | -358.2 [-724.4, 8.1] | -562.5 [-1300.5, 175.5] | -0.234 [-0.481, 0.012] | -104.7 [-786.2, 576.8] | -816.0 [-1553.4, -78.6] |
|  | 1-3 | -104.4 [-1157.2, 948.4] | 20.6 [-326.0, 367.2] | -125.0 [-856.2, 606.2] | 0.031 [-0.202, 0.264] | 204.7 [-564.6, 974.1] | -309.2 [-1120.8, 502.4] |
|  | 2-3 | -192.5 [-1100.7, 715.7] | -67.5 [-391.6, 256.6] | -125.0 [-730.7, 480.7] | -0.031 [-0.264, 0.202] | -50.6 [-803.0, 701.8] | -141.9 [-776.9, 493.0] |
| **full − autonomous** | **pooled** | 215.0 [-342.6, 772.7] | 69.2 [-116.4, 254.8] | 145.8 [-234.1, 525.8] | 0.042 [-0.097, 0.181] | 147.6 [-189.8, 485.0] | 67.4 [-396.4, 531.2] |
|  | 1-2 | -341.5 [-1267.8, 584.8] | -154.0 [-480.2, 172.2] | -187.5 [-804.8, 429.8] | -0.125 [-0.345, 0.095] | -197.5 [-873.8, 478.8] | -144.0 [-905.1, 617.1] |
|  | 1-3 | 596.8 [-464.2, 1657.8] | 221.8 [-110.3, 553.9] | 375.0 [-367.6, 1117.6] | 0.219 [-0.036, 0.473] | 502.5 [-311.1, 1316.0] | 94.3 [-618.1, 806.8] |
|  | 2-3 | 389.9 [-629.0, 1408.7] | 139.9 [-215.7, 495.4] | 250.0 [-429.2, 929.2] | 0.031 [-0.235, 0.298] | 137.9 [-492.3, 768.1] | 252.0 [-477.9, 981.9] |
| **opening-only − autonomous** | **pooled** | 620.9 [-90.2, 1332.0] | 204.2 [-37.9, 446.4] | 416.7 [-63.1, 896.4] | 0.120 [-0.027, 0.266] | 131.1 [-255.6, 517.8] | 489.8 [-35.8, 1015.4] |
|  | 1-2 | 579.1 [-523.5, 1681.8] | 204.1 [-167.7, 576.0] | 375.0 [-367.6, 1117.6] | 0.109 [-0.123, 0.342] | -92.9 [-778.1, 592.4] | 672.0 [-103.9, 1447.9] |
|  | 1-3 | 701.2 [-432.1, 1834.5] | 201.2 [-197.4, 599.9] | 500.0 [-255.2, 1255.2] | 0.188 [-0.079, 0.454] | 297.7 [-477.8, 1073.2] | 403.5 [-311.0, 1118.0] |
|  | 2-3 | 582.4 [-497.9, 1662.7] | 207.4 [-152.5, 567.3] | 375.0 [-367.6, 1117.6] | 0.063 [-0.196, 0.321] | 188.5 [-607.8, 984.7] | 393.9 [-376.6, 1164.4] |

#### Full Switchback fixed as entrant 1

| Change | Gates | Round margin | Combat | Bonus | Placement | Listed | Swapped |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **full − opening-only** | **pooled** | -62.1 [-565.8, 441.5] | -41.3 [-222.1, 139.6] | -20.8 [-357.9, 316.2] | -0.052 [-0.202, 0.098] | -347.6 [-691.1, -4.0] | 285.5 [-69.7, 640.6] |
|  | 1-2 | -787.9 [-1782.3, 206.4] | -287.9 [-594.8, 18.9] | -500.0 [-1209.4, 209.4] | -0.250 [-0.455, -0.045] | -298.1 [-1027.8, 431.7] | -489.8 [-1184.8, 205.1] |
|  | 1-3 | 270.9 [-728.9, 1270.8] | 145.9 [-217.9, 509.8] | 125.0 [-533.8, 783.8] | 0.094 [-0.155, 0.342] | -329.4 [-964.8, 306.0] | 600.3 [-112.0, 1312.7] |
|  | 2-3 | 330.6 [-702.2, 1363.5] | 18.1 [-342.0, 378.3] | 312.5 [-375.5, 1000.5] | 0.000 [-0.259, 0.259] | -415.3 [-1179.5, 348.9] | 745.9 [197.4, 1294.5] |
| **full − autonomous** | **pooled** | -114.9 [-618.7, 388.8] | -62.9 [-239.2, 113.5] | -52.1 [-392.2, 288.0] | -0.073 [-0.218, 0.073] | -293.2 [-777.9, 191.4] | 178.3 [-102.1, 458.7] |
|  | 1-2 | -1361.7 [-2293.0, -430.3] | -455.4 [-762.7, -148.1] | -906.3 [-1549.6, -262.9] | -0.375 [-0.630, -0.120] | -1027.7 [-1764.0, -291.4] | -334.0 [-980.0, 312.1] |
|  | 1-3 | -386.7 [-1381.3, 607.8] | -136.7 [-497.3, 223.9] | -250.0 [-904.0, 404.0] | -0.031 [-0.282, 0.219] | -569.5 [-1322.1, 183.1] | 182.8 [-587.4, 953.0] |
|  | 2-3 | 1403.6 [495.7, 2311.4] | 403.6 [82.7, 724.5] | 1000.0 [392.5, 1607.5] | 0.188 [-0.062, 0.437] | 717.6 [-60.7, 1495.8] | 686.0 [216.8, 1155.2] |
| **opening-only − autonomous** | **pooled** | -52.8 [-712.7, 607.1] | -21.6 [-266.8, 223.7] | -31.3 [-454.6, 392.1] | -0.021 [-0.216, 0.174] | 54.4 [-401.0, 509.7] | -107.2 [-544.7, 330.3] |
|  | 1-2 | -573.7 [-1750.7, 603.2] | -167.5 [-564.5, 229.5] | -406.3 [-1203.9, 391.4] | -0.125 [-0.363, 0.113] | -729.6 [-1468.9, 9.7] | 155.9 [-680.5, 992.2] |
|  | 1-3 | -657.7 [-1621.8, 306.5] | -282.7 [-659.8, 94.5] | -375.0 [-994.4, 244.4] | -0.125 [-0.411, 0.161] | -240.1 [-972.5, 492.3] | -417.5 [-1080.2, 245.1] |
|  | 2-3 | 1072.9 [96.3, 2049.6] | 385.4 [37.4, 733.5] | 687.5 [37.1, 1337.9] | 0.188 [-0.094, 0.469] | 1132.9 [368.1, 1897.6] | -59.9 [-715.0, 595.2] |

### Three Switchback measurements

**Hostile credit per 100 active armed-unit ticks** can be measured from
the segment records. Every Switchback unit carries beams. The engine
counts one controller execution per active unit per tick, including
protection and any play after firing closes. Waiting, stunned and
disabled units contribute none. For each seed and variant I divided
100 times the sum of gross hostile credit `H` by the sum of Switchback
controller calls across its six segments against the given opponent.
The tables give the mean of those 32 rates and paired changes, with
95% intervals. Longer games have more weight within a seed. Each
seed still has equal weight. The first table varies entrant 1.

| Opponent | Autonomous | Opening-only | Full | Full − opening-only | Full − autonomous | Opening-only − autonomous |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Full Hunter | 13.57 [12.48, 14.66] | 11.89 [10.75, 13.03] | 15.16 [14.76, 15.57] | 3.28 [2.18, 4.37] | 1.60 [0.60, 2.59] | -1.68 [-2.89, -0.47] |
| Autonomous Hunter | 10.85 [10.64, 11.07] | 10.12 [9.82, 10.41] | 11.01 [10.85, 11.17] | 0.89 [0.56, 1.23] | 0.16 [-0.09, 0.42] | -0.73 [-1.09, -0.38] |
| Wanderer | 9.35 [9.06, 9.64] | 9.07 [8.57, 9.57] | 11.27 [10.73, 11.80] | 2.20 [1.50, 2.89] | 1.92 [1.33, 2.51] | -0.28 [-0.77, 0.22] |
| Autonomous Switchback | 18.85 [18.28, 19.42] | 18.84 [18.21, 19.47] | 18.62 [18.05, 19.20] | -0.21 [-1.05, 0.62] | -0.23 [-0.98, 0.53] | -0.01 [-0.84, 0.82] |
| Opening-only Switchback | 17.31 [16.58, 18.05] | 15.51 [14.69, 16.33] | 18.51 [17.67, 19.35] | 3.00 [2.17, 3.83] | 1.19 [0.45, 1.93] | -1.80 [-2.61, -1.00] |
| Full Switchback | 18.39 [17.79, 18.98] | 19.28 [18.66, 19.89] | 20.28 [19.63, 20.93] | 1.01 [0.05, 1.96] | 1.89 [0.96, 2.83] | 0.89 [0.0029, 1.77] |

Varying entrant 2 in self-play gives the following rates.

| Opponent | Autonomous | Opening-only | Full | Full − opening-only | Full − autonomous | Opening-only − autonomous |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Autonomous Switchback | 18.83 [18.23, 19.43] | 18.77 [18.19, 19.34] | 19.86 [19.34, 20.39] | 1.10 [0.22, 1.97] | 1.03 [0.30, 1.76] | -0.06 [-0.85, 0.73] |
| Opening-only Switchback | 17.85 [17.25, 18.46] | 16.17 [15.53, 16.80] | 19.06 [18.26, 19.85] | 2.89 [2.03, 3.75] | 1.20 [0.37, 2.03] | -1.69 [-2.60, -0.78] |
| Full Switchback | 18.54 [17.82, 19.25] | 17.97 [17.16, 18.79] | 19.64 [18.85, 20.43] | 1.66 [0.52, 2.81] | 1.10 [0.03, 2.17] | -0.56 [-1.84, 0.72] |

Against full Hunter, adaptive orders raised the rate by 3.28
[2.18, 4.37]. Against Wanderer it rose even as combat margin fell.
The rate alone cannot tell us whether the team concentrated fire,
took more damage, or spent fewer ticks searching.

**Concentrated fire within 20 ticks** was not measured. The matrix
records beam totals. To identify shared engagements I would need
post-match shot ticks, friendly shooter slots and a stable intended
enemy per shot, including misses, with a convention for blind shots.
Count a target window once when two distinct shooters engage it.
Counting only successful hits would measure something different.

**Runners entering a fight without one volley** was not measured.
That needs a common engagement-start event across all three variants
and per-Runner energy after movement, before firing, on that tick.
Compare it with 16 energy for both B1s. A possible start is the first
clear in-range opportunity after 20 ticks without one. Orders alone
would omit autonomous attacks and requests alone would miss a Runner
too depleted to shoot. Neither diagnostic needs new live information.

### Run accounting

Ten workers completed all 3,456 segments and 3,026,248 ticks in
202.044 wall seconds. No failures, interruptions, Switchback controller
faults or refused Switchback orders. The three output files passed
their recorded checksums. The run digest is
`1ee6c216fca934bb28ab7795082f3ab011341bf4945b33a9922697edccfcfbef`.

Through this run the local ledger has five starts, six progress records
and five completions, covering 4,536 segments and 3,969,871 ticks.
All five runs were entered by the harness.

## Integration with Longwatch · 2026-12-29

The joint build registers Switchback in `krobots-sim/src/council.rs`,
preserving the two groups of Lookouts and Runners and the final reserve
Runner. The [combined totals](../docs/eval/totals.md) include this team's
five runs once. After the joint freeze they played their
[first development rounds](../docs/eval/2026-12-29-first-meeting.md).
