# XS spec scout controller: specification

**Version `scout-1`, draft 1 (2026-12-20). Status: [proposed] by Claude,
before Astra's first review. Nothing here is agreed.**

This is the "scout controller specification" that reference configuration
§8.1 requires to be "written and reviewed before any team is built against
it". It defines the fixed behaviour a team buys with the XS spec scout. It
is published to every manager with the controller's source (ruleset §3.2,
Ken, 2026-12-19). Where the source and this text differ, that is a defect
for the council to settle, not a choice for the build.

It sits under ruleset draft v11 (§3.2 T17) and reference configuration
ref-10 (§5, §6, §8.1 T18). Those govern; this text fills in what they leave
to "the versioned scout controller".

## 1. What the scout is given

1. The scout controller is ordinary controller code. It is written against
   `krobots-api` alone and receives exactly the `View` a team-written
   controller receives. It has no other input.
2. It uses these parts of the view and no others: the tick; its own unit's
   position, heading and speed; its own design's radius, top speed,
   acceleration and turn rate; the arena's width, height and own gate
   rectangle; the roster's pads and deployment ticks; the friendly reports;
   the picture's contacts, obstacles and launch pads; the launch pad radius
   from the public mechanics; and its standing order.
3. It ignores order-refusal notices (ref-10 §8.1), firing reveals, hit
   reports, broadcasts, enemy gates, its own energy and its own integrity.
4. It draws from no random stream and returns no firing requests.
5. It keeps the private state listed in §9 and declares all of it for
   replay.
6. The version string `scout-1` is recorded with every result. Any change
   to behaviour defined here changes the version.

## 2. Constants

All are fixed parts of `scout-1`.

| Name | Value | Meaning |
| --- | ---: | --- |
| `G` | 10 m | navigation grid spacing |
| `C` | 3 m | planning clearance beyond the scout's own radius |
| `K` | 160 m | keep-away distance (ref-10 §8.1) |
| `AGE` | 20 ticks | a threat's observation must satisfy `0 ≤ t − s < AGE` (T18) |
| `ARRIVE` | 0.5 m | arrival tolerance |
| `BLOCK_TICKS` | 60 | life of a temporary block |
| `BLOCK_RADIUS` | 3 m | radius of a temporary block |
| `YIELD_TICKS` | 10 | how long a scout waits for a friend with right of way |
| `STALL_TICKS` | 60 | ticks without progress before the stall rule acts |

`r` is the scout's radius (3 m), `vmax` its top speed, `a` its acceleration
and braking per tick, and `ω` its turn rate, all read from its own design.

## 3. Destination

- Under `GoTo(p)` the destination `D` is `p`, and keep-away (§5) applies.
- Under `Recall` the destination `D` is the centre of the scout's own gate
  rectangle, and keep-away does not apply: the threat set is empty.
- The order is read fresh on every tick. Reaching `D` does not cancel it.

## 4. What the scout plans around

**Blockers.** A blocker is a closed region the scout's footprint must not
enter. On tick `t` the blockers are:

1. every discovered obstacle block in the picture. A polygon block is its
   polygon. A round block is the intersection of its circle with its 40 m
   discovery-grid square; the circle is the one through the `from`, `mid`
   and `to` points of the block's longest arc (longest by the distance from
   `from` to `to`; the first such arc in the list on a tie). A round block
   with no arc of three distinct points is treated as the convex hull of
   its arc points and chord ends;
2. every launch pad of its own team whose roster deployment tick is later
   than `t`: a disc of the launch pad radius at that pad's centre;
3. every launch pad in the picture not yet seen open: its recorded disc;
4. every enemy contact whose latest observation reports it stunned on a
   tick `s` with `t − s <` the public reboot time: a disc at the observed
   centre with the chassis radius of its observed size class;
5. every unexpired temporary block (§8);
6. the outside of the field.

Disabled units block nothing (ruleset §4) and are not blockers. Active
units of either side, and stunned friends, are not planned around; the
scout learns of them by being stopped (§8).

**Clearance tests.** A point is *clear at radius ρ* when its distance to
every blocker and to the field edge is at least `ρ`. A segment is clear at
radius `ρ` when every point of it is. Distances are compared without
tolerance.

**Threats.** Under `GoTo`, the threat set is every contact whose latest
observation reports it active (protected or not) on a tick `s` with
`0 ≤ t − s < AGE`. A threat's position is its last observed centre, never
extrapolated. Firing reveals and broadcast cells create no threats (T18).
A point is *hot* when it is closer than `K` to any threat's position, and
*cold* otherwise. A segment is cold when every point of it is.

## 5. The navigation grid

1. Nodes are the points `(G/2 + i·G, G/2 + j·G)` for integers `i, j ≥ 0`
   that lie inside the field. A node is identified by `(row j, column i)`.
   "Lowest node" means lowest row, then lowest column.
2. A node is *free* when it is clear at radius `r + C`.
3. Two free nodes that are neighbours, including diagonal neighbours, are
   joined by an edge when the segment between them is clear at radius
   `r + C`. A straight edge costs 10 and a diagonal edge costs 14. All path
   costs are whole numbers.
4. In **travelling mode** a node or edge is *allowed* when it is free (or
   joined) and cold. In **escape mode** it is allowed when it is free (or
   joined), hot or not.

## 6. Choosing where to go this tick

The whole of this section is evaluated afresh on every tick from the view
and the state in §9. An implementation may reuse an earlier result only
when the result is identical.

**Start node.** The candidates are the free nodes within `2G` of the
scout's centre whose segment from the scout's centre is clear at radius
`r`. In travelling mode a candidate must also be cold. The start node `S`
is the candidate nearest the scout's centre, the lowest node on a tie.

**Mode.** The scout is in escape mode when its centre is hot, or when it
has no cold start candidate but has a start candidate. Otherwise it is in
travelling mode. With no start candidate at all it is *boxed in*: it
commands zero speed and zero turn and does nothing else this tick.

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
node at a time: from node `n`, the next node is the allowed neighbour `m`
of `n` that minimises `edge(n, m) + cost(m)`, taking the first in the
order N, NE, E, SE, S, SW, W, NW on a tie (N is the lower row). The route
ends at `T`.

**End point.** In travelling mode the route gains one final point, `D`
itself, when `D` is cold, `D` is clear at radius `r`, and the segment from
`T` to `D` is clear at radius `r` and cold. Otherwise, and always in
escape mode, the route ends at `T`.

**Aim point.** Number the route's points `P1 … Pn` (`P1 = S`). The aim
point `A` is the last `Pk` for which every segment from the scout's centre
to `P1 … Pk` is clear at radius `r + C` and, in travelling mode, cold. If
not even `P1` qualifies, `A` is `P1`.

**Arrival.** The scout has *arrived* when `A` is the route's last point
and its centre is within `ARRIVE` of it. An arrived scout commands zero
speed and zero turn. It stays arrived only while that remains true: under
`GoTo`, a threat that makes its position or its target hot moves it on.

## 7. The movement command

For a scout that is neither boxed in, arrived nor yielding (§8):

1. `h` is the heading from the scout's centre to `A` (ref-10 §1). If the
   two coincide there is no heading and the turn is zero. `δ` is the signed
   turn from the scout's heading to `h`.
2. **Turn:** `δ` limited to `[−ω, ω]`.
3. **Corner speed.** `corner(θ)` is `vmax` when `|θ| ≤ ω`, and otherwise
   `min(vmax, ω·C ÷ (1 − cos θ))`. It keeps the outward swing of a turn of
   `θ` inside the planning clearance.
4. **Exit speed** at `A`: zero when `A` is the route's last point;
   otherwise `corner(φ)`, where `φ` is the signed turn from the heading
   scout-to-`A` to the heading `A`-to-next-route-point.
5. **Braking distance.** `brake(v, u)` is the distance covered slowing
   from speed `v` until the speed is at most `u`: the sum of `v − k·a` over
   `k = 1, 2, …` while `v − k·a > u`.
6. **Target speed.** Let `d` be the distance to `A` and `v` the current
   speed. The candidates are the speeds `v'` with
   `max(0, v − a) ≤ v' ≤ min(vmax, v + a)`. A candidate is permitted when
   `v' ≤ corner(δ)` and `v' + brake(v', exit speed) ≤ d`. The target speed
   is the highest permitted candidate, or `max(0, v − a)` when none is
   permitted.

The scout never reverses and never commands a speed above `vmax`. It does
not manage energy: at ref-10 values it recharges faster than it can spend.

## 8. Being stopped, right of way and stalls

**Stopped.** The scout is *stopped* on tick `t` when its command on its
previous call asked for a target speed above zero and its reported speed
now is exactly zero.

**Right of way between friends.** When stopped, the scout looks for a
friend reported active whose centre is within `r + r_f + 1 m` of its own
(`r_f` is the friend's radius, from the roster) and whose bearing from the
scout is within `π/2` of the scout's heading. It takes the nearest such
friend, the lowest roster position on a tie.

- If that friend has a lower roster position than the scout, and the scout
  has not yielded in the last `BLOCK_TICKS` ticks, the scout *yields*: it
  commands zero speed and zero turn on this tick and the next
  `YIELD_TICKS − 1` ticks, and adds no block.
- Otherwise it adds a temporary block.

**Temporary block.** A disc of radius `BLOCK_RADIUS` centred `r + C`
ahead of the scout's centre along its heading. It is a blocker (§4) from
the tick it is added until `BLOCK_TICKS` ticks later. Adding a block is
also how the scout responds to anything it could not plan for: a unit in
the way, or geometry not yet in its picture.

**Stall.** While the scout is travelling (not escaping, arrived, yielding
or boxed in) it tracks the lowest `cost(S)` seen since its target node
last changed. If `STALL_TICKS` ticks pass with no new low, it adds a
temporary block centred on the second point of its current route (or the
first, if there is only one) and starts the count again.

## 9. Private state

All of it is declared for replay.

- whether the previous command asked for a speed above zero;
- each unexpired temporary block: centre and expiry tick, in the order
  added;
- the tick a current yield ends, and the tick the last yield began;
- the stall tracker: target node, lowest cost seen, tick of that low.

Deployment starts the state empty. Stun and reboot keep it (ref-10 §6 T3).

## 10. What a manager can rely on, and what not

- A scout with no order sits on its pad: its default order is `GoTo` its
  own pad (ref-10 §6 T6).
- It plans only around what its team has discovered. Undiscovered ground
  is treated as open.
- It reliably uses a gap at least 22 m wide between blockers. It may or
  may not find a way through a narrower one. (Field validity guarantees
  26.4 m routes between gates.)
- Given a destination it cannot reach (inside an obstacle, walled off, or
  within 160 m of an enemy it can see), it goes to the nearest point it can
  reach and waits there. It resumes by itself when the way opens.
- Under `GoTo` it treats every recently seen active enemy as a 160 m
  no-go disc. It will circle such a disc to get past, hold at its edge if
  the destination is inside, and back out by the shortest route if the
  disc moves over it. It does not predict enemy movement and cannot
  outrun a faster unit.
- Under `Recall` it ignores enemies entirely.
- It is not guaranteed never to be stopped by a collision. A collision
  costs it time, not integrity.

## 11. Open points for the council

1. **Grid spacing and clearance** (`G = 10`, `C = 3`). Finer is more exact
   and slower. Every scout re-plans whenever its inputs change, and nothing
   is metered in V0.
2. **Round blocks.** Recovering the circle from three arc points is
   ill-conditioned for a short arc. Should `krobots-api` gain a helper all
   teams can use, or should the picture carry the circle?
3. **Stunned friends.** A stunned friend reports no position, so the scout
   cannot plan around it without remembering where it last reported. This
   draft leaves it to the stop rule.
4. **Temporary block life and the stall rule.** The numbers are guesses to
   be tuned in play.
5. **Where this text lives when agreed.** Proposal: beside the source, in
   the folder managers already read, with this council copy and its
   reviews kept under `sprints/planning/scout-controller/`.
6. **Engine code or teams crate.** `internal/units/README.md` left open
   whether the scout is engine code or a canned controller. T17 says the
   simulator selects and constructs it. Proposal: the source lives in a
   small crate of its own that depends on `krobots-api` alone, so the
   compiler holds it to the ordinary interface and `krobots-sim` can
   construct it without depending on `krobots-teams`.
