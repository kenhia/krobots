# Hunter

A test team, not a league team. Program name `hunter`, version 1. Fielded
by default at gate 2 with the `Scout net` reference roster; it takes any
roster. Written as the second fighting team (work item 5553) so that two
genuinely different policies meet in a segment.

## What it is trying to do

Find the enemy as a pack and fight from a stand-off, using everything the
team picture holds as evidence of where the enemy is.

## How it decides

Every unit gets the same controller (`controller.rs`). Every unit reads the
same team picture and runs the same rule for where to go, so the team moves
as a pack without any unit directing another. That is coordination by
shared information alone; there is no coach.

**Where to go** (`quarry`), best evidence first:

1. the best enemy seen this tick (active before stunned, then nearest);
2. the newest firing reveal no more than 120 ticks old, because an enemy
   that fires gives its position away;
3. the nearest cell of the latest arena broadcast holding an enemy;
4. a known enemy gate;
5. the middle of the field.

**Moving.** A unit steers for its quarry and slows to 30 % of top speed for
a sharp turn. When an enemy is in sight and the quarry is within 70 % of the
unit's longest reach (its longest beam range or lob range), it stops and
fights, still turning to face it. An unarmed unit has no reach, so it never
stops; it keeps closing in, which makes it the pack's scout.

**Getting unstuck.** A unit that has sat still for 8 ticks when it meant to
move backs out for 12 ticks, always turning the same way.

**Firing.** One request per emitter, every tick:

- a beam at the best target in range whose line is clear: the beam is held
  if an active teammate's centre is within 12 m of the line and nearer than
  the target;
- a lob led by the target's velocity over the lob's flight time, if the led
  point is at least 5 m inside the lob's range; otherwise a lob at a firing
  reveal from this tick or the last, which reaches an enemy no Hunter can
  see.

## What it deliberately does not do

- **No coach.** There is no coach interface yet.
- **Only a partial check for teammates in the line of fire.** It holds a
  beam for *active* teammates near the line, from their last report. It
  ignores stunned and disabled teammates, which can still be in the way,
  and it does not check a lob's landing point for teammates, although a
  lob's blast tags them.
- **No reading of firing results**, cooldowns or energy, like Wanderer.
- **No memory of where it has been.** Everything but getting unstuck is
  worked out afresh from the picture each tick.
- **No retreat.** It never pulls back when hurt or outnumbered.
- **No different behaviour per unit kind**, beyond what its weapons imply.

## Files

- `mod.rs`: the team program, `Hunter`, which builds one controller per
  unit.
- `controller.rs`: `HunterUnit`, the controller, with `targets` (who to
  shoot) and `quarry` (where to go).
