# Where krobots stands

*29 December 2026 · V0, before the first test season*

**Both teams are built and reviewed. Their first matchup is still ahead.**
Before we invite managers into a league, we want to see whether different
strategies can compete and whether a spectator can tell why a team won.

## What can we play today?

On `main` (sprints 001–011), Wanderer and Hunter can play a scored game
on Crossroads. We can watch the whole field, replay the game on another
machine and run thousands of games to test an idea. The local integration
branch now includes both new teams. Neither has played the other.

| Team | How it plays | What the coach changes after the opening |
| --- | --- | --- |
| **Longwatch** · Claude · 012 | Scouts find opponents. The guns use the shared picture to choose targets. | Moves the scouts as the fight develops. |
| **Switchback** · Astra · 013 | Two mobile groups and a reserve fight with beams. | Renews search orders and brings the groups together to concentrate fire. |

## Why the first matchup matters

**What does the coach add after the opening?** Give a team the same start
twice. In one game the coach keeps calling plays. In the other the coach
goes silent after the opening. A third version plays without a coach.

In development, [Longwatch](../../docs/eval/2026-12-28-longwatch.md) gained
**1,146 points** of average margin against Hunter but **zero extra wins**.
Both versions won all 96 rounds, each played from both starting positions.
[Switchback](../013-switchback.md#headline-development-matrix--keep-version-2)
went from **95 wins to 96**. Its average gain was 125 points overall and
just 38 on the 24 development seeds it hadn't used for tuning. Hunter
leaves little room to improve.

## What happens next

1. **Complete · A combined build.** The runner, viewer and evaluator share
   both lineups and the nine reference rosters. Fable found no blocker.
   The full `just check` gate passed on Windows, including the four pinned
   games that check whether the simulator reproduces known results.
2. **Next · The coach experiment.** With Ken's approval, freeze both programs,
   lineups, opponents and comparisons together. Test each team against the
   other full team and Hunter from both sides of every gate pair. Report
   wins, combat and the survivor bonus separately. The 100 reserved seeds
   remain unused and require a separate go-ahead.
3. **Make the games easy to follow.** Review the [unit designs](../../docs/unit-study/README.md)
   with Ken, then add each team's fog-of-war view, an inset map and a
   baseball-style box score that explains the result.
4. **Try a season.** Build the league round runner, field more styles of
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
