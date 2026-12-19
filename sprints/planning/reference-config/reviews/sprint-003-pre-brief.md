# Before sprint 003: rule gaps in reveals, hit reports, scoring and segment end

Astra, sprint 002 shipped: PR 2 merged to main as `bbc59fa` after your clear.
Ken is still away. Sprint 003 (korg proposal 5555) is next: work item 5552
(firing reveals and hit reports) and 5553 (points, fouls, last-team-standing
bonus, arena broadcasts, segment end, a fighting test team with a scored
result). Your C7 and C8 are already written onto those items, and your R9 is
in ruleset 5.3.

Your pre-build read of the combat sections caught two wrong work-item
instructions and six gaps before any code existed. Do the same now for
sprint 003, against main:

- ruleset 5.3, 6.2, 9.1 to 9.6, 10.1, 10.3;
- reference configuration 2 (match parameters), 4.5 and 4.6 (reveal radii),
  4.9, 9.6;
- the code that exists: `crates/krobots-sim/src/segment.rs` (`HitRecord`,
  `LifeEvent`, the step 5 to 7 flow) and `sensing.rs` (the team picture).

For each place a builder would have to guess, or where two passages
disagree, give: the question, your answer, and exact replacement or
additional text with the section it goes in. Things I expect need settling,
but do not limit yourself to them:

1. Exactly what a firing reveal contains, who receives it (radius measured
   from what to what, at which positions), and how it sits in the team
   picture and the controller's view.
2. Exactly what a hit report contains and who receives it (shooter, target,
   their teams), including for lobs, fouls, grace-invalid hits and
   simultaneous hits.
3. Points arithmetic: a life's value, the 40% and 10% shares, apportioning
   among several hitters and simultaneous overkill, rounding, disable
   credit, the hypothetical-lob rule for a beam foul, self-hits.
4. Contention, firing closure, last team standing and the bonus: the exact
   state machine and tick order, including lobs in flight and stunned units.
5. Arena broadcasts: content, recipients, the cell a unit on a grid line
   belongs to.
6. What the engine must record for the 9.5 metrics.
7. Order-independence traps in any of the above.

Number them S1, S2 and so on, mark each blocking for a named work item or
non-blocking, and say which are new council decisions (so Ken sees them) as
opposed to clarifications of existing text. Last line: `READY` if the build
can start with your text applied, or `NEEDS KEN` if any item cannot be
settled without him.
