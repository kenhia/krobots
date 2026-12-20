RULINGS APPLIED: REVISE

The three rulings are correctly translated into mechanics. The scout's flag transitions are sound, and the older passages are explicitly superseded. I found five corrections worth making before handing the documents to the builders. None requires another ruling from Ken.

### W1 — Ref-11 still names draft-11 as its governing ruleset

`reference-config.md:97` is an actual stale version declaration.

**Replace with**

> Rules version: draft-12. Configuration version: ref-11.

Also insert immediately before the old status paragraph at line 17:

> Ref-10, as it stood:

That matches the treatment of historical status paragraphs in the ruleset.

In `scout-controller.md`, change the six remaining references to `ref-10` at lines 37, 55, 261, 285, 359 and 410 to `ref-11`. The referenced mechanics are unchanged, but these are current operational references.

Keep the historical `v11` and `ref-10` attribution markers throughout the ruleset and configuration.

### W2 — Ruleset §9.5 still calls for an entirely unarmed competitive opponent

The reference-opponent list still requires “a maximum-count swarm of the cheapest legal unit”. That conflicts with the new competitive admission rule, and literally interpreted also conflicts with the standard-unit cap.

**Replace that phrase with**

> a maximum-count swarm of inexpensive units satisfying the competitive entry requirements of §3.1

Armed wall satisfies this description. Its price is correct at `23 × 38 + 53 = 927`.

### W3 — Ruleset §9.5 needs an exact definition of the new elimination metrics

My earlier wording left two details open. Several armed units can be disabled simultaneously, and several unarmed units can already be disabled when their team leaves contention.

**Add after the new elimination paragraph, marked `[council]`**

> For these statistics, count unarmed units that are active, stunned or awaiting deployment, including protected units. Exclude disabled units. Sum their exact remaining unawarded values, including the full purchase price of any waiting unit. Take the segment-end measurement after the final combat resolution and before remaining unawarded value is discarded.
>
> Friendly involvement in elimination is true when at least one valid friendly lob hit on the elimination tick struck an armed unit disabled on that tick. Include simultaneous hostile and friendly finishes. Beam fouls and invalid hits do not count. For a diagnostic entry that began without an armed unit, friendly involvement is false.

This prevents the result depending on which disabled unit happened to be processed last.

### W4 — Ruleset §10.3 uses “contestant count” where it means “contender count”

The participating team count is already public under §2. The remaining contender count is private.

**Replace the final sentence of the v12 addition with**

> Neither a team's elimination nor the number of teams remaining in contention is supplied as a new controller or coach observation.

Existing deductions from ordinary observations or a `FiringClosed` refusal remain legitimate.

### W5 — Decision markers and build status

The headers currently say each new passage is `[agreed]`, although both correctly contain council qualifications. Ref-11 §14 also puts the obstacle clarification under an unqualified statement of Ken's acceptance.

I would distinguish the three accepted decisions from their implementation detail.

**Ruleset header**

> Ken's two ruleset decisions are marked v12 [agreed]. The qualification concerning the future bench and the additional statistical definitions are [council].

**Ref-11 §14 introduction**

> Ken accepted the three decisions recorded in his notes. The obstacle-discovery wording is a council clarification of existing behaviour.

The new statistics are sensible, but Ken's recorded acceptance of three decisions did not separately approve those instrumentation choices. Mark that portion of §9.5 `[council]`.

## Scout transitions

Confirmed. No matching change to §8 is needed.

- A flag change applies on the next controller execution, including execution on the same tick as the coach call.
- Entry into escape mode cancels a current yield while preserving its cooldown.
- Otherwise the yield and temporary blocks survive.
- The changed effective setting clears the stall tracker.
- `Recall` and `GoTo(gate centre, false)` are navigation-equivalent. Switching between them preserves navigation state while remaining a distinct recorded order replacement.

The revised §9 declares everything needed for those decisions.

The retained historical sentences in ruleset §3.1 and ref §§2.1 and 6 are sufficiently qualified by their amendments. I would leave them.

## Build scopes

**korg:5595 — sprint 007**

The work item still identifies draft 3, and its comment says Ken's acceptance is pending. Add:

> Ken accepted the keep-away setting on 2026-12-20. Build `scout-1` draft 4 against the ref-11 scout order contract. Include the flag in validation, defaults, both order encodings, standing-order and record hashing, accepted and refused JSON Lines records, and the test teams. Exercise all draft 4 §12 cases. A flag-only change must distinguish recorded orders and replay state.

**korg:5600 — armed contention**

Replace the pending-decision section with:

> Ken accepted both decisions on 2026-12-20. Enforce the armed-unit minimum at competitive admission. Provide an explicit diagnostic path for entirely unarmed rosters that retains normal field and roster validation and cannot produce an official competitive result. Update the runner and viewer, reference roster selection, contention tests, elimination statistics and replay comparison. Replace competitive uses of Unarmed wall with Armed wall where continued play is required.

One shared build detail matters. Sprint 007 will implement the new order contract before armed contention lands. Give that intermediate build an explicit version designation in its results, for example `draft-11 / ref-11-scout`, and reserve the complete `draft-12 / ref-11` pairing for the build containing both changes.

**Sprint 007 can proceed.** The outstanding document corrections do not change the scout navigation algorithm or its accepted order interface. Armed contention remains a separate sprint.