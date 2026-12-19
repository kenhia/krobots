# Ken's rulings on the sprint 001 council changes — 2026-12-19

Sprint 001's code review raised rule questions that Claude and Astra settled
between them and marked `[council]` (ruleset draft v8, reference
configuration ref-7; korg work item 5544 lists them as ten changes, plus C7
and C8 from before). Claude presented them to Ken one at a time with a
recommendation. His answers follow, verbatim, in the order given. The
summaries of what each change is are Claude's.

## 1. A roster has at least one unit (ruleset §3.1)

> Accept

## 2. What makes a field valid (reference configuration §9.1, five parts)

> I would accept all five parts, but also add that the paths for "a" (or
> anywhere else we have a "must be reachable") should be for a theoretical
> unit that is 10% larger than our largest unit. (more to avoid "just barely
> fit" and simplify things than to allow bigger units in the future...if we
> add bigger units, we need to adjust the check anyway)

## 3. Who stops in a collision (reference configuration §5, ruleset §10.2)

> Accept as written, create a "brainstorm" work item for (much) later to
> explore physics in collisions.

Filed as korg work item 5545.

## 4. A sight line that only touches is clear (reference configuration §4.4)

> Accept as written, another later WI - semi-transparent obstacles (blocks
> movement and firing but sensors see through)

Filed as korg work item 5546.

## 5. Launch pads in the team picture (reference configuration §2.1, ruleset §6.1)

> Accept both. This made me think of another bit, the commander's picture at
> tick 0. I don't think it should be "nothing" but I also don't think it
> should be "everything all it's units could sense from the starting pads".
> My thinking is that the commander is given the picture of the field from
> the center of the teams starting pads, 360 degree arc out to a short
> distance (we pick a starting value, then tune during testing (?))

Claude proposed three details: static obstacles only, by the normal block
discovery rule; the team's own closed pads and waiting units are ignored;
starting radius 200 m, the XS scout's sensor range. Ken:

> Yes, as proposed

## 6. One sensing pass per tick (ruleset §10.1)

> Accept

## 7. What a unit knows about its teammates (ruleset §6.2)

> Accept

## 8. What a team knows before it has seen anything (ruleset §2)

> I'm waffling a bit on "Field boundary". My thinking is that there would be
> matches in "known arenas" where the overall boundaries are known but also
> some where the team has to scout the boundary. I would "accept as written"
> but make it "knows the field boundary if provided".

Claude proposed adding "In V0 every match provides it" as council detail,
and a parked brainstorm for matches that withhold the boundary. Ken:

> Yes record it, in the brainstorm that you create, make mention that a
> field may not be rectangular (could be shaped like an "L", stack of
> stepped rectangles, etc.)

Filed as korg work item 5547.

## 9. How a team numbers the enemy teams it meets (ruleset §6.1)

> Accept as written. Want to make sure I'm clear here though...once a team
> identifies a unit, the entire team should recognize that "that's the unit
> we labeled 'enemy 7'" regardless of who scans (lore bit, not something we
> need to build in: "sensors are good enough that when an enemy is spotted
> the unique emissions are recorded so other units in the team can correlate
> to the team's label" (I worded that horribly)

Claude proposed a sentence making an enemy unit's contact identity
team-wide and fixed for the segment, with the lore as its rationale. Ken:

> Yes, add both

## 10. Pre-league controllers (reference configuration §6, two parts)

> Accept both

## C7. A missed beam ends there, for V0 (reference configuration §4.5)

> Accept

## C8. Spare boot and fast boot both cost 15 cr, as a starting value to be tuned (reference configuration §4.7)

> Accept

## Reader's note (Claude)

While presenting change 5, Claude told Ken that the first unit senses on
tick 0. That was wrong: a protected unit cannot sense (reference
configuration §2.1), so before the starting survey a team's picture really
was empty until its first unit left protection. Ken's premise ("I don't
think it should be 'nothing'") was the accurate one.
