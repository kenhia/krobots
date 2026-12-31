# 016 · Pharos

[Ken] 2026-12-30, work item 5713, proposal 5714.

> Agreed. Ship sprint 015 and let's see what the designers come up with for the heavy beam team. Give them the same freedom.

## The bet

Fable proposed three lighthouses and five gulls. I had considered
five medium shooters, each with a single B3. I chose Fable's bolder
lineup. Two Lamps carry two B3s each. One Keeper trades a B3 for an
all-round sensor. Five fixed scouts have to spot beyond the Keeper's
220 m reach for the guns to use their full 300 m range.

Try a crescent that withdraws under pressure. Keep shooting as it
withdraws. The fastest pursuers can catch a Lamp and a mortar can
reach it from outside beam range. Use public mechanics and observations
only. Leave the other teams and the league rules alone.

## Four attempts on the same four seeds

We tried every gate assignment on Crossroads, seeds 1101–1104, with
both coaches active. Each cell below counts individual games won by
Pharos out of 24. The same seeds helped us choose the team.

| Build | What changed | Longwatch | Switchback | Firefly |
| --- | --- | ---: | ---: | ---: |
| v1 · `a3efc0352928` | Two twin B3 Lamps, mast Keeper, five scouts | 17 | 4 | 0 |
| v2 · `aea4005aa979` | Longer retreat, check small targets again between shots | 12 | 0 | 0 |
| v3 · `c8c3af134049` | Two smaller Keepers, six B3s in total, three scouts | 12 | 0 | 0 |
| v4 · `7070e222c58e` | Three heavy chassis again, short-range batteries and six scouts | 17 | 2 | 2 |

Fable's first review caught both Lamps sweeping the same way, a scout
on the central firing line, a fixed 8 m blocking radius for stunned
contacts and a narrow allowance for friendly turns. We changed those
choices. The gunner still restarts its estimate of stun grace after a
gap in sightings. It cannot know whether a reboot and a new stun took
place out of sight.

In v4 a Lamp trades its second B3 for three B1s. Each Lamp saves 20
credits, enough between them for another scout. We kept v4 for the
contrast between the long opening shot and the close burst. The original
and final lineups each won 21 of 72 games. All four versions lost every
six-game round against Switchback and Firefly on these seeds. The changes
didn't establish a stronger team.

## Watch both ranges

Run `just watch-pharos`. Press Space to start and G to swap the gates.
On 1101 with Pharos at gate 1 and Switchback at gate 2, one Lamp hits
at 297.8 m on tick 247. At tick 475 the other lands all three short
beams at 56.7 m. Switchback wins 1855 to 948. The
[team guide](../crates/krobots-teams/src/internal/pharos/README.md)
describes the orders and how the pilots choose a shot.

## Practice results

Pharos v4 was entrant 1, each opponent entrant 2. The
[32-seed evaluator report](../docs/eval/016-pharos-dev32.md) counts
both assignments on one gate pair as a round. For league scoring we
checked that all six ordered gate assignments were present for every
seed and pairing, then summed exact raw scores across all six before
comparing. See [combat, bonus and total by seed](../docs/eval/016-pharos-rounds.csv).

| Opponent | Games won / 192 | Gate pairs won / 96 | League rounds won / 32 | Pharos scored first | Wins from those starts |
| --- | ---: | ---: | ---: | ---: | ---: |
| Longwatch | 162 | 86 | 32 | 148 | 120 |
| Switchback | 13 | 6 | 0 | 55 | 5 |
| Firefly | 25 | 14 | 0 | 157 | 18 |

First means strictly earlier hostile credit. Simultaneous first hits
don't count. Firefly often recovered from conceding the first points.
**Removing survival bonuses changed none of the 96 round winners.**
This is a useful reason to track who gets the first armed disable as
well as the first hit in preseason.

### Coaching

We reused seeds 1101–1108, varying Pharos alone. All 144 matched
openings had identical tick-zero orders and draws.

| Opponent | League rounds won without coaching | Opening only | Full coach |
| --- | ---: | ---: | ---: |
| Longwatch | 2/8 | 5/8 | 8/8 |
| Switchback | 0/8 | 0/8 | 0/8 |
| Firefly | 0/8 | 0/8 | 0/8 |

There is more in the [coaching report](../docs/eval/016-pharos-coach.md)
than in the wins. Against Firefly the mean two-game margin improved by
715 points with continued coaching over opening only. It still left
Pharos behind. Custom pilots fall back to local decisions after one
coach period. Scouts keep their standing orders. This comparison cannot
separate the effects of scout placement and gun direction.

### Three teams

In [one round on 1101](../docs/eval/016-pharos-three.txt), Firefly
placed first with 9734.948 raw points, Pharos second with 6398.188 and
Switchback third with 3390.093. Pharos and Switchback earned almost
identical combat scores, 3398.188 and 3390.093. Pharos took three
survival bonuses. A full schedule would show how often a third team
changes that matchup.

```sh
cargo run --release -p krobots-run -- round --seed 1101 --team 1:pharos@Pharos --team 2:switchback@Switchback --team 3:firefly@Firefly --jobs 3
```

### Checks and limits

- The [evaluator](../crates/krobots-eval/README.md) used
  `--first pharos@Pharos --second longwatch@Longwatch --second switchback@Switchback --second firefly@Firefly`,
  `eval/seeds/dev-32.txt`, all gate pairs and ten workers. Use `--take 4`
  for the design comparisons, all 32 for the full report and `--take 8`
  with `--first pharos:opening-only@Pharos --first pharos:autonomous@Pharos`
  added for the coaching comparison.
- The first binary had been built before the commit and correctly
  reported a dirty build. We rebuilt v1 from its clean commit and
  compared all 72 segment records. Every record matched. The 72 v4
  design games also matched their counterparts in the larger run.
  [Ledger totals](../docs/eval/totals.md) include those repetitions,
  the overlapping coaching games and the separately imported three-team
  round. Eight runs, 1374 games, 1,461,465 ticks and zero program failures.
- The 576 full-coach games had zero Pharos beam fouls and 29 Pharos
  hits invalidated by stun grace. The cause of those hits is open.
  All three games that ran to the limit had scored by tick 345.
- Fable independently reviewed the code and results and found Pharos
  useful for practice. Tests cover the lineup, registration, scout
  spacing, retreat orders, long and short shots, a crossing scout,
  stun observation gaps and replay under reordering.
- All seeds were available for development. One field, fixed entrant
  IDs, repeated games and four tuning seeds limit what we can infer.
  No new freeze, held-out evaluation, formal preseason or rule change.
