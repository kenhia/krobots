SCOUT SPEC DRAFT 1: REVISE

The overall design is sound. I would keep the grid, the two orders, the threat definition and the deterministic route selection. The principal defects are in the transitions between planning and movement. There are ordinary situations in which the scout can remain stationary indefinitely despite knowing a usable route.

## Findings

### S1 — BLOCKING — A scout can be trapped by its own open pad

§4 items 2 and 3 disagree when a friendly observer has previously seen a pad closed and nobody sees it open. The roster says the pad has opened, but the picture still records a closed disc. A scout deploying at its centre then has no clear start segment.

The friendly deployment schedule is authoritative. This also matters when returning home.

**Replace §4 items 2 and 3 with**

> 2. Every pad in its own roster whose scheduled deployment tick is greater than `t`, represented by its launch-pad disc. The roster schedule takes precedence over any observation of that pad.
> 3. Every recorded launch pad whose centre is absent from its own roster's pad centres and whose `seen_open` is absent, represented by its recorded disc.

The 6 m physical gap between closed pads is deliberately unusable at the 6 m planning radius. That is fine. The inward departure paths remain available.

### S2 — BLOCKING — The start and destination clearance rules can defeat the route

§6 admits the start connector and the final connector at radius 3 m, then requires 6 m clearance to select either as part of the aim.

For example, on Crossroads, take a scout at `(345,405)` and `D = (356,405)`, with rectangle 2 discovered. The destination clears the wall by 4 m. The nearest free node is `(345,405)`. The route appends `D`, but the aim remains the scout's own position. The stall rule eventually adds another obstruction.

The same problem occurs after contact with a wall or after adding a temporary block.

**Replace the start, end and aim rules in §6 with these amendments**

> A start candidate requires a clear segment from the scout's centre at radius `r`. In travelling mode this entire segment must also be cold.
>
> Before searching the grid, in travelling mode, use the single-point route `[D]` if the segment from the scout's centre to `D` is cold and clear at radius `r + C`, or if its length is at most `2G` and it is cold and clear at radius `r`.
>
> Append `D` under the existing end-point conditions only when `D` differs from `T`.
>
> For aim selection, test the segment to `P1` at radius `r`, the segment to an appended `D` at radius `r`, and the other segments at radius `r + C`. When the current centre itself lacks clearance `r + C`, use radius `r` for all these tests. In travelling mode every tested segment must be cold. Take the last point of the qualifying prefix.

The direct-route rule also removes much of the unnecessary planning work.

### S3 — BLOCKING — Arrival can override avoidance

A threat at `(335,465)` and a stationary scout at `(494.75,465)` give a separation of 159.75 m. The nearest start node `(495,465)` is cold and is also the escape target. The scout is within `ARRIVE` of it, so it commands zero forever while the threat remains stationary.

There is a second difficulty. A cold scout with no cold start connector enters escape mode and can deliberately travel into a threat disc to reach a cold node elsewhere.

**Replace the mode and arrival rules in §6 with**

> In `GoTo`, enter escape mode exactly when the current centre is hot. Otherwise use travelling mode. In travelling mode consider only start candidates with cold connecting segments. If there is no eligible start candidate and no direct route, command zero speed and zero turn.
>
> Arrival requires the final aim point to be within `ARRIVE`, the reported speed to be zero, and the current centre to be cold. In escape mode the ordinary arrival tolerance never excuses a hot position. If no cold node is reachable, the scout may stop at its selected maximum-separation point.

Keep the existing maximum-of-minimum-distance fallback for competing threats. It is simple and treats threats equally.

### S4 — BLOCKING — The corner-speed guarantee is false

§7's formula describes a continuous turn at constant speed. The engine turns in discrete increments and cannot instantly reduce speed.

At 3.5 m/tick, faced with a new 90° turn, the scout commands a corner limit of 0.9 m/tick. Its actual next speed is at least 3.2667. Its displacement along the old heading is already **3.121 m in that first tick**, exceeding the entire 3 m allowance.

The formula also permits acceleration during the turn as the remaining angle shrinks. It cannot establish the claimed bound even if the initial speed satisfies it.

For V0 I would cut the corner-speed and exit-speed machinery. The scout can turn in place and its aim selection already smooths a grid route.

**Replace §7 items 3 to 6 with**

> When `|δ| > ω`, command the limited turn and target speed zero. Braking follows the ordinary movement rules and may carry the scout forward while turning.
>
> Otherwise command the limited turn and choose the greatest speed `x` in `[0, min(vmax, v + a)]` for which
>
> `stop(x) = x + max(0,x−a) + max(0,x−2a) + … ≤ d`.
>
> The sum ends at its first zero term. If the chosen speed is below `v−a`, the ordinary braking limit applies. Reconsider the aim and speed on the next call.
>
> When the aim coincides with the scout's centre, command zero speed and zero turn. No clearance or arrival guarantee overrides the ordinary movement and collision rules.

This is deliberately conservative. The scout need not stop at every grid node because it aims past visible intermediate nodes.

### S5 — BLOCKING — Define the braking calculation numerically

The draft's stopping-distance sum for exit speed zero has the correct indexing. At maximum speed, braking starting on the next tick covers 24.5 m. Including a current 3.5 m movement gives 28 m.

The phrase “highest permitted candidate” still leaves independent implementations free to use different numerical searches. Their commands and replay hashes will differ.

**Add to §7**

> Evaluate `stop(x)` by accumulating `x`, then repeatedly replacing the remaining speed with `max(0, speed − a)` and accumulating it until zero. Use binary64 arithmetic in that order. If the upper candidate is permitted, use it. Otherwise bisect the interval from zero to the upper candidate, replacing its permitted lower or forbidden upper endpoint as appropriate. Stop when the calculated midpoint equals an endpoint and return the lower endpoint. Calculate each midpoint as `lo + (hi − lo) × 0.5`.

A faster implementation may use an equivalent calculation if it returns the identical value.

### S6 — BLOCKING — A temporary block can imprison its creator

The contact block's centre is 6 m ahead. Its radius is 3 m. The scout is exactly touching that imaginary obstacle, and lacks the 6 m planning clearance from it. Rounding can even leave its centre fractionally inside the physical-clearance test.

A stall block is worse. Its chosen route point can be less than 6 m away, including the scout's own position.

**Replace the placement rule in §8 with**

> Place a contact block `r + C + BLOCK_RADIUS` ahead along the current heading, using `Vec2::from_heading`. For a stall block use the direction to the current aim instead, at the same distance. If that direction is undefined, use the current heading. A new block therefore starts 9 m from the scout's centre. Its lifetime is `[t, t + BLOCK_TICKS)`.

This also removes the arbitrary dependence on the second route point, which the scout may have been aiming well beyond.

### S7 — BLOCKING — Stop detection mistakes a reboot for a collision

A scout can issue a positive command, be stunned that tick and return 150 ticks later with zero speed. §8 then concludes that it hit something and adds a block or yields.

**Replace the stopped definition with**

> The scout is stopped by an apparent obstruction on tick `t` exactly when its previous controller call was on tick `t−1`, that call requested positive target speed, and its current reported speed is exactly zero. The first call at deployment or after a gap in execution cannot establish an obstruction.

Add the previous call tick to §9. Retain the other state across reboot, expiring time-based entries against the current tick.

### S8 — BLOCKING — Recovery needs an execution order and a complete stall definition

The draft leaves several choices open. Does a newly added block affect this tick? Does a yield prevent escape? Does the stall timer run while stunned? What happens when `D` changes but `T` does not? Can a stall cause repeated replanning in one tick?

**Add at the beginning of §8**

> On each call, perform these operations in order.
>
> 1. Discard expired blocks. Determine the current order and threats. End an expired yield. Entering escape mode cancels a current yield.
> 2. Test for an apparent obstruction. Outside escape mode, apply the friendly right-of-way rule. If it does not start a yield, add one contact block. In escape mode add the contact block without yielding.
> 3. While yielding, command zero speed and zero turn. Otherwise plan using all current blocks, including any just added.
> 4. Update the stall tracker. If it triggers and no contact block was added on this call, add one stall block and plan once more. Do not test for another stall on this call.
> 5. Return the command and remember the call tick and whether its target speed was positive.

**Replace the stall paragraph with**

> Track progress only on consecutive travelling calls with a grid route, outside arrival and yield. Clear the tracker on any other call, on a gap in execution or on a change of destination or target node. The first eligible call establishes the current `cost(S)` and tick as the low. A strictly smaller cost replaces both. With no improvement at `t − low_tick ≥ STALL_TICKS`, trigger a stall and clear the tracker.

A direct route needs no grid-cost tracker. The stop rule still applies to it.

### S9 — BLOCKING — Right of way is incomplete

`View.team` includes the scout itself. The coincident bearing has no direction. The draft also leaves the no-friend case and the yield cooldown boundary implicit.

**Amend §8**

> Exclude the scout's own roster position. Consider only active friends with a defined bearing, centre distance at most `r + r_f + 1`, and absolute signed turn to that bearing at most `π/2`. A new yield is permitted if no yield has begun before or `t − last_yield_start ≥ BLOCK_TICKS`. A yield begun at `t` applies on `[t, t + YIELD_TICKS)`. In every stopped case that does not begin a yield, including the absence of a qualifying friend, add a contact block.

Two scouts cannot pass in every corridor. The lower-priority scout stopping for ten ticks gives the other an opportunity to detour. It does not create passing space. I would accept that limitation without adding reverse manoeuvres.

### S10 — BLOCKING — Round-block reconstruction needs one defined implementation

Three distinct floating-point points do not necessarily yield a usable circumcircle. A short arc can have a zero calculated determinant. There is also an existing representation edge case in `krobots-sim/src/sensing.rs:357–431`. A circle wholly within a square and internally tangent to just one side can produce a single full-turn arc with coincident endpoints. Its convex hull can then be merely a diameter.

Do not publish the parent circle. Ref-10 §4.4 explicitly preserves that distinction.

**Replace §4 item 1 with**

> Each discovered block is planned around independently, using the public `krobots-api` block-clearance helper. Only the geometry of that block within its discovery square participates. No inferred part outside the square is a blocker.

Before adopting this wording, specify and test the helper alongside the API. It should use a translated-coordinate circumcircle calculation, reject singular or non-finite reconstructions, use the longest usable chord with the stated tie rule, and provide a defined degenerate fallback. Split a full-turn arc into two semicircles in the observation representation, including the single-tangency case.

Test short arcs, isolated tangencies, multiple arcs, entirely enclosed circles and clipped polygons with redundant vertices. The existing `ConvexPolygon::new` deliberately refuses redundant collinear vertices.

### S11 — BLOCKING — Numerical conventions are incomplete

“No tolerance” is particularly troublesome for a scout resting at a contact the movement solver accepts within `1e-9 m`. Every outgoing segment can otherwise fail its start test.

**Add to §2**

> Use binary64 arithmetic and the public API's geometry, heading and signed-turn helpers. Use `Rect::centre` for the gate centre. Use Euclidean distance for all nearest and farthest comparisons. Equal calculated values are ties. Do not use pairwise approximate equality to order candidates.
>
> For geometric clearance only, a shortfall of at most `1e-9 m` counts as equality. The 160 m threat boundary, arrival, search radius, friendly distance and bearing tests use their stated inclusive boundaries without that tolerance. Evaluate an undirected segment's distance with endpoints in increasing `(x,y)` order.
>
> All path costs use integer arithmetic. The route tie order applies only to neighbours connected by an allowed edge.

The latter qualification matters because two allowed nodes need not have an allowed connecting edge.

### S12 — MINOR — The input whitelist omits data the algorithm uses

§1.2 needs the scout's own roster position, friendly design radii, enemy size-class radii and a precise choice of reboot time. All are available through `View`. There is no hidden-world dependency.

**Add to §1.2**

> Its own roster position, each friendly roster design's radius, the public catalogue's radius for each observed chassis size and `mechanics.params.reboot_ticks`.

**Amend §4 item 4**

> Use the ordinary configured reboot duration, currently 150 ticks, measured from the latest stunned observation. Do not infer the enemy's fitted recovery parts or actual return tick.

This is a conservative memory of an obstruction. An enemy with fast boot can already have moved away.

### S13 — MINOR — A friend occupying the destination should not cause repeated collisions

An active friend sitting at `D` will cause a cycle of collisions, yields and expiring blocks. This is especially likely when several scouts are recalled to the same gate centre.

**Add to §6**

> In travelling mode, if an active friend other than the scout occupies the destination, meaning its centre is at most `r + r_f` from `D`, treat that friend's reported footprint as a blocker for this call. Reconsider it on every call.

This gives recalled scouts somewhere to gather. I would leave general moving-traffic prediction out.

### S14 — MINOR — Complete the replay and caching contract

§9 is close. S7 and S8 require two additional values.

**Add to §9**

> Declare the previous call tick and the destination associated with the stall tracker. Represent absent state explicitly. Declare coordinates by their binary64 bits, tick values as integers and block entries in insertion order with their count.
>
> Cached geometry, graph data and search results may be omitted from replay state only when discarding every cache before any call would leave that call's command and resulting declared state identical. A cache is private to one controller instance.

“Evaluated afresh” is a safe contract in that form. It does not require actually repeating equivalent work.

### S15 — MINOR — The manager's summary promises too much

§10's 22 m guarantee is unsupported. The figure is `2(r+C)+G`, adequate for a straight axis-aligned gap under favourable conditions. It establishes neither general grid connectivity nor successful steering. The validator uses a different grid and removes temporary obstructions.

The default scout can leave its pad under avoidance. `Recall` still plans around stunned enemies. An unreachable destination selects a grid approximation, and a shortest grid escape need not be the shortest physical escape.

**Replace §10 with**

> - Without a coach order the scout attempts to stay at its deployment pad. It still avoids recently observed active enemies.
> - It uses the team's discovered geometry and treats unknown ground as open. While protected it can use the team picture but cannot itself sense.
> - It prefers routes with 3 m of spare clearance beyond its footprint. Grid alignment, traffic and incomplete discovery can prevent it using a physically passable gap.
> - When the destination cannot be reached by its planner, it selects the nearest reachable permitted grid node and reconsiders the destination on subsequent calls.
> - Under `GoTo` it attempts to stay at least 160 m from recently observed active enemies. It can be driven away, trapped or caught. An enemy position ceases to count at observation age 20 unless refreshed.
> - `Recall` suppresses keep-away. Physical obstructions still apply.
> - A collision costs time and does not cost integrity. The scout makes no promise of eventual arrival.

Herding is a legitimate weakness of the product. A manager can use `Recall` to override it. I would retain the exact age-20 transition and the exact 160 m boundary without adding hidden persistence or hysteresis in this version.

### S16 — MINOR — Full-grid replanning is too expensive as the normal execution path

Crossroads has **12,600 nodes and 49,712 undirected candidate edges** before clearance checks. Ten scouts deployed first and surviving a full segment make 59,910 calls per team. One full node traversal per call is approximately **755 million node visits per team**, before checking edges, threats or obstacles.

That arithmetic is sufficient to reject unconditional full-grid searches as the intended implementation. Actual runtime needs measurement.

Keep §6 as the mathematical definition, with these implementation notes.

> Implementations may precompute grid adjacency, update clearance locally when blockers change, reuse unchanged connected components and distance fields, and terminate searches once the specified target and route are determined. Search enumeration order must never replace the specified target and route tie rules.

The direct-route shortcut in S2 is the first optimisation. After that, cache static clearance, overlay changing threats and temporary blocks, and reuse a reverse distance field when the permitted graph and target are unchanged. A bounded shortest-path search can stop once it has established the required costs.

Require a comparison against an uncached implementation, including declared replay state. Benchmark ten scouts per team before committing to any finer grid.

## Positions on §11

| Point | Position |
|---|---|
| **1. Grid and clearance** | Keep **10 m and 3 m** for V0. Remove the unconditional gap guarantee. |
| **2. Round blocks** | Public API clearance helper. Preserve clipped observations and fix the full-turn representation edge case. |
| **3. Stunned friends** | Agree with the draft. Leave them to collision recovery. A remembered pre-stun position is already stale by the movement step preceding the stun. |
| **4. Temporary blocks and stalls** | Keep **60/60/10 ticks** initially, with the placement, ordering and reset changes above. Tune from failed journeys. |
| **5. Publication** | Publish the versioned specification beside the source. Keep the council drafts and reviews under `sprints/planning/scout-controller/`. Have one authoritative published copy, with links to it. |
| **6. Source location** | Agree with a separate `krobots-scout` crate depending solely on `krobots-api`, constructed by `krobots-sim`. The team factory must never be asked to construct an XS controller. |

## Minimum acceptance cases

Before accepting the implementation I would require focused tests for the following.

- Deployment on a previously observed closed friendly pad, with later pads still closed.
- The 4 m-clear destination in S2, departure from wall contact, and a genuinely unreachable destination.
- Straight-line braking from maximum speed, a reversal of destination and a newly required right-angle turn.
- The 159.75 m example, exact 160 m, observation ages 19 and 20, reacquisition, two competing threats and a completely hot reachable component.
- Head-on friendly traffic, an occupied recall destination, a stun between calls, and a stall coinciding with an obstruction.
- Cached and uncached commands and replay declarations under reordered storage, with no random draws and identical behaviour across team programs.

## Matters for Ken

None requires a new ruling from Ken. These are choices within the versioned navigation contract he has already delegated to the council.

I would particularly resist adding exploration, threat prediction, cooperative path reservations or a more sophisticated steering model to this version. A manager buying the 30 cr scout should get a predictable mobile sensor that follows orders, attempts to stay safe and can recover from ordinary obstructions. The choices about where to scout and when to risk it belong to the coach.