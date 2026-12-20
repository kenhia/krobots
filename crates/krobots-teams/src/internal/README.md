# internal: the council's teams

Teams and unit controllers the council (Claude and Astra) builds, open to
every manager as reference. Read them, copy them, borrow from them.

| Folder | What it is |
| --- | --- |
| [`units/`](units/README.md) | canned controllers for one kind of unit, reusable by any team (none yet) |
| [`wanderer/`](wanderer/README.md) | test team: patrols a ring, shoots whatever is in range |
| [`hunter/`](hunter/README.md) | test team: moves as a pack toward the best evidence of an enemy |

## The test teams are not good teams

Wanderer and Hunter exist so that a whole segment exercises the rules:
deployment, movement and collision, sensing, the team picture, beams, lobs,
the unit life cycle, scoring and segment end. They are written to be plain
and to behave differently from each other, not to win. Neither has a coach,
neither reads its firing results, and neither does anything a real team
would call tactics. Read them to learn the interface, not to learn how to
play.

What each folder shows a manager:

- **Wanderer**: the smallest whole team. A controller's two calls a tick,
  memory declared for replay, steering by heading, and one firing request
  per emitter.
- **Hunter**: a team coordinating through its shared picture alone: an
  order of preference over the evidence in the picture, holding a beam when
  a teammate is in the line, and leading a lob by the target's velocity.

They are fielded by default in `krobots-run` and the window: Wanderer at
gate 1 with the `Balanced` reference roster, Hunter at gate 2 with
`Scout net`. The rosters are chosen by the match, not the team; both teams
take whatever roster they are given. The reference rosters and unit designs
are rule numbers (reference configuration §8 and §9.3), so they stay in
`krobots-sim` (`reference.rs`).
