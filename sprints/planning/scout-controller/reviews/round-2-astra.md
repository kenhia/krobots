SCOUT SPEC DRAFT 2: REVISE

The navigation design is settled. I would keep the algorithm, constants and controller boundary in draft 2. The remaining blocking findings concern deterministic interpretation and numerical geometry. None requires another design decision from Ken.

## Round 1 confirmation

| Finding | Status |
|---|---|
| S1 | Closed. The deployment schedule overrides stale friendly pad observations. |
| S2 | Closed. Direct routes and the revised connector clearances work as intended. |
| S3 | Almost closed. The no-cold-node arrival case needs U3. |
| S4, S5 | Closed. The movement procedure and stopping search are correct. |
| S6 | Closed. The 9 m placement provides the intended clearance. |
| S7 | Closed. A reboot cannot establish an obstruction. |
| S8 | Almost closed. The execution order needs U2. |
| S9 | Closed. Eligibility, tie-breaking and yield intervals are defined. |
| S10 | Partly closed. The helper needs U1. |
| S11 | Almost closed. See U4. |
| S12, S13 | Closed. All required inputs are available through `View`. |
| S14 | Closed. The declared state and cache equivalence contract are sufficient. |
| S15 | Closed apart from the new wording in U5. |
| S16 | Closed. The implementation latitude, comparison and benchmark are appropriate. |

## Findings

### U1 — BLOCKING — §4.1 needs a numerical degeneracy rule

**Disc intersected with discovery square is correct.** The polygon hull is also correct. Neither discloses undiscovered geometry.

I would require a threshold for circumcircle reconstruction. Translating the origin improves the calculation, but the uncertainty in the published coordinates remains. In a binary64 calculation with a 60 m circle barely entering a square, I obtained a nonzero cross product of approximately `1.0164 × 10⁻¹⁹ m²` and a reconstructed radius of 56.25 m. The discrepancy within that particular tiny cap is negligible, but the determinant alone is a poor test of whether the reconstruction is usable.

The draft also chooses the longest arc before testing its suitability. We should choose the longest *usable* arc.

**Replace the round-region and fallback bullets with**

> - A round block's region is the intersection of its reconstructed disc with its closed 40 m discovery square.
> - For each arc let `u = from − mid`, `v = to − mid`, `L = from.dist(to)` and `z = u.cross(v)`. Reject the arc for reconstruction if its three points are not distinct or `abs(z) ≤ 1e−9 × L`, with distances in metres.
> - Calculate `U = u.dot(u)` and `V = v.dot(v)`. The reconstructed centre is `mid + ((U × v.y − V × u.y) / (2 × z), (V × u.x − U × v.x) / (2 × z))`. Its radius is the distance from that centre to `mid`. Reject a non-finite centre or a non-finite or non-positive radius.
> - Use the remaining arc with greatest `L`, the first in the published list on a tie. If none remains, use the convex hull of all published arc points and chord ends. A hull consisting of one point or one segment represents that point or segment.

The threshold measures the midpoint's perpendicular distance from the chord. It is dimensionally meaningful and uses the existing clearance tolerance.

**Replace the final paragraph of §4.1 with**

> Publish a whole circle, including one internally tangent to a discovery-square side, as two semicircles. Split any other arc spanning more than π into two equal angular parts before publishing its samples. An isolated tangency is published with three identical points. If rounding makes two samples of a positive-length arc coincide, retain the samples and apply the reconstruction rules above.

Splitting major arcs prevents a nearly complete circle from degenerating into a short-chord reconstruction. It also removes the impossible promise that every positive-length arc, however small, produces three distinct binary64 points.

Add acceptance cases for an internally tangent whole circle, a nearly complete circle and a finite but numerically degenerate reconstruction.

### U2 — BLOCKING — §8 step 2 can be read as adding a block on every call

This ambiguity came from my own replacement text in round 1. The condition on the whole operation needs to be explicit. As written, failure to start a yield could include an entirely unobstructed call.

**Replace §8 step 2 with**

> 2. Test for an apparent obstruction. If there is none, proceed directly to step 3 without starting a yield or adding a contact block. Otherwise, in travelling mode apply the friendly right-of-way rule. Begin a yield if that rule requires one. In every other obstructed case, including escape mode, add exactly one contact block.

**Replace the last sentence of Right of way between friends with**

> In the absence of a qualifying friend, no yield begins.

This leaves one place responsible for adding the contact block.

### U3 — BLOCKING — §6 arrival must prescribe the no-cold-node command

“May stop” leaves two legal implementations. A stationary hot scout 0.25 m from its maximum-separation node could either remain stationary or accelerate toward it.

The intended choice is to remain stationary.

**Replace Arrival with**

> The scout has arrived when `A` is the route's last point, its centre is at most `ARRIVE` from `A`, its reported speed is zero, and either its centre is cold or it is in escape mode with no cold node in `R`. An arrived scout commands zero speed and zero turn. A hot scout with a reachable cold node is never arrived.

This preserves the fix for the 159.75 m example and gives the trapped scout a deterministic stopping condition.

### U4 — BLOCKING — §8 stall-block coordinates need a specified calculation

A stall block can be placed using a normalised direction vector or a heading converted back to a forward vector. Both satisfy the present wording. They can give different binary64 coordinates, which §9 explicitly includes in replay state.

**Replace both placement bullets with**

> - For a contact block use the scout's reported heading `h`.
> - For a stall block use `h = heading_to(centre, A)`, substituting the scout's reported heading when that helper returns no heading.
> - In either case calculate the block centre as `centre + Vec2::from_heading(h) × (r + C + BLOCK_RADIUS)`.

Also add to §2:

> Use `Vec2::dist` for point distances and `point_segment_dist` for point-to-segment distances. Apply the clearance tolerance by testing `distance ≥ required_clearance − 1e−9`.

This removes two avoidable sources of disagreement at numerical boundaries.

### U5 — MINOR — §10 overstates the right-of-way promise

The later scout does not invariably wait ten ticks. It must first be stopped, identify the other scout as its qualifying friend, be eligible to yield and remain outside escape mode.

**Replace the corridor bullet with**

> - Two scouts cannot pass in every corridor. When stopped by a qualifying friend earlier in the roster, a scout ordinarily waits ten ticks to let it manoeuvre. It cannot begin another wait for 60 ticks after starting one, and escape takes priority.

The other two new manager-facing bullets are good additions.

### U6 — MINOR — §8 and §9 should specify the lifetime of cancelled yields

The recorded last-yield tick and the current yield's end tick are separate state. Cancelling an escape-interrupted yield should leave no doubt about the cooldown.

**Add after §8 step 1**

> Ending or cancelling a yield clears its end tick and retains its last start tick. A scout in escape mode never continues a yield.

There is no need to add a previous-mode field to §9. Current mode and the presence of an active yield are sufficient.

## The other changes

- **§5 item 4:** Agreed. Testing the entire edge for coldness closes the case of two cold endpoints connected by a segment crossing a threat disc.
- **§6 Mode:** Agreed. `Recall` is always travelling. Its physical blockers remain applicable.
- **§4 item 6:** Agreed. The definition is independent of route selection because mode follows directly from the order and current threat set. Include every qualifying friend if several occupy the destination.
- **§7:** Agreed. The stopping sum includes the commanded movement, and the bisection terminates at adjacent representable endpoints. The explicit repeated-subtraction calculation governs floating-point evaluation.
- **§9:** Complete with U6. The stall tracker already contains the destination and target node. No previous route, previous threat set or cached distance field needs declaring.
- **§11 and §12:** Faithful to round 1. Keep both.

I would make U1–U4 before marking `scout-1` `[council]`. U5 and U6 are cheap enough to take in the same revision. I see no reason to reopen the navigation design or the six settled positions.