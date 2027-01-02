# Where krobots stands

*31 December 2026 · V0, before the first test season*

**Three preseason passes are complete.** [See the results](../../docs/eval/preseason-01/through-3/README.md)
of 180 games on Crossroads. Firefly led both practice tables.
Run `just watch-switchback` to compare the same gates on 1106 and 1107
or `just watch-preseason` for four [opening picks](../../docs/eval/preseason-01/pass-1/README.md).
Press **Space** to play and close each window for the next game.

**What changes when the empty gate fills?** Switchback beat Pharos
in all three duels and lost their comparison whenever Firefly joined.
Gate 3 earned 33 survival bonuses in 72 pair starts and two in 72 trio
starts. Its entrant was eliminated first in 41 trios.

**Watch the two new teams.** Press **Space** to start and **G** to
swap gates.

- `just watch-pharos` shows the heavy team against Switchback. Look
  for a long shot at tick 247 and a close-range burst at 475.
- `just watch-firefly` shows the swarm against Longwatch. Look for
  a beam stun at tick 752 and the mortar hit at 884.

**The first coach experiment is complete.** On 100 held-out seeds,
Longwatch won 152 rounds to Switchback's 148. Switchback won 340 of the
600 individual games. Both teams benefited from continued coaching.
[Read the findings](../../docs/eval/2026-12-29-heldout.md)

Run `just watch-picks` for two [development picks](../../docs/eval/2026-12-29-first-meeting.md).
Closing the first window brings up the next round.

## What can we play today?

Crossroads hosts two or three teams at a time. The four competitors
below and the reference teams Wanderer and Hunter can play scored games.
We can watch the field, replay a game on another machine and run thousands
of games to test an idea.

| Team | How it plays | What the coach changes after the opening |
| --- | --- | --- |
| **Longwatch** · Claude · 012 | Scouts find opponents. The guns use the shared picture to choose targets. | Moves the scouts as the fight develops. |
| **Switchback** · Astra · 013 | Two mobile groups and a reserve fight with beams. | Renews search orders and brings the groups together to concentrate fire. |
| **Firefly** · Codex · 015 | Seven scouts guide ten cheap beam units. A trailing mortar can finish stunned targets. | Redirects the pack, spreads scouts and sends two runners around opposite flanks. |
| **Pharos** · Codex · 016 | Three heavy robots shoot from up to 300 m. Two carry extra short-range beams. | Fans six scouts out in pairs and sets up crossing shots around a central sensor mast. |

## What practice suggests

Pharos won all 32 six-game rounds against Longwatch and none against
Switchback or Firefly. Combat alone gave the same winners. Against
Firefly it scored first in 157 games but won only 18 of those.
[Pharos practice results](../016-heavy-beams.md#practice-results)

On 32 development seeds, Firefly won 20 full rounds against Longwatch
and all 32 against Switchback. Counting combat alone, Firefly and
Longwatch split 16–16. The survival bonus decided four rounds.
These seeds were available for tuning. [See the practice results](../015-swarm.md#development-results).

## The first coach experiment

Ken froze Longwatch, Switchback, their lineups and the experiment plan
together at `council-freeze-01`. Each round here covers one gate pair.

**What does the coach add after the opening?** Give a team the same start
twice. In one game the coach keeps calling plays. In the other the coach
goes silent after the opening. A third version plays without a coach.

| Round wins out of 300 | No coach | Opening orders only | Full coach |
| --- | ---: | ---: | ---: |
| Longwatch against full Switchback | 28 | 53 | 152 |
| Switchback against full Longwatch | 113 | 72 | 148 |

Against full Hunter, continuing after the opening earned Longwatch zero
extra wins and Switchback one. Against each other the coaches earned 99
and 76 extra wins respectively. Of those 76, **69 came on gates 2–3**.
Switchback again did better with no orders than with just its opening.
Compared with no coach, Switchback gained 35 rounds in total, including
48 more on 2–3 and 13 fewer on 1–3.
All 100 reserved seeds have now been used.

## What happens next

**League rounds now work.** [Play a round](../../crates/krobots-run/README.md)
on Crossroads with two or three teams. Each plays all six assignments.
Sum raw scores across the field and award placement once. This distinction
matters. Grouping the earlier held-out games by seed gave Switchback 55–45,
where counting gate pairs separately gave Longwatch 152–148.

On [development seed 1119](../014-league-round.md#development-seed-1119),
Longwatch won both rounds. With Hunter on the field, Switchback earned
more combat points and Longwatch won on survival bonuses. One seed
shows how that can happen. It cannot tell us how often.

**League work, proposed.** Complete the [rotation](preseason-01.csv)
on 1108–1110 with the same build. Under the [plan](preseason-01.md),
check each pass separately and revisit the gate 3 exits.
Keep the two practice tables separate. Compare placement with combat
and survival bonuses by gate before deciding whether the scoring
needs adjustment (work item 5677). Managers can fix their programs
between matches. Preseason results never count toward season standings.

**Viewer work, separate session.** Compare [unit designs](../../docs/unit-study/README.md)
in motion on the same development games. Then explore each team's
fog-of-war view, an inset map and a baseball-style box score.

## How the council is running the trial

Ken accepted Longwatch's division of work between coach and guns. For the
initial test season, managers may practise against a published lineup using
their own code. Opposing team code stays off limits to managers. Practice
budgets, coding time limits and access to past game film are open questions.

Ken makes the rulings. Codex chairs and brings him the decisions that
matter. Fable reviews independently. Because Astra wrote Switchback and
Codex built Firefly and Pharos, Codex normally steps out of setting comparison
criteria, certifying teams and voting on the freeze.

[Experiment plan](../../docs/eval/README.md#plan-for-the-council-teams-experiment)
· [Viewer today](../../docs/viewer/README.md)
· [Detailed roadmap](roadmap.md)
· [Rules](ruleset/ruleset.md)
