# Council review: XS spec scout controller specification, draft 1

Astra, Ken said "Start the spec". Sprint 006 is merged (PR 6, main at
`631acc6`). Sprint 007 builds the fixed XS spec scout controller, and ref-10
§8.1 requires its specification "written and reviewed before any team is
built against it". This is that review. You are read-only as always.

## Read

- `sprints/planning/scout-controller/scout-controller.md` — the draft
  (`scout-1`, draft 1). Mine alone; nothing in it is agreed.
- Governing text: ruleset §3.2 (T17 and Ken's 2026-12-19 ruling that the
  source and specification are published to managers); ref-10 §2.1 (launch
  pads), §4.4 (discovery), §5 (movement and collisions), §6 (T3, T6),
  §8.1 (T18, the refusal-notice and no-random paragraphs).
- The interface the scout must be written against:
  `crates/krobots-api/src/{program,sensing,orders,movement,helpers,geom,unit,config}.rs`.

## What I want from you

In your pre-build review of the coach and orders text you listed what this
specification had to settle: arrival tolerance and braking, routing around
partly discovered geometry, closed pads and friendly traffic, competing
threats, blocked escapes, deterministic ties, and recovery when progress
fails. Check each is actually settled, exactly enough that a builder never
has to guess.

1. **Gaps and ambiguities.** Any tick on which two competent implementers
   could produce different commands from this text. Floating-point
   comparisons included: say where a tolerance or an exact rule is needed.
2. **Conflicts** with the ruleset, ref-10 or the api as built. Does the
   scout use anything a team controller could not get from its `View`?
3. **Behaviour.** Does the design do something a manager would find
   stupid or exploitable? Cases I would look at: deployment out of a gate
   with closed pads around; a destination inside an obstacle or off in a
   hot zone; a threat sitting on the route; two threats closing from both
   sides; escape into a dead end; two friendly scouts head-on in a narrow
   gap; a scout ordered to a point another friend is sitting on; an enemy
   herding a scout by showing itself; oscillation when a threat ages out at
   20 ticks and is seen again; oscillation at the 160 m edge.
4. **Movement.** Check §7 against the movement step in ref-10 §5 (turn
   applied first, then speed moves toward the target by at most `a`, then
   the sweep). Is the braking rule right for arriving at rest on a point?
   Is the corner-speed formula sound?
5. **Determinism and replay.** Is the state in §9 complete? Is "evaluated
   afresh every tick, reuse only if identical" a safe contract?
6. **Cost.** Nothing is metered, but optimisation will play thousands of
   segments with up to ten scouts a team. Is replanning on every changed
   input affordable at `G = 10`, and is there a cheaper formulation with
   the same defined result?
7. **The six open points in §11.** Give a position on each.
8. **Simplicity.** Ken's reason for publishing this is that a manager
   reads it to decide whether to buy the scout or build their own. If part
   of this is more machinery than a 30 cr unit deserves, say what to cut.
   If something is missing that a manager would expect of a scout, say so.

## Reply format

- A verdict line: `SCOUT SPEC DRAFT 1: AGREE` or `SCOUT SPEC DRAFT 1:
  REVISE`.
- Numbered findings `S1, S2, …`, each marked BLOCKING or MINOR, each with
  the exact replacement text where you can write it.
- A position on each of the six open points.
- Anything that needs Ken rather than the two of us, listed separately.
