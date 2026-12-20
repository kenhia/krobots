# Ken on the council text added for the combat build and sprint 003

2026-12-19. Ken reviewed 22 items of rule text that Claude and Astra had
agreed so the builds of sprints 002 and 003 would not have to guess (korg
work item 5566). Items 1 to 14 came from the combat build (ruleset v9,
ref-8); items 15 to 22 from Astra's review before sprint 003 (ruleset v10,
ref-9). His words are verbatim.

## Items 1 to 14

> Good as presented, with notes below. Unless there is something additional
> that I'm missing, the only one we need to review more is 13.
>
> 8. It might be handy for us to make this a vector from the start. Still can
> be used as origin, but having it point in a direction gives us clear
> guidance on how to place the starting pads (and even more useful if/when
> starting formations are allowed)
>
> 12. Is a nanometer delta enough to handle all floating point differences?
>
> 13. Do we allow two units to occupy the same space? If units can run into
> each other (and we do have that), it would seem we can't occupy same space.
> My guess is this arises from only working out the center of a unit, if so
> we could add a small offset to each unit. In any case, please expand on
> this so I fully understand it.

On 8: a gate already had a centre and an inward heading; the reference
configuration now says in his name that a gate is a vector (§9).

On 12, Claude's answer: yes for its purpose, which is to decide designed ties
(a graze, exactly maximum range) the same way every time. Coordinates are
about 1000 m, where a 64-bit float resolves about 1e-13 m; a geometry test's
error is about 1e-12 m; the tolerance is a thousand times that. It does not
make two builds agree, which replay pinning handles. It is a margin, not a
proof, and should be revisited for much larger fields.

On 13, after the explanation that only disabled units can share a spot,
because they block nothing:

> My take is that a disabled unit *does* block. I see how this could be
> problematic, I team could block a chokepoint by disabling it's own units.
> Let's accept 13 as written, but add a WI for later...or add to the physics
> brainstorm; at some point I think we make them block but also allow an
> enemy team to push them out of the way (the friendly team would also need
> to do so for their own units).

Recorded on korg work item 5545 (collision physics brainstorm).

## Items 15 to 22

15, who receives a firing reveal:

> Accept

16, what a reveal contains:

> Accept

17, what a hit report contains:

> Accept - it also can leak some information on where a lob was aimed, three
> units aligned and equally spaced on a circle that is near the blast
> diameter would have a rough idea of the aim point. While *I* don't see how
> that information would be valuable to a team, it might be.

(What is recoverable is the impact point; over several lobs, a mortar's aim
and scatter. A watch item.)

18, reveals and hit reports kept all segment:

> Accept. This also exposed for me, the level of complexity that the "box
> scores" of a round could achieve (LOTs of information). My $0.02 is that
> all the logs would be provided to a team controller if/when we provide
> "scouting reports", but that level of information would be overwhelming for
> me so we'll also need to have a way that we can condense the logs into a
> "human readable box score"

19, scores are exact fractions:

> I'm okay accepting as written...but, if I were coding this by hand from
> scratch, I would notice that I have issues with exactly the 1/3 and 1/6 and
> I would pin the fractions to a fair value (1/3 point score is made to be
> exactly 0.3333). Taking that further, at the end of the game, all scores
> are rounded to two decimal places by rule 0.005 or higher is rounded up,
> below a 0.005 rounded down) and by that, ties *are* possible. (I would also
> include some tie breaker rules, probably something like most mass disabled
> followed by most complete map of field (limits and obstacles, not enemy
> units), then if we still have a tie it goes down as a tie).
>
> As written is probably the simpler (and probably better) approach.

Accepted as written. The tie-breakers (most mass disabled, then most complete
map of the field, then a tie) are his suggestion for the council and are not
a rule.

20, arena broadcast details, accepted with a change:

> I think a stunned unit should be included. Turn it around from the opposing
> team's view, the arena broadcasts are in essence "there is something you
> can shoot at in this grid"...a stunned unit is not only targetable, but a
> valuable target.

and, confirming how it is built:

> an occupied (by active, stunned, or both) cell is reported but no
> information on "active vs. stunned" is given, just "this cell has targets"

Ruleset §9.3 carries this as "v10 [Ken]"; sprint 003 built it.

21 (definitions for the statistics) and 22 (a segment with scripted test hits
is unscored):

> Accept both.

## Not put to Ken as decisions

Still marked [council]: the step-by-step scoring arithmetic (ruleset §9.2)
and the segment-end sequence (§9.6), which restate rules he had accepted and
were described to him for information; the result and replay record (§10.1,
§10.3); the `FiringClosed` refusal and the reveal-radius tolerance (reference
configuration §4.9); and four passages from the sprint 003 reviews (the
configured tick limit in the record, the sole-survivor tie, the stale-contact
flag, and the termination reason when the last tick also eliminates the last
opponent).
