# 015 · Firefly

[Ken] 2026-12-30, on the proposed four-team field of Longwatch,
Switchback, a swarm and a heavy beam team (work item 5704, proposal 5705).

> Agreed. Let's go with those four teams and start building the Swarm. Give the designers room to surprise us.

## The bet

Can many inexpensive beams earn stuns and one mortar convert them
to disables? Fable pitched a swarm with a dedicated finishing mortar.
Codex kept the mortar and chose seven fixed scouts, ten cheap beam
units and two fast runners with their own sensors. Each scout can
keep away or close in under orders. The cheap shooters need the shared
picture to shoot beyond their own proximity range. Firefly is a new
team. The reference Swarm roster stays available.

Use only public observations and the team API. Keep the original
competition and its frozen evidence untouched. Evaluate on development
seeds with the existing harness and count any other games in the ledger.

## How it plays

[Firefly](../crates/krobots-teams/src/internal/firefly/README.md)
fields 20 robots for 998 credits. Its ten cheapest guns can see only
40 m on their own and shoot 150 m. The coach spreads the scouts,
directs the main group and sends the runners around opposite sides of
a contact. The pilots decide when to cross, shoot or dodge. The mortar
trails the beams and tries to land a hit after stun grace expires.

Run `just watch-firefly` and press Space. On seed 1101, gates 1–2,
Longwatch's unit at roster index 7 is stunned at tick 752. Firefly
launches at 844 and hits at 884. G swaps gates. A runner test checks
that a beam stun precedes a valid follow-up lob's launch against that
same target. It demonstrates a possible combination. Splash can hit
a second target, so the hit alone cannot establish the pilot's intent.

## What changed after the first games

We tried seeds 1101–1104 with full coaches. Version 1 (`eb5f51dd43eb`)
won all four rounds against Switchback and lost all four to Longwatch.
Longwatch got first credit in 20 of their 24 games. The mortar spent
much of its recharge on movement. Version 2 (`08448ff68d6f`) slows it
down to bank energy for a shot. Beam units weave for 40 ticks after
a distant firing flash, with different units turning at different times.

Fable's first code review raised two prediction gaps. The mortar now
restarts its estimate of a stun after losing sight of the target, and
pilots allow for limited movement energy when predicting where they
will fire from. The replay record includes the observation interval.

On those same four seeds v2 won two rounds against Longwatch and four
against Switchback. Across both opponents the mortar launched 226 times,
up from 117. Friendly lob hits rose from zero to two. Several things
changed together. We kept v2 for development. We cannot say which
change helped or whether the gain will persist.

## Development results

On Crossroads, Firefly was entrant 1 and its opponent entrant 2.
Both had full coaching. Each seed gave all six assignments. For a
league round we summed each entrant's exact raw scores across the six
and compared once. The [evaluator report](../docs/eval/015-firefly-dev32.md)
also shows the shorter two-game comparison for each gate pair.

| Opponent | Games won out of 192 | Gate pairs won out of 96 | League rounds won out of 32 | Leads on combat alone |
| --- | ---: | ---: | ---: | ---: |
| Longwatch | 120 | 53 | 20 | 16 |
| Switchback | 161 | 92 | 32 | 32 |

The [scores by seed](../docs/eval/015-firefly-rounds.csv) separate
combat and survival. On seeds 1106, 1107, 1115 and 1127, Longwatch
led on combat and Firefly took the round on bonuses. Firefly won 19–13
on gates 1–2, lost 9–23 on 1–3 and won 25–7 on 2–3 against Longwatch.
Those differences are worth tracking in preseason. Firefly still drew
34 beam fouls and recorded 23 friendly lob hits across the 384 games.

### Does the coach matter?

On the first eight seeds we varied only Firefly's coach. The
[coaching report](../docs/eval/015-firefly-coach.md) checks that all
96 matched openings had identical initial orders and draws.

| Full opponent | Firefly wins without a coach | Opening only | Full coach |
| --- | ---: | ---: | ---: |
| Longwatch | 0/8 | 0/8 | 6/8 |
| Switchback | 4/8 | 5/8 | 8/8 |

The custom pilots fall back to local decisions after one coach period
without new orders. Fixed scouts keep their standing orders. This
comparison measures the combined effect of continued direction. It
doesn't isolate what the runners, scouts or main group contributed.

### All three on one field

In [one three-team round](../docs/eval/015-firefly-three.txt) Firefly
earned 8511.338 raw points, Longwatch 7400.188 and Switchback 3506.300.
Firefly and Longwatch each earned three survival bonuses.

```sh
cargo run --release -p krobots-run -- round --seed 1101 --team 1:firefly@Firefly --team 2:longwatch@Longwatch --team 3:switchback@Switchback --jobs 3
```

### Checks and limits

The four [evaluation](../crates/krobots-eval/README.md) matrices used
`eval/seeds/dev-32.txt`, all gates, eight workers, `--first firefly@Firefly`
and `--second longwatch@Longwatch --second switchback@Switchback`. The first two
used `--take 4` on their respective builds. The third used all 32 seeds
on v2. The fourth used `--take 8` on v2 and added
`--first firefly:opening-only@Firefly --first firefly:autonomous@Firefly`.
We imported the three-team round separately. The [ledger totals](../docs/eval/totals.md)
count 774 games, 778,833 ticks and zero failed programs for Firefly's
development. Several runs deliberately repeat the same games.

Fable independently reviewed v2 and the results, including the four
bonus reversals. We checked that only other teams receive firing
reveals and that they arrive on the following tick. The equal hostile
scores in the first three-team assignment came from different hit,
stun, finish and cumulative credits. Tests cover lineup legality,
registration, stun observation gaps, orders, firing and identical scores
and state hashes under reordering. `just check` passed.

These are practice games on one field with fixed entrant IDs. The 32
seeds include the four used to develop v2. Fable recommended fresh seeds
before making a claim. Team certification, a freeze, new held-out
evaluation and the first preseason are still ahead. Heavy beams is next.
