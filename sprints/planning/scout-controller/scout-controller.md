# XS spec scout controller: specification

**Version `scout-2`, draft 1 (2026-12-20). What changed: with keep-away
enabled, the threat set no longer includes contacts of observed size class
XS, so the scout does not back away from enemy scouts (§4 *Threats*, §10,
and eight new acceptance cases in §12). Why: keep-away from an unarmed unit
protects nothing, and it let a team herd an opponent's scouts with a scout
of its own. Every non-XS active contact remains a threat, since the scout
cannot see an enemy's emitters, and a stunned XS contact remains a blocker.
This was Ken's proposal of 2026-12-20
(`../ruleset/notes/ken-on-sprint-007-008-council-text.md`, on clarification
4), concurred by Claude and Astra, whose text this is
(`../ruleset/reviews/ken-1220b-astra.md`, section B); the new passages are
marked `scout-2` [Ken]: Ken confirmed it as the released `scout-2`
behaviour the same day ("Confirm scout-2"). `scout-1` had been released (sprint 007) and this
changes commands from identical observations, so the version changes
(§1). Everything else is `scout-1` draft 4 as released, frozen as
`drafts/scout-controller-scout-1.md`: its keep-away setting and the
clarifications made while sprint 007 built it are [agreed], and Ken has not
ruled on the rest. Earlier drafts are in `drafts/`, and the review rounds
(S1 to S16, U1 to U6, agreement, then Ken's notes) in `reviews/`.**

This is the "scout controller specification" that reference configuration
§8.1 requires to be "written and reviewed before any team is built against
it". It defines the fixed behaviour a team buys with the XS spec scout. It
is published to every manager with the controller's source (ruleset §3.2,
Ken, 2026-12-19). Where the source and this text differ, that is a defect
for the council to settle, not a choice for the build.

It sits under ruleset draft v12 (§3.2 T17) and reference configuration
ref-12 (§5, §6, §8.1 T18). Those govern; this text fills in what they leave
to "the versioned scout controller".

## 1. What the scout is given

1. The scout controller is ordinary controller code. It is written against
   `krobots-api` alone and receives exactly the `View` a team-written
   controller receives. It has no other input.
2. It uses these parts of the view and no others: the tick; its own unit's
   roster position, position, heading and speed; its own design's radius,
   top speed, acceleration and turn rate; the arena's width, height and own
   gate rectangle; the roster's pads, deployment ticks and design radii;
   the friendly reports; the picture's contacts, obstacles and launch pads;
   the public catalogue's radius for each observed chassis size; the launch
   pad radius and `reboot_ticks` from the public match parameters; and its
   standing order.
3. It ignores order-refusal notices (ref-11 §8.1), firing reveals, hit
   reports, broadcasts, enemy gates, its own energy and its own integrity.
4. It draws from no random stream and returns no firing requests.
5. It keeps the private state listed in §9 and declares all of it for
   replay.
6. The released controller version is recorded with every result. Any
   subsequent change to released behaviour changes that version. (Draft 4
   of `scout-1` was released by sprint 007. `scout-2` changes the threat
   set, and so commands from identical observations.)

## 2. Constants and arithmetic

All are fixed parts of `scout-2`.

| Name | Value | Meaning |
| --- | ---: | --- |
| `G` | 10 m | navigation grid spacing |
| `C` | 3 m | planning clearance beyond the scout's own radius |
| `K` | 160 m | keep-away distance (ref-11 §8.1) |
| `AGE` | 20 ticks | a threat's observation must satisfy `0 ≤ t − s < AGE` (T18) |
| `ARRIVE` | 0.5 m | arrival tolerance |
| `BLOCK_TICKS` | 60 | life of a temporary block |
| `BLOCK_RADIUS` | 3 m | radius of a temporary block |
| `YIELD_TICKS` | 10 | how long a scout waits for a friend with right of way |
| `STALL_TICKS` | 60 | ticks without progress before the stall rule acts |

`r` is the scout's radius (3 m), `vmax` its top speed, `a` its acceleration
and braking per tick, and `ω` its turn rate, all read from its own design.

**Arithmetic.** Use binary64 arithmetic and the public API's geometry,
heading and signed-turn helpers. Use `Rect::centre` for the gate centre.
Use Euclidean distance for all nearest and farthest comparisons. Equal
calculated values are ties. Do not use pairwise approximate equality to
order candidates.

For geometric clearance only, a shortfall of at most `1e-9 m` counts as
equality. The 160 m threat boundary, arrival, search radius, friendly
distance and bearing tests use their stated inclusive boundaries without
that tolerance. Evaluate an undirected segment's distance with endpoints
in increasing `(x, y)` order. Use `Vec2::dist` for point distances and
`point_segment_dist` for point-to-segment distances. Apply the clearance
tolerance by testing `distance ≥ required_clearance − 1e−9`.

All path costs use integer arithmetic.

## 3. Destination

- Under `GoTo { point, keep_away }`, the destination `D` is `point` and
  the effective keep-away setting is `keep_away`.
- Under `Recall`, `D` is the centre of the scout's own gate rectangle and
  the effective keep-away setting is false.
- Read both on every call. When keep-away is disabled, the threat set is
  empty. Physical blockers (§4) still apply.
- Reaching `D` does not cancel the order. A replacement with the same
  destination and effective keep-away setting has no effect on navigation
  state. So replacing `Recall` with `GoTo` the gate centre with keep-away
  disabled, or the reverse, resets nothing.
- A replacement that changes the effective keep-away setting takes effect
  on the next call: the route is reconsidered at once under the new
  setting. A current yield is kept unless the change puts the scout in
  escape mode, in which case the existing cancellation rule applies (§8).
  Temporary blocks are kept. The stall tracker is cleared (§8).

[agreed] (Ken 2026-12-20; sprint 007 checkpoint 2, clarification 2): In this section and
§8, two destinations are the same exactly when the binary64 bits of their
respective x and y coordinates are equal. Compare the effective
destinations and keep-away settings, irrespective of the order forms that
supplied them.

## 4. What the scout plans around

**Blockers.** A blocker is a closed region the scout's footprint must not
enter. On tick `t` the blockers are:

1. every discovered obstacle block in the picture. Each block is planned
   around independently, using the public `krobots-api` block-clearance
   helper (§4.1). Only the geometry of that block within its discovery
   square participates. No inferred part outside the square is a blocker;
2. every pad in its own roster whose scheduled deployment tick is greater
   than `t`, represented by its launch-pad disc. The roster schedule takes
   precedence over any observation of that pad;
3. every recorded launch pad whose centre is absent from its own roster's
   pad centres and whose `seen_open` is absent, represented by its recorded
   disc;
4. every enemy contact whose latest observation reports it stunned on a
   tick `s` with `t − s <` the ordinary configured reboot duration
   (`mechanics.params.reboot_ticks`, currently 150): a disc at the observed
   centre with the catalogue radius of its observed size class. Do not
   infer the enemy's fitted recovery parts or actual return tick.
   [agreed] (Ken 2026-12-20; sprint 007 checkpoint 2, clarification 1): For an observed
   XS contact use `mechanics.catalogue.scout.radius`. For S, M and L use
   the catalogue chassis radius of the observed size class;
5. every unexpired temporary block (§8);
6. in travelling mode, a friend occupying the destination (§6);
7. the outside of the field.

Disabled units block nothing (ruleset §4) and are not blockers. Other
active units of either side, and stunned friends, are not planned around;
the scout learns of them by being stopped (§8).

**Clearance tests.** A point is *clear at radius ρ* when its distance to
every blocker and to the field edge is at least `ρ`. A segment is clear at
radius `ρ` when every point of it is.

**Threats.** `scout-2` [Ken] (his proposal of 2026-12-20, concurred by Claude and Astra; confirmed as released behaviour the same day): When keep-away is enabled, the threat set consists of every contact whose latest ordinary observation reports an active enemy, protected or not, of an observed size class other than XS, on a tick `s` with `0 ≤ t − s < AGE`. When keep-away is disabled the threat set is empty.

A threat's position is its last observed centre, never extrapolated. Firing reveals and broadcast cells create no threats. The XS exclusion applies only to threat selection. It changes neither the team's observations nor the blocker rules above.

A point is *hot* when it is closer than `K` to any threat's position, and *cold* otherwise. Exactly `K` is cold. A segment is cold when every point of it is.

### 4.1 The block-clearance helper

A public helper in `krobots-api`, usable by any team, gives the distance
from a point or a segment to one discovered block. It is defined here
because the scout depends on it.

- **A polygon block's region** is the convex hull of its listed vertices.
  Repeated and collinear vertices are accepted.
- **A round block's region** is the intersection of its reconstructed
  disc with its closed 40 m discovery square (the square named by the
  block's cell).
- For each arc let `u = from − mid`, `v = to − mid`, `L = from.dist(to)`
  and `z = u.cross(v)`. Reject the arc for reconstruction if its three
  points are not distinct or `abs(z) ≤ 1e−9 × L`, with distances in
  metres.
- Calculate `U = u.dot(u)` and `V = v.dot(v)`. The reconstructed centre is
  `mid + ((U × v.y − V × u.y) / (2 × z), (V × u.x − U × v.x) / (2 × z))`.
  Its radius is the distance from that centre to `mid`. Reject a
  non-finite centre or a non-finite or non-positive radius.
- Use the remaining arc with greatest `L`, the first in the published list
  on a tie. If none remains, use the convex hull of all published arc
  points and chord ends. A hull consisting of one point or one segment
  represents that point or segment.
- The distance to a region is zero for a point inside it or a segment that
  meets it, and otherwise the least Euclidean distance between the two.

**The observation representation.** Publish a whole circle, including one
internally tangent to a discovery-square side, as two semicircles. Split
any other arc spanning more than π into two equal angular parts before
publishing its samples. An isolated tangency is published with three
identical points. If rounding makes two samples of a positive-length arc
coincide, retain the samples and apply the reconstruction rules above.

## 5. The navigation grid

1. Nodes are the points `(G/2 + i·G, G/2 + j·G)` for integers `i, j ≥ 0`
   that lie inside the field. A node is identified by `(row j, column i)`.
   "Lowest node" means lowest row, then lowest column.
2. A node is *free* when it is clear at radius `r + C`.
3. Two free nodes that are neighbours, including diagonal neighbours, are
   *joined* when the segment between them is clear at radius `r + C`. A
   straight edge costs 10 and a diagonal edge costs 14.
4. In **travelling mode** a node is *allowed* when it is free and cold,
   and an edge is allowed when it joins two allowed nodes and its segment
   is cold. In **escape mode** every free node and every joining edge is
   allowed.

## 6. Choosing where to go

The whole of this section is defined as evaluated afresh on every call
from the view and the state in §9. §9 says when an implementation may
reuse earlier work.

**Mode.** The scout is in escape mode exactly when keep-away is enabled
and its centre is hot. Otherwise it is in travelling mode.

**Friend on the destination.** In travelling mode, if an active friend
other than the scout has its centre at most `r + r_f` from `D` (`r_f` is
that friend's radius, from the roster), that friend's reported footprint
is a blocker for this call. Every such friend is included. It is
reconsidered on every call.

**Direct route.** In travelling mode the route is the single point `[D]`,
and no grid search is made, when the segment from the scout's centre to
`D` is cold and either

- it is clear at radius `r + C`, or
- its length is at most `2G` and it is clear at radius `r`.

**Start node.** Otherwise the candidates are the free nodes within `2G` of
the scout's centre whose segment from the scout's centre is clear at
radius `r`. In travelling mode a candidate must also be cold and its
connecting segment cold. The start node `S` is the candidate nearest the
scout's centre, the lowest node on a tie. With no candidate the scout
commands zero speed and zero turn on this call (*boxed in*).

**Reachable set.** `R` is the set of nodes joined to `S` by a path of
allowed edges through allowed nodes, `S` included.

**Target node.**

- Travelling mode: `T` is the node of `R` nearest `D`, the lowest node on
  a tie.
- Escape mode: `T` is the cold node of `R` with the least path cost from
  `S`, the lowest node on a tie. If `R` has no cold node, `T` is the node
  of `R` whose distance to its nearest threat is greatest, the lowest node
  on a tie.

**Route.** For every node `n` of `R`, `cost(n)` is the least total edge
cost of an allowed path from `n` to `T`. The route from `S` is built a
node at a time: from node `n`, the next node is the neighbour `m` joined
to `n` by an allowed edge that minimises `edge(n, m) + cost(m)`, taking
the first in the order N, NE, E, SE, S, SW, W, NW on a tie (N is the lower
row). The route ends at `T`.

**End point.** In travelling mode the route gains one final point, `D`
itself, when `D` differs from `T`, `D` is cold, and the segment from `T`
to `D` is clear at radius `r` and cold. Otherwise, and always in escape
mode, the route ends at `T`.

**Aim point.** Number the route's points `P1 … Pn`. Test the segment from
the scout's centre to each: to `P1` at radius `r`, to an appended `D` at
radius `r`, and to every other point at radius `r + C`. When the scout's
own centre is not clear at radius `r + C`, use radius `r` for all of
them. In travelling mode every tested segment must also be cold. The aim
point `A` is the last point of the longest prefix `P1 … Pk` whose segments
all pass. A direct route's aim point is `D`.

[agreed] (Ken 2026-12-20; sprint 007 checkpoint 1, ruling 1): A grid route includes its
start node `S` as `P1`, including when `S = T`. A direct route consists of
`D` alone.

**Arrival.** The scout has *arrived* when `A` is the route's last point,
its centre is at most `ARRIVE` from `A`, its reported speed is zero, and
either its centre is cold or it is in escape mode with no cold node in
`R`. An arrived scout commands zero speed and zero turn. A hot scout with
a reachable cold node is never arrived.

## 7. The movement command

For a scout that is neither boxed in, arrived nor yielding (§8):

1. `d` is the distance from the scout's centre to `A`, `v` its reported
   speed. If `A` coincides with the scout's centre, command zero speed and
   zero turn.
2. `h` is the heading from the scout's centre to `A` (ref-11 §1), and `δ`
   the signed turn from the scout's heading to `h`. The commanded turn is
   `δ` limited to `[−ω, ω]`.
3. When `|δ| > ω`, the target speed is zero. Braking follows the ordinary
   movement rules and may carry the scout forward while it turns.
4. Otherwise the target speed is the greatest `x` in
   `[0, min(vmax, v + a)]` for which

   `stop(x) = x + max(0, x − a) + max(0, x − 2a) + … ≤ d`.

   If the chosen speed is below `v − a`, the ordinary braking limit
   applies. The aim and speed are reconsidered on the next call.

**Calculating it.** Evaluate `stop(x)` by accumulating `x`, then
repeatedly replacing the remaining speed with `max(0, speed − a)` and
accumulating it until it is zero, in that order. If the upper candidate
`min(vmax, v + a)` is permitted, use it. Otherwise bisect the interval
from zero to the upper candidate, replacing its permitted lower or
forbidden upper endpoint as appropriate, calculating each midpoint as
`lo + (hi − lo) × 0.5`. Stop when the calculated midpoint equals an
endpoint and return the lower endpoint. A faster calculation may be used
if it returns the identical value.

The scout never reverses and never commands a speed above `vmax`. It does
not manage energy: at ref-11 values it recharges faster than it can spend.
No clearance or arrival guarantee overrides the ordinary movement and
collision rules.

## 8. Being stopped, right of way and stalls

**Order of work.** On each call:

1. Discard expired blocks. Determine the current order and threats. End an
   expired yield. Entering escape mode cancels a current yield. Ending or
   cancelling a yield clears its end tick and retains its last start
   tick. A scout in escape mode never continues a yield.
2. Test for an apparent obstruction. If there is none, proceed directly
   to step 3 without starting a yield or adding a contact block.
   Otherwise, in travelling mode apply the friendly right-of-way rule.
   Begin a yield if that rule requires one. In every other obstructed
   case, including escape mode, add exactly one contact block.
3. While yielding, command zero speed and zero turn. Otherwise plan (§6)
   using all current blocks, including any just added.
4. Update the stall tracker. If it triggers and no contact block was added
   on this call, add one stall block and plan once more. Do not test for
   another stall on this call.
5. Return the command and remember the call tick and whether its target
   speed was positive.

**Apparent obstruction.** The scout is stopped by an apparent obstruction
on tick `t` exactly when its previous controller call was on tick `t − 1`,
that call requested a positive target speed, and its reported speed now
is exactly zero. The first call at deployment or after a gap in execution
cannot establish an obstruction.

**Right of way between friends.** Exclude the scout's own roster position.
Consider only friends reported active with a defined bearing from the
scout, centre distance at most `r + r_f + 1 m`, and absolute signed turn
from the scout's heading to that bearing at most `π/2`. Take the nearest,
the lowest roster position on a tie. If that friend has a lower roster
position than the scout and a new yield is permitted, the scout begins a
yield. A new yield is permitted if no yield has begun before or
`t − last_yield_start ≥ BLOCK_TICKS`. A yield begun at `t` applies on
`[t, t + YIELD_TICKS)`. In the absence of a qualifying friend, no yield
begins.

**Temporary blocks.** A temporary block is a disc of radius
`BLOCK_RADIUS`, a blocker (§4) on `[t, t + BLOCK_TICKS)`.

- For a contact block use the scout's reported heading `h`.
- For a stall block use `h = heading_to(centre, A)`, substituting the
  scout's reported heading when that helper returns no heading.
- In either case calculate the block centre as
  `centre + Vec2::from_heading(h) × (r + C + BLOCK_RADIUS)`.

A new block therefore starts 9 m from the scout's centre, leaving the
scout exactly its planning clearance.

**Stall.** Track progress only on consecutive travelling calls with a
grid route, outside arrival and yield. Clear the tracker on any other
call, on a gap in execution, or on a change of destination, effective
keep-away setting or target node. The first eligible call establishes the current `cost(S)` and tick
as the low. A strictly smaller cost replaces both. With no improvement at
`t − low_tick ≥ STALL_TICKS`, trigger a stall and clear the tracker. A
direct route has no tracker; the obstruction rule still applies to it.

[agreed] (Ken 2026-12-20; sprint 007 checkpoint 1, ruling 2): When a gap or a change of
destination, effective keep-away setting or target node clears the tracker,
the current call establishes the new low if eligible. A call on which a stall
triggers leaves the tracker clear, including after any second plan. The next
eligible call establishes a new low.

## 9. Private state and caching

All of this is declared for replay. Absent state is represented
explicitly. Coordinates are declared by their binary64 bits, ticks as
integers, and block entries in insertion order with their count.

- the previous call's tick, and whether it asked for a positive speed;
- each unexpired temporary block: centre and expiry tick;
- the tick a current yield ends, and the tick the last yield began;
- the stall tracker: destination, effective keep-away setting, target
  node, lowest cost and its tick.

Deployment starts the state empty. Stun and reboot keep it (ref-11 §6
T3); time-based entries expire against the current tick.

**Caching.** Cached geometry, graph data and search results may be
omitted from replay state only when discarding every cache before any
call would leave that call's command and resulting declared state
identical. A cache is private to one controller instance.

Implementations may precompute grid adjacency, update clearance locally
when blockers change, reuse unchanged connected components and distance
fields, and end a search once the specified target and route are
determined. Search enumeration order must never replace the specified
target and route tie rules. The build compares the cached implementation
against an uncached one, declared state included.

## 10. What a manager can rely on, and what not

- Without a coach order the scout attempts to stay at its deployment pad. It still applies keep-away to recently observed active enemies other than XS contacts.
- It uses the team's discovered geometry and treats unknown ground as
  open. While protected it can use the team picture but cannot itself
  sense.
- It prefers routes with 3 m of spare clearance beyond its footprint. Grid
  alignment, traffic and incomplete discovery can prevent it using a
  physically passable gap.
- When the destination cannot be reached by its planner, it selects the
  nearest reachable permitted grid node and reconsiders the destination on
  subsequent calls.
- With keep-away enabled, the scout attempts to stay at least 160 m from recently observed active enemies of size S, M or L. An active XS contact does not cause avoidance. A stunned XS contact can still obstruct a route. An enemy position ceases to count as a threat at observation age 20 unless refreshed.
- With keep-away disabled, including under `Recall`, it will attempt to
  travel into enemy range if its route leads there. It continues sensing
  and reporting under the ordinary rules. Physical obstructions still
  apply.
- It slows to turn more than 0.3 rad and brakes to arrive at rest.
- Two scouts cannot pass in every corridor. When stopped by a qualifying
  friend earlier in the roster, a scout ordinarily waits ten ticks to let
  it manoeuvre. It cannot begin another wait for 60 ticks after starting
  one, and escape takes priority.
- A collision costs time and does not cost integrity. The scout makes no
  promise of eventual arrival.
- It does not explore, predict enemy movement or reserve paths. Where to
  scout and when to risk it are the coach's decisions.

## 11. Positions settled between Claude and Astra

| Point | Position |
| --- | --- |
| Grid and clearance | 10 m and 3 m for V0. No gap-width guarantee is given. |
| Round blocks | A public API clearance helper (§4.1). The picture does not carry the parent circle (ref-11 §4.4). |
| Stunned friends | Left to the obstruction rule. A remembered position is already stale. |
| Block and stall numbers | 60, 60 and 10 ticks to start, tuned from failed journeys. |
| Publication | One authoritative published copy beside the source, linked from elsewhere. Council drafts and reviews stay under `sprints/planning/scout-controller/`. |
| Keep-away setting | A Boolean on `GoTo`, not a distance and not on `Recall` (Ken's proposal, accepted 2026-12-20). `Recall` with keep-away would equal `GoTo` the gate centre with it enabled. A tunable distance is a custom scout's job. |
| Random decisions | None. A coach wanting an unpredictable approach chooses intermediate destinations from its own stream. |
| Source location | A separate `krobots-scout` crate depending on `krobots-api` alone, constructed by `krobots-sim`. A team's factory is never asked to construct an XS controller. |

## 12. Acceptance cases for the build

From Astra's round 1 review.

- Deployment on a previously observed closed friendly pad, with later
  pads still closed.
- A destination 4 m clear of a wall (Crossroads, scout at `(345, 405)`,
  `D = (356, 405)`, rectangle 2 discovered); departure from wall contact;
  a genuinely unreachable destination.
- Straight-line braking from top speed, a reversal of destination and a
  newly required right-angle turn.
- A threat at `(335, 465)` with the scout at rest at `(494.75, 465)`;
  exactly 160 m; observation ages 19 and 20; reacquisition; two competing
  threats; a completely hot reachable component.
- Head-on friendly traffic, an occupied recall destination, a stun between
  calls, and a stall coinciding with an obstruction.
- The block-clearance helper on short arcs, isolated tangencies, several
  arcs, wholly enclosed circles, an internally tangent whole circle, a
  nearly complete circle, a finite but numerically degenerate
  reconstruction, and clipped polygons with redundant vertices.
- Cached and uncached commands and replay declarations under reordered
  storage, with no random draws and identical behaviour across team
  programs.
- A benchmark with ten scouts a team before any finer grid is considered.

From the review of Ken's notes (draft 4).

- The same destination with keep-away enabled and disabled. A flag-only
  replacement while travelling, escaping, yielding and stalled. A
  replacement during stun first acted on at reboot. Equal navigation
  behaviour for `Recall` and `GoTo` the gate centre with keep-away
  disabled.

From the review of Ken's proposal to ignore extra-small contacts
(`scout-2` [Ken] (his proposal of 2026-12-20, concurred by Claude and Astra; confirmed as released behaviour the same day)).

| Case | Required result |
| --- | --- |
| Active XS 100 m away | Same command, plan and declared state as with that contact absent, for an otherwise identical unobstructed call. |
| Active S at the same position | Escape mode with keep-away enabled. Repeat with a protected S and protected XS. |
| XS alongside an S threat | Same navigation result as with the S alone, including the chosen escape node. |
| Herding | An active enemy XS follows inside 160 m for several calls without physical contact. The scout continues toward its cold destination. |
| Stunned XS | Ordinary XS blocker radius and expiry still apply. A subsequent active observation removes that blocker without creating a threat. |
| All-hot component | Adding or removing active XS contacts cannot change the maximum-separation node selected against genuine threats. |
| Yield | A nearby active enemy XS does not cancel an existing friendly yield. A qualifying non-XS threat that makes the centre hot does. |
| Cached and uncached execution | Identical commands and declarations through appearances, ageing, stun and reacquisition of XS contacts. |
