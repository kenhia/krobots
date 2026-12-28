# Wanderer

A test team, not one anyone should field in a league. Program name
`wanderer`, version 3. Fielded by default at gate 1 with the `Balanced`
reference roster; it takes any roster.

## What it is trying to do

Drive about the whole field, look, and shoot whatever comes into range, so a
segment exercises deployment, movement, collisions, sensing, the team
picture, beams, lobs and the unit life cycle. It is the simplest team that
does all of those.

## How it decides

Every unit gets the same controller (`controller.rs`), whatever its design.

**Moving.** The team patrols a ring of six waypoints, set as fractions of
the field's size so the ring fits any field. Each unit starts at a different
waypoint (its roster place, round the ring), so the team spreads out. Within
40 m of a waypoint a unit moves on to the next. Once the team picture holds
an enemy gate, the units in odd roster places head for that gate instead and
the even ones keep patrolling. A unit steers straight for its target and
slows to 30 % of top speed for any turn sharper than one radian.

**Getting unstuck.** A unit that has sat at near-zero speed for 8 ticks
(and is not under deployment protection) backs out at full reverse speed for
12 ticks, turning one way or the other by roster place, and gives up on its
waypoint.

**Firing.** One request per emitter, every tick:

- a beam at the nearest enemy seen *this tick* within the beam's range;
- a lob at the nearest enemy seen this tick that is at least 5 m inside the
  lob's minimum and maximum range, since the aim is taken after this tick's
  movement.

Stale contacts (enemies seen on an earlier tick) and disabled units are
ignored.

## What it deliberately does not do

- **No coach.** Wanderer is the no-coach fixture: it supplies none
  (`TeamProgram::coach` keeps its default), so its units keep their
  default orders (hold at their pad), which its controller ignores, and
  every unit acts alone on the shared picture. It never reads its order or
  a refusal notice, and it makes no random draws.
- **No check for teammates in the line of fire.** A beam that meets a
  teammate first is a beam foul and costs the team score; Wanderer pays
  that. A lob's blast tags teammates too, and Wanderer does not look.
- **No reading of firing results.** It never looks at `view.results`, so it
  does not know whether its requests were accepted or refused. (Those
  results would not say whether a shot hit anything either: hits come
  through the shared observations and hit reports.) It does not track
  cooldowns or energy: a refused request costs nothing.
- **No leading.** Beams and lobs aim where the enemy is, not where it will
  be.
- **No target choice beyond distance.** It shoots stunned enemies as
  readily as active ones and does not avoid protected ones.
- **No different behaviour per unit kind.** Its controller runs every unit
  but the XS spec scouts, which run the league's fixed controller
  (`scout-2`, [specification](../../../../krobots-scout/SPECIFICATION.md)).
  With no coach to order them, Wanderer's scouts keep their default order:
  they attempt to stay at their pads and still apply keep-away to
  enemies other than scouts, so they can be driven off by anything
  bigger. Neither is guaranteed.

## Version 3

Sprint 006 moved its steering and beam aim onto the api's helpers
(`heading_to`, `signed_turn`). They compute what it computed before, but
not always to the last bit, so its play can differ by a rounding and the
version changed.

## Holding fire

`Wanderer { holds_fire: true }` never fires. The scripted life-cycle
demonstration (`krobots-run --scripted-hits`) plays every team that way, so
its script is the only source of hits. `holds_fire` is declared in
`replay_state`, because two otherwise identical runs with different firing
modes must not share a hash.

## Files

- `mod.rs`: the team program, `Wanderer`, which builds one controller per
  unit.
- `controller.rs`: `WandererUnit`, the controller, and the numbers above.
- `FEEDBACK.md`: the team's notes to the league commissioners.
