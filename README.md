# krobots

A team robot arena, written in Rust. Teams spend a budget on a roster of
robots, a sideline coach directs them, and they play laser tag on a field they
have to scout. Two to five teams share a field.

It descends from [CROBOTS](https://github.com/tpoindex/crobots) (Tom
Poindexter, 1985), where each player wrote one robot in a C-like language and
the robots fought in an arena. krobots is a new game, not a port, and shares
no code with it. What is different:

- **Teams, not single robots**, and more than two teams at once.
- **Budgets.** Every team spends the same amount; many light units and a few
  heavy ones should both be reasonable.
- **Laser tag.** Units are stunned and disabled, never destroyed.
- **Fog of war.** A team knows only what its own units have sensed.
- **Teams are meant to be optimized**, not hand-coded, and played in a league.

It is a sibling of [ksim](https://github.com/kenhia/ksim) and shares its stack
and look.

## Status

Building. The rules are drafted and a headless simulator plays whole
scored segments: deployment, movement, sensing and the team picture, beams
and lobs, units that are stunned, reboot and are disabled, scoring and
segment end. Coaches direct their teams, and a window watches a segment
live.

- [The teams](crates/krobots-teams/README.md) include the reference teams
  Wanderer and Hunter and the council competitors Longwatch, Switchback,
  [Firefly](crates/krobots-teams/src/internal/firefly/README.md)
  and [Pharos](crates/krobots-teams/src/internal/pharos/README.md).
  Run `just watch-picks` for [Longwatch against Switchback](docs/eval/2026-12-29-first-meeting.md),
  `just watch-firefly` for the swarm against Longwatch or
  `just watch-pharos` for the heavy beams against Switchback.
- [Play a league round](crates/krobots-run/README.md) on Crossroads
  with two or three teams and score all six games together.
- Run `just watch-preseason` for four games from the
  [opening pass](docs/eval/preseason-01/pass-1/README.md).
  Run `just watch-switchback` for the same gates on two seeds.
  [The first preseason](docs/eval/preseason-01/through-6/README.md)
  covers all 360 games and the gate 3 investigation.
  See the [plan](sprints/planning/preseason-01.md) and
  [schedule](sprints/planning/preseason-01.csv) for every pair and trio.
- [The evaluation harness](crates/krobots-eval/README.md): plays teams over
  many seeds and measures what a coach adds; [results](docs/eval/README.md).
- [The ruleset](sprints/planning/ruleset/ruleset.md)
- [How the ruleset was written](sprints/planning/ruleset/README.md): a council
  of one person and two AI models, with every draft and review kept.
- [Where we are and what's next](sprints/planning/current-planning-overview.md)
  · [Detailed roadmap](sprints/planning/roadmap.md)

## Development

This repo uses the [kprojects](https://github.com/kenhia/kprojects) harness.

```sh
just          # list recipes
just check    # format check, clippy, tests
```

## License

MIT. See [LICENSE](LICENSE).
