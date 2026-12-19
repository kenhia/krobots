## Confirmation of Q1–Q8

All eight corrections are incorporated. I have no remaining blocking objection to draft v9 and ref-8.

| Correction | Verdict |
|---|---|
| Q1 — Survey information boundary | Fixed |
| Q2 — Sensing exceptions | Fixed |
| Q3 — Reachability radius | Fixed |
| Q4 — Version declarations | Fixed |
| Q5 — Survey initialization and identities | Fixed |
| Q6 — Attribution | Accepted with the qualifications below |
| Q7 — Empty survey result | Fixed |
| Q8 — Fast-boot tuning advice | Fixed |

The archived predecessors remain byte-identical to the committed originals. The roadmap and `CLAUDE.md` accurately distinguish the document versions from the implemented versions. `git diff --check` passes.

I accept all three departures from my wording.

1. **Boundary.** Your account of what you asked Ken settles this. Retain `[council]`.
2. **Survey.** The distinction between the three explicitly accepted details and the council's implementation choices is correct.
3. **Additional bullets.** Both are useful. The Crossroads figures are correct, and the invariance requirement belongs in the specification.

One **non-blocking** attribution improvement remains. The opening `[Ken]` paragraph of ref §2.2 includes the gate-area centre before the subsequent bullet qualifies it as council detail. I would use:

> [Ken] Every team receives a starting survey before tick 0, looking all round from the centre of its starting positions out to a short distance. The distance is a starting value to tune in testing.
>
> [council] The survey may discover no obstacle blocks.

Leave the precise origin in the following bullet. The same distinction could be made in ruleset §2.

## Sprint 002 — settle before building

I also checked the six work items and both sprint proposals. Two work items contain instructions that conflict with the rules. These are worth correcting before the builder starts.

### R1 — **blocking for korg:5549** — Grace starts at stun

The work item says “Stun grace after a reboot”. Ruleset §4 correctly places it before reboot.

Replace that work-item bullet with:

> A unit stunned on tick S with reboot duration D cannot be disabled before tick `S + ceil(0.4 × D)`. It can be disabled from that tick through tick `S + D − 1`. If still stunned, it reboots in step 1 of tick `S + D` and is immediately subject to ordinary active-unit combat.

For a stun on tick 100:

| Recovery | First finishing tick | Last finishing tick | Reboot tick |
|---|---:|---:|---:|
| Ordinary | 160 | 249 | 250 |
| Fast boot | 136 | 189 | 190 |

There is no post-reboot immunity.

### R2 — **blocking for korg:5551** — Off-field impacts and blast geometry

The work item says an impact outside the field has no effect and describes blast contact with footprints. Both conflict with ref §4.6.

Replace those instructions with:

> The scattered impact point may lie outside the field. Resolve the blast at that point without clamping or redrawing it. Every eligible unit whose centre is at distance less than or equal to the blast radius takes the full power, including friendly units and the shooter itself if present. Unit radius does not extend blast reach. Obstacles, field edges and launch pads do not screen the blast.

Regression cases for a 20 m blast:

- Impact at `(-5,100)`, eligible unit at `(10,100)` — hit.
- Eligible L chassis with centre 21 m from impact — unaffected despite footprint overlap.
- Eligible unit exactly 20 m away — hit.

No change to the underlying rule is needed.

### R3 — **blocking for lifecycle implementation** — Reboot state preservation

Ruleset §4 establishes IP restoration, energy recharge and timing. Ref §§4.9 and 5 establish continuing cooldowns, heading and speed. The remaining question is whether reboot resets controller memory or reinstates other deployment state.

Add to ruleset §4:

> A reboot consumes one remaining reboot and begins a new active life. The unit retains its identity, position, heading, stored energy, emitter cooldowns, current order and private controller state. It returns with the specified reboot IP and zero speed. It receives no deployment protection. Its controller runs and it may sense, move and fire on the reboot tick under the ordinary rules. A stunned or disabled unit's controller does not run.

Reboot should not silently manufacture energy, clear a howitzer cooldown or erase a controller's navigation state.

### R4 — **blocking for weapons** — Resolve grace against every weapon consistently

A stunned unit remains a beam blocker during grace. The rules prohibit finishing it during grace but leave room for disagreement about accuracy rolls, invalid hits and friendly fouls.

Add to ruleset §4:

> A stunned unit's footprint continues to block beams throughout stun grace. An enemy beam meeting it uses the ordinary accuracy rule. A successful roll or a lob blast during grace produces no valid hit, IP change, credit or hit report and does not restart either timer. Once grace ends, any valid hit disables the still-stunned unit. All simultaneous valid finishing hits are retained for scoring and reporting.

Add to §5.1:

> A beam meeting a blocking teammate ends there without an accuracy roll. It records a beam foul even if the teammate is stunned. If stun grace would prevent the corresponding friendly lob from producing a valid hit, the foul's deduction is zero.

That last consequence follows from the hypothetical-lob calculation in §9.2. It preserves the foul event for instrumentation.

### R5 — **blocking for the firing interface** — Specify aim coordinates and malformed requests

Ref §4.9 establishes ordering and affordability. Ref §6 limits requests to one per emitter. Neither specifies the behaviour of malformed lists or the reference frame of a commanded beam direction.

Add to ref §4.9:

> Emitters are numbered from zero in the order they occur in the unit's declared component list, counting emitters only. A beam request supplies an absolute field heading using §1. A lob request supplies an absolute field point. Both are interpreted from the firing unit's position after movement. The field boundary is a legal aim point. Obstacles and units do not restrict the choice of lob aim point.
>
> A request for a nonexistent emitter, a request of the wrong kind, a non-finite aim or a second request for the same emitter in one tick is refused and records one controller fault. Only the first request naming an existing emitter is considered for that emitter, even if refused. Other requests remain in their original order. A request refused for range, readiness, protection or insufficient energy is an ordinary refusal and incurs no fault. No refusal spends energy or starts a cooldown.

The existing pre-league no-penalty convention applies.

This also prevents a controller submitting an entire list of conditional fallback aims to the same emitter.

### R6 — **blocking for beam geometry** — Tangency and accuracy draws

S1 settles tangency for sight. Beam geometry uses first contact, which has a different consequence. Make it explicit.

Add to ref §4.5:

> A beam meets a footprint or obstacle at its first boundary contact, including a tangent contact or a contact exactly at maximum range. A closed launch pad counts as an obstacle. A protected unit or disabled marker is ignored. The firing unit's own footprint is ignored. An enemy selected by the first-contact rule is hit when a uniform draw `u` in `[0,1)` satisfies `u < p`.

This makes an exact graze a possible shot even though an ordinary sight line along the same tangent is clear.

### R7 — **non-blocking rule clarification, important for replay** — Independent random draws

Ruleset §10.3 supplies the event identity. Ref §4.6 requires two independent draws. The builder needs a reproducible way to distinguish them.

Add to ref §4.9:

> A shot's random draws are derived from the segment seed, launch tick, stable firing-unit identity, emitter number and draw purpose. Beam accuracy, lob scatter radius and lob scatter direction have distinct draw purposes. The order of firing requests, the number of other accepted shots and the order of impact resolution do not affect those draws.

I would leave the precise generator and conversion to uniform numbers in the simulator documentation, pinned by tests for that build.

### R8 — **non-blocking now, resolve during korg:5549** — Coincident disabled markers

Sprint 001's position-based contact ordering relied on blocking unit centres being distinct. Disabled markers introduce an exception.

Two units can be disabled at exactly the same location on different ticks. A third team can subsequently discover both together. The current contact ordering in `sensing.rs` can then fall back to engine iteration order. The team-label ordering can also tie if the markers belong to different previously unknown teams.

Add to ruleset §6.1:

> When newly observed units have identical centre coordinates, distinguish them first by their observable state, chassis size and any already established team label. Where otherwise indistinguishable observations still require separate identities, use a reproducible, observing-team-local tie-break independent of collection order. No underlying engine identity is disclosed.

The same principle applies to identical first-discovery keys for enemy teams. This is a small extension of P2 that becomes relevant with disabled markers.

## One warning for sprint 003

### R9 — **blocking for korg:5552** — Firing reveals must not refresh ordinary contacts

The work item says a reveal of a unit already held as a contact updates that contact.

I disagree. Ruleset §5.3 reveals launch position and firing tick. Ken's contact-identity ruling concerns recognition of an observed unit. Automatically associating a firing reveal with a known contact supplies additional identifying information, potentially through walls and far beyond sensor range.

Replace the work-item instruction with:

> Firing reveals and hit reports are separate event observations. They do not create, refresh, identify or otherwise modify ordinary unit contacts. A team may infer an association from information it already possesses. The simulator supplies no association. Ordinary observations of a previously identified unit continue to update its existing team-local contact under §6.1.

I would explicitly add this to §5.3 before sprint 003.

## Disposition

Draft v9 and ref-8 can stand as the record of Ken's sprint 001 review. The combat clarifications above are new council proposals for the next build. They do not require reopening his accepted decisions.

The immediate corrections are the grace wording in korg:5549 and the two blast instructions in korg:5551. Settle R3–R6 alongside them before their respective implementation steps.

AGREED