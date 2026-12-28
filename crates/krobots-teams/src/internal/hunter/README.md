# Hunter

A test team, not a league team. Program name `hunter`, version 2. Fielded
by default at gate 2 with the `Scout net` reference roster; it takes any
roster. Written as the second fighting team (work item 5553) so that two
genuinely different policies meet in a segment, and given a coach in
sprint 006 as the reference for a coached team.

## What it is trying to do

Find the enemy as a pack and fight from a stand-off, using everything the
team picture holds as evidence of where the enemy is, with a coach that
makes the pack shoot one enemy at a time and sends hurt units home.

## The coach (`coach.rs`)

The coach is called on tick 0 and every coach period after (20 ticks in
ref-10), before the controllers, on the same picture.

**The opening.** On tick 0 it makes one draw from its own random stream and
picks one of three approaches: the middle of the field straight on, or by
its upper or lower half. That is where the team heads until it has any
evidence of the enemy. A different segment seed can open differently; a
replay of the same segment opens the same way.

**Groups** (`group.rs`). At construction it sorts the roster:

- the **pack**: every armed unit that is not an XS spec scout;
- the **spotters**: unarmed units that are not XS spec scouts;
- the **scouts**: XS spec scouts, which run the league's fixed controller
  (`scout-2`, [specification](../../../../krobots-scout/SPECIFICATION.md))
  and take a different kind of order;
- the **reserve**: empty at first.

**Every call** it picks:

- one **focus**: the best enemy the team sees this tick (active before
  stunned, then nearest the pack's middle);
- one **waypoint**: the focus, else the newest firing reveal no more than
  120 ticks old, else the nearest enemy cell of the latest broadcast, else
  the opening's point.

Then it sends, only where a unit's standing order would change:

- the pack `ATTACK` the waypoint, with the focus as target;
- the spotters `SCOUT` towards the waypoint;
- the scouts `GoTo` the waypoint, with keep-away on (`ScoutOrder::go_to`):
  they scout ahead and attempt to stay 160 m from active enemies in the
  team's recent observations, other than enemy scouts (XS contacts), which
  they do not avoid (not guaranteed: they can be trapped or caught);
- the reserve `RETREAT` to the team's own gate.

A pack unit down to a third of its integrity or less moves to the reserve;
a reserve unit back above that (after a reboot, say) rejoins the pack.

It declares the opening and the pack and reserve membership for replay.

## The controllers (`controller.rs`)

Every unit but the XS spec scouts gets the same controller (the scouts run
`scout-2`, and the simulator never asks Hunter for their controllers). It
reads its standing order each tick (`Plan::of`):

| Order | What the unit does |
| --- | --- |
| `ATTACK` | hunts: heads for the best evidence of an enemy it holds, the waypoint when it has none, and stops to fight inside reach. The order's enemy target has priority among visible targets suitable for the emitter. |
| `SCOUT` | hunts the same way but never stops to fight |
| `RETREAT` | drives to the waypoint without stopping; still shoots on the way |
| `HOLD` (the default) and every other mode | drives to the waypoint, stays within 10 m of it, and fights anything in reach |

**Where to go when hunting** (`quarry`), best evidence first:

1. the best enemy seen this tick (the coach's focus first, then active
   before stunned, then nearest);
2. the newest firing reveal no more than 120 ticks old, because an enemy
   that fires gives its position away;
3. the nearest cell of the latest arena broadcast holding an enemy;
4. the coach's waypoint.

**Moving.** A unit steers for where it is going with the api's
`heading_to` and `signed_turn`, and slows to 30 % of top speed for a sharp
turn. When it may stop and the best enemy in sight is within 70 % of its
longest reach (its longest beam range or lob range), it stops and fights,
turning to face that enemy. An unarmed unit has no reach, so it never
stops.

**Getting unstuck.** A unit that has sat still for 8 ticks when it meant to
move backs out for 12 ticks, turning left or right as a draw from its own
random stream decides. The direction is declared for replay.

**Firing.** One request per emitter, every tick:

- a beam at the best target in range whose line is clear: the beam is held
  if an active teammate's centre is within 12 m of the line and nearer than
  the target;
- a lob led by the target's velocity over the lob's flight time, if the led
  point is at least 5 m inside the lob's range, naming the target contact
  (the targeting annotation, recorded for the result only); otherwise a lob
  at a firing reveal from this tick or the last, naming no contact.

## What it deliberately does not do

- **No use of refusal notices.** Its coach sends only well-formed orders,
  so it never expects one; it does not read `view.refused`.
- **Only a partial check for teammates in the line of fire.** Hunter
  checks active teammates' reported positions before requesting a beam.
  It can still foul a stunned teammate, whose current position is absent
  from the friendly report. Disabled markers block nothing. Hunter does
  not check a lob's landing point for teammates.
- **No reading of firing results**, cooldowns or energy, like Wanderer.
- **No memory of where it has been.** Everything but getting unstuck is
  worked out afresh from the picture and the order each tick.
- **No order data.** The four data words are left zero.
- **It does not drive the XS spec scouts.** Since sprint 007 they run the
  league's fixed controller; the coach only orders them.

## Files

- `mod.rs`: the team program, `Hunter`, which builds the coach and one
  controller per unit.
- `coach.rs`: `HunterCoach`.
- `group.rs`: `Group`, the group helper. It is plain team code, not part of
  the interface: copy it.
- `controller.rs`: `HunterUnit`, the controller, with `Plan` (its reading
  of an order), `targets` (who to shoot) and `quarry` (where to go).
- `FEEDBACK.md`: the team's notes to the league commissioners.
