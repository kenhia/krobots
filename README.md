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
segments: deployment, movement, sensing and the team picture, beams and
lobs, and units that are stunned, reboot and are disabled. Scoring, the
coach and the viewer are still to come.

- [The ruleset](sprints/planning/ruleset/ruleset.md)
- [How the ruleset was written](sprints/planning/ruleset/README.md): a council
  of one person and two AI models, with every draft and review kept.
- [Roadmap](sprints/planning/roadmap.md)

## Development

This repo uses the [kprojects](https://github.com/kenhia/kprojects) harness.

```sh
just          # list recipes
just check    # format check, clippy, tests
```

## License

MIT. See [LICENSE](LICENSE).
