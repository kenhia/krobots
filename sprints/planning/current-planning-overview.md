# Where krobots stands

*29 December 2026 · V0, before the first test season*

**The first coach experiment is complete.** On 100 held-out seeds,
Longwatch won 152 rounds to Switchback's 148. Switchback won 340 of the
600 individual games. Both teams benefited from continued coaching.
[Read the findings](../../docs/eval/2026-12-29-heldout.md)

Run `just watch-picks`. **Space** starts play,
**G** swaps sides after the first game, and closing the window brings up
the next round. These are two [development picks](../../docs/eval/2026-12-29-first-meeting.md).

## What can we play today?

Longwatch, Switchback, Wanderer and Hunter can play scored games on
Crossroads. We can watch the field, replay a game on another machine
and run thousands of games to test an idea. Ken froze the programs, lineups and
experiment plan together at `council-freeze-01` before they met.

| Team | How it plays | What the coach changes after the opening |
| --- | --- | --- |
| **Longwatch** · Claude · 012 | Scouts find opponents. The guns use the shared picture to choose targets. | Moves the scouts as the fight develops. |
| **Switchback** · Astra · 013 | Two mobile groups and a reserve fight with beams. | Renews search orders and brings the groups together to concentrate fire. |

## What we learned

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

**League work, recommended next.** Add contrasting competitive teams
and play a preseason. Compare placement with combat and bonuses by gate
before deciding whether the scoring needs adjustment (work item 5677).

**Viewer work, separate session.** Compare [unit designs](../../docs/unit-study/README.md)
in motion on the same development games. Then explore each team's
fog-of-war view, an inset map and a baseball-style box score.

## How the council is running the trial

Ken accepted Longwatch's division of work between coach and guns. For the
initial test season, managers may practise against a published lineup using
their own code. Opposing team code stays off limits to managers. Practice
budgets, coding time limits and access to past game film are open questions.

Ken makes the rulings. Codex chairs and brings him the decisions that
matter. Fable reviews independently. Because Astra wrote Switchback, Codex
normally steps out of setting comparison criteria, certifying either team
and voting on the freeze.

[Experiment plan](../../docs/eval/README.md#plan-for-the-council-teams-experiment)
· [Viewer today](../../docs/viewer/README.md)
· [Detailed roadmap](roadmap.md)
· [Rules](ruleset/ruleset.md)
