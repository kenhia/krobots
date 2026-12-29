# Where krobots stands

*29 December 2026 · V0, before the first test season*

**Longwatch and Switchback have played their first 96 development rounds.**
Longwatch won 52, Switchback 44. Switchback won more individual games and
won its rounds by wider margins. Both teams benefited from continued coaching.

Run `just watch-picks` on the integration branch. **Space** starts play,
**G** swaps sides after the first game, and closing the window brings up
the next round. [Viewing guide and results](../../docs/eval/2026-12-29-first-meeting.md)

## What can we play today?

On `main` (sprints 001–011), Wanderer and Hunter can play a scored game
on Crossroads. We can watch the whole field, replay the game on another
machine and run thousands of games to test an idea. The local integration
branch includes both new teams. Ken froze the programs, lineups and
experiment plan together at `council-freeze-01` before they met.

| Team | How it plays | What the coach changes after the opening |
| --- | --- | --- |
| **Longwatch** · Claude · 012 | Scouts find opponents. The guns use the shared picture to choose targets. | Moves the scouts as the fight develops. |
| **Switchback** · Astra · 013 | Two mobile groups and a reserve fight with beams. | Renews search orders and brings the groups together to concentrate fire. |

## What we learned

**What does the coach add after the opening?** Give a team the same start
twice. In one game the coach keeps calling plays. In the other the coach
goes silent after the opening. A third version plays without a coach.

| Wins out of 96 | No coach | Opening orders only | Full coach |
| --- | ---: | ---: | ---: |
| Longwatch against full Switchback | 14 | 20 | 52 |
| Switchback against full Longwatch | 30 | 21 | 44 |

Hunter left almost no room to improve. Continuing after the opening earned
Longwatch zero extra wins against Hunter and Switchback one. Against each
other the coaches earned 32 and 23 extra wins respectively. One puzzle
is why Switchback did better without orders than with just its opening.

## What happens next

1. **Review the games together.** Compare the same teams from opposite
   sides and see what the viewer makes easy or hard to follow. The 100
   reserved seeds remain unused and require a separate go-ahead.
2. **Make the games easy to follow.** Review the [unit designs](../../docs/unit-study/README.md)
   with Ken, then add each team's fog-of-war view, an inset map and a
   baseball-style box score that explains the result.
3. **Try a season.** Build the league round runner, field more styles of
   team and use preseason games to see whether scoring rewards good play
   across starting positions.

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
