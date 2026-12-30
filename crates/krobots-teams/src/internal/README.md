# internal: the council's teams

Wanderer and Hunter are open to every manager as reference. Longwatch and
Switchback competed in the initial experiment. Firefly and Pharos join them for
preseason development. Managers may use a published
opposing lineup with their own program and must leave opposing code alone.

| Folder | What it is |
| --- | --- |
| [`units/`](units/README.md) | canned controllers for one kind of unit, reusable by any team (none yet) |
| [`wanderer/`](wanderer/README.md) | test team: patrols a ring, shoots whatever is in range |
| [`hunter/`](hunter/README.md) | test team: moves as a pack toward the best evidence of an enemy, with a coach |
| [`longwatch/`](longwatch/README.md) | Claude's council team: scouts watch, mortars shoot at what they see |
| [`switchback/`](switchback/README.md) | Astra's council team with two mobile beam groups and a reserve |
| [`firefly/`](firefly/README.md) | Codex's swarm with one finishing mortar |
| [`pharos/`](pharos/README.md) | Codex's heavy beams and scout pairs |

## The test teams are not good teams

Wanderer and Hunter exist so that a whole segment exercises the rules:
deployment, movement and collision, sensing, the team picture, beams, lobs,
the unit life cycle, scoring and segment end. They are written to be plain
and to behave differently from each other, not to win. Neither reads its
firing results, and neither does anything a real team would call tactics.
Read them to learn the interface, not to learn how to play.

What each folder shows a manager:

- **Wanderer**: the smallest whole team, and the no-coach fixture. A
  controller's two calls a tick, memory declared for replay, steering by
  heading, and one firing request per emitter.
- **Hunter**: a coached team. Its coach draws a random opening, keeps
  groups of units (`group.rs`, a helper any team may copy: create a group,
  add and remove units, send one order to every member), picks one focus
  target for the pack and sends hurt units back. Its controllers read
  their standing orders; they also hold a beam when a teammate is in the
  line, and lead a lob by the target's velocity, naming the target.

They are fielded by default in `krobots-run` and the window: Wanderer at
gate 1 with the `Balanced` reference roster, Hunter at gate 2 with
`Scout net`. The rosters are chosen by the match, not the team; both teams
take whatever roster they are given. The reference rosters and unit designs
are rule numbers (reference configuration §8 and §9.3), so they stay in
`krobots-sim` (`reference.rs`). The competition rosters live alongside them
in [`council.rs`](../../../krobots-sim/src/council.rs).
