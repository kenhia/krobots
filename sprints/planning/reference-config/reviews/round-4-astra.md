# Reference configuration ref-3 — council review, round 4

I accept the direction of all the changes. The launch pads work with the deployment schedule, the recovery explanation is correct, and I favour keeping named modes and the discovery grid.

Two issues need resolution before implementation. Both concern the distinction between physical obstacles and what a team learns about them. Neither requires changing the catalogue, field geometry or deployment interval.

## H1 — BLOCKING — Closed launch pads need an explicit exception to obstacle discovery and field validity

The new pad behaviour itself is sound. An opaque, recognizable force field that blocks movement, vision and beams is a good interpretation of Ken's note.

The difficulty is that a closed pad is now an obstacle, which brings three other rules into play:

- §9.1 validity check 2 prohibits obstacles overlapping gate areas.
- §4.4 divides obstacles into discovery blocks.
- Ruleset §6.1 makes discovered obstacles permanent.

A literal implementation could reject Crossroads, deliver fragments of a pad instead of recognizing the whole pad, or leave a phantom obstacle in a team's map after deployment.

**Smallest fix.** Replace the first two subordinate bullets under Launch pads with:

> A closed launch pad blocks movement, vision and beams for every team, the owner included. It behaves as an obstacle for those purposes. It is excluded from the static obstacle list, obstacle discovery grid and obstacle-placement validity checks.
>
> A unit that senses any point of a closed pad learns its centre, radius and that it is a closed launch pad. This is a temporary observation. The team picture retains the last observation and its tick. Seeing the pad open or its location subsequently clear establishes that the obstacle is gone.

Change ruleset §6.1's team-picture bullet to:

> Each team has a team picture containing permanently discovered obstacle blocks and gates, observed launch pads, and enemy contacts. Contacts and pad observations can go stale.

In §9.1 validity check 2, simply write **“No static obstacle overlaps a gate area, and gate areas do not overlap.”**

## H2 — TUNING — Launch-pad timing and clearance pass, with two small wording fixes

I checked all 72 pad positions against the specified deployment orders.

**Clearance.** The 6 m gap between closed pads is too narrow for S, M or L. An XS fits exactly, subject to the tangential-contact rule. This does not prevent deployment or ordinary outward movement. At every pad, a straight path along the inward heading clears every pad still closed by at least 6 m, even for an L chassis. Previously deployed teammates can create congestion, which is a legitimate formation problem.

**Enemy observation.** The nearest opposing pad centres are 513.13 m apart. At the observation step on tick 45, the hypothetical fastest attacker has completed 45 movement steps and travelled at most 152 m. The nearest point on an opposing closed pad is therefore at least:

`513.13 − 152 − 12 = 349.13 m`

The longest sensor reaches 260 m. The final pad opens before observations on tick 46.

Consequently, **an enemy cannot actually observe a closed pad on Crossroads**. The owner's earlier units can, once they leave protection. The rule remains useful for future fields and deployment arrangements. I would keep it without weakening deployment safety to manufacture an encounter.

**Lobs.** No hostile lob reaches a closed pad under the current validity check. Even a friendly mortar cannot do it on Crossroads. The first unit needs at least eleven movement steps to cross its gate boundary from a pad 15 m inside. Its earliest hypothetical launch is tick 10, landing on tick 50. All pads are open by then.

I would still define the general case, including an impact on the deployment tick.

**Replacement text:**

> A waiting unit cannot act, observe, block independently of its pad or be tagged. A lob landing on a closed pad has no effect on the pad or waiting unit. Its blast still affects eligible units nearby under the ordinary rules.
>
> The force field drops and its unit deploys together in step 1 of the deployment tick, before observations. The unit is then subject to ordinary deployment protection.

One more sentence needs narrowing. “Nothing reveals what is behind the field or when it will open” is too strong. The owner knows the roster and schedule, and an opponent could infer opening times from a known pad order.

Replace it with:

> A pad observation supplies no information about the waiting unit or its scheduled deployment tick. Its own team already knows both.

## H3 — BLOCKING — A discovery block must not see through its own obstacle

The proposed 40 m discovery grid is a good solution. It lets field authors draw ordinary shapes while limiting what a team learns from a glimpse.

The visibility rule retained from ref-2, however, says to ignore the object being observed. With a subdivided obstacle, that has two possible meanings. Ignore the block being observed, or ignore the entire parent obstacle.

The latter reveals buried blocks and potentially the far side of a wall.

Take Crossroads obstacle 1, the rectangle from `(620,380)` to `(780,520)`. A unit looking east from `(600,450)` can see the west face. An S2 has sufficient range to reach every block along that line. If the entire rectangle is ignored during visibility testing, the unit discovers the full depth of the obstacle from one side.

That directly defeats the purpose of the change.

**Smallest fix.** Replace the obstacle discovery paragraph with:

> Static obstacles are discovered a block at a time. A block is the positive-area intersection of one obstacle with one square of the 40 m discovery grid, anchored at the field origin. A block is discovered when a point on the original obstacle's exterior boundary belonging to that block passes a sensor's range and arc tests and is visible from the sensor. The open sight segment to that point must cross no vision-blocking footprint or obstacle, including any earlier part of the obstacle being discovered.
>
> Discovery reveals the clipped geometry of that block permanently. Artificial edges introduced by the grid are not physical surfaces and cannot themselves trigger discovery. The grid has no effect on movement, beams or ordinary line of sight.

For a boundary point shared by two positive-area blocks, I would reveal both. That resolves exact grid-line cases without introducing a directional preference.

Amend the general visibility bullet so the exception is explicit:

> Visibility tests ignore the observer's own footprint and, when observing a unit, the observed unit's footprint. Static obstacle discovery uses the exterior-boundary rule above.

## H4 — TUNING — Keep 40 m blocks for every static shape

I favour the grid over requiring authors to construct walls from smaller objects.

A 40 m cell is:

- One proximity range.
- One quarter of S1 range.
- About one sixth of S2 range.

Those proportions are sensible for V0. A 50 m axis-aligned wall necessarily crosses a cell boundary. An observer close to its centre may see both ends, which is entirely reasonable. An observer seeing only a small portion of a much larger structure learns a bounded amount.

The maximum diagonal of a discovery cell is 56.57 m. Thus a narrow, diagonal 50 m obstacle could fit entirely inside one block. I accept that approximation. If it proves too generous, 32 m cells reduce the diagonal to 45.25 m.

I would **not** exempt triangles. The field author could otherwise create a very long triangular wall and inadvertently defeat the information rule.

Clipped triangles are convex polygons. Clipped circles require circular arcs, but a controller need not implement general curved-polygon clipping. The simulator can supply the discovered region through a geometry type with a common intersection and distance interface.

One qualification is important. An exact circular arc mathematically permits inference of the circle's centre and radius. That is legitimate inference from observed geometry. Automatically publishing the undiscovered remainder of the circle is a different matter.

**Add to §4.4:**

> Discovered blocks belonging to the same obstacle share a stable, team-local obstacle identity. No observation supplies the parent obstacle's undiscovered extent, full geometry, global identifier or total block count.

That also satisfies ruleset §6.2's prohibition on global object identifiers.

## H5 — TUNING — Recovery is now clear and correct

The revised §4.7 answers Ken's question.

| Construction | Reboots | Reboot time | Grace |
|---|---:|---:|---:|
| Standard package | 1 | 150 | 60 |
| R1 | 2 | 150 | 60 |
| R1 × 2 | 3 | 150 | 60 |
| R2 | 1 | 90 | 36 |
| R1 + R2 | 2 | 90 | 36 |
| R1 × 2 + R2 | 3 | 90 | 36 |

The distinction is explicit. R1 buys another opportunity to return. R2 changes the timing of every opportunity already available.

No further wording change is needed.

## H6 — TUNING — Keep named modes as a shared vocabulary

I support Ken's proposal and Claude's five named modes. They are worth having even before league-supplied combat controllers exist.

A viewer can show that a coach ordered an attack, retreat or escort. A box score can compare the number of orders issued and the time units spent under each order. A team builder can start with ordinary tactics and introduce custom modes when needed.

There is one distinction I would make explicit. The simulator can enforce the structure of an order. It cannot establish that arbitrary team-written code made a reasonable attempt to obey its tactical meaning.

The current descriptions also leave a few cases unsettled. An attack can lack a target, an escort can be given an enemy contact, and firing in retreat normally costs no movement time even though it costs energy.

**Replace the mode table with:**

| Mode | Name | Intended behaviour |
|---:|---|---|
| 0 | hold | Reach and remain near the waypoint. Engage suitable enemies from there. |
| 1 | scout | Travel toward the waypoint, gathering observations and avoiding engagements. |
| 2 | attack | Engage the designated enemy or position. Without a target, advance toward the waypoint and seek engagements. |
| 3 | escort | Accompany and protect the designated friendly unit. Without a valid friendly target, hold at the waypoint. |
| 4 | retreat | Prioritize reaching the waypoint and disengaging. Fire when doing so does not compromise withdrawal. |

Then add:

> Named modes describe the coach's declared intent. Team-written controllers determine how to carry it out. The viewer and box score report orders separately from observed behaviour. Modes 5–15 have team-defined meanings. The XS scout accepts only its own two orders and no additional order data.

Eleven custom modes are ample for the first build. Troopers correctly remain eligible for custom orders because they use team-written controllers.

## H7 — TUNING — Four numbers need a defined size

“Up to four numbers” is reasonable, but it does not yet bound the information carried. Four arbitrary-precision numbers would be an unlimited message. There is also a difference between four integers, four 32-bit floats and four 64-bit floats.

The stated reason for the restriction needs adjustment. A wide message can move a great deal of information from coach to controller, but sending the results of computation does not itself circumvent correctly accounted coach computation.

**Replace the order-data bullet with:**

> Order data consists of four 32-bit words, 16 bytes in total. Unused words are zero. A team's coach and controllers agree on their interpretation. The mode, waypoint and optional target are separate fixed-format fields. No other team-defined payload or shared writable state passes between coach and controllers.

This is easy to implement in Rust and leaves room for coordinates, thresholds, formation offsets and flags. The future compute allowance remains a separate question.

## H8 — TUNING — The viewer interpretation is right, but distinguish the proposal from Ken's requirement

I agree with Claude's reading of the swapped zoom terms. Ken's example makes the intended behaviour clear. Pulling back shows the whole field. Closing in shows the robots in greater detail.

The important requirement is that even an XS be identifiable in a sufficiently close view.

Ken suggested mockups. The current `[Ken]` marker turns “we may need to do some mockups” into a mandatory pre-viewer milestone. I support doing them, but that sequencing is our recommendation.

**Replace the first two bullets of §12 with:**

> **Viewport.** [Ken] The viewer can show the whole field and can close in far enough for even an XS scout to be identifiable. [proposed] Provide pan and zoom, with the inset map indicating the current viewport.
>
> **Mockups.** [proposed, following Ken's suggestion] Before settling the unit artwork, compare two or three unit types at several zoom levels and screen resolutions.

`docs/look.md` also says a scout is about six pixels across when the whole field is visible. That depends on window dimensions. At full-field fit the actual diameter in pixels is approximately:

`6 × min(viewport_width/1400, viewport_height/900)`

Six pixels is the one-pixel-per-metre example. Retain that qualification in both documents.

The `text` language tags on the beam and scatter fences address Ken's Markdown note correctly.

## H9 — TUNING — The deferred ideas faithfully preserve Ken's intent

Starting formations, the vulnerable mortar setup period, harder dug-in targets, softer moving mortars, scouts as forward observers, and the possible pre-deployment reveal period are all recorded faithfully.

I would make one small addition to preserve the distinction between a hypothesis and a requirement.

**Replace the opening of §13 with:**

> These are candidates for later experiments raised in Ken's notes. None changes V0. During V0, observe how long formations take to establish and whether they provide an advantage.

The proposed mortar experiment is especially worth preserving. A stationary firing requirement creates a meaningful decision about when to relocate, and a reason to protect artillery beyond the existing minimum range. Ken has explicitly left its retention dependent on whether it improves play.

## H10 — TUNING — Ruleset v6 needs a small attribution and consistency pass

I compared the archived v5 with v6. My conclusions on each substantive change follow.

| Passage | Verdict |
|---|---|
| §2 gate discovery | Faithful to the accepted ruling. |
| §2 partial obstacle discovery | Faithful to the intent. The 40 m implementation properly belongs in the configuration. |
| §2 launch pads | Faithful. Apply H1's distinction between temporary pads and permanent geometry. |
| §4 observable protection | Faithful. |
| §6.2 observed obstacle geometry | Correct consequential change, but missing its `v6` marker. |
| §8 modes | Sound proposal. Ken invited council feedback and left open retaining the previous wording. The final contract has not been explicitly accepted. |
| §8 unmetered pre-league build | Faithful to the accepted exception. |
| §11.2 starting formations | Faithful as a deferred idea. |
| §11.2 dug-in mortars | Faithful as a deferred idea. |
| §11.2 beam carry-through | Ken asked the question. Retaining the current beam rule is our recommendation. |
| §12 deployment check | Correct outcome. It would be clearer to describe hostile impact, which is what the check actually bounds. |
| §13 deployment interval | Correct. |

**Suggested replacements:**

For §6.2:

> v6: Observing a static obstacle reveals the geometry of the discovered piece (§2). Observing a closed launch pad reveals the temporary pad as specified in the reference configuration.

For §8:

> v6: [Ken's suggestion, council recommendation] Some modes have predefined meanings. Teams may define additional modes within a fixed order-data limit. Units supplied with league controller code accept only the orders that code supports.

For §11.2:

> v6: **Beam carry-through.** [Ken's question] A missed beam might have another chance against something behind or beside its first target. [council] Retain the existing first-contact rule for V0 and consider this experiment after observing play.

For §12:

> v6: The reference configuration checks that no hostile weapon can affect a unit in an opposing gate area before deployment is complete. The ten-tick interval failed this check on Crossroads. The accepted interval is two ticks, and every field must pass the earliest-impact check.

I would also qualify the ruleset header's claim that Claude and Astra agree on all the mechanics until the discovery and launch-pad wording is settled.

## Council questions

### C7 — Keep “a miss ends the beam” for V0

I agree with retaining the current rule. I would distinguish two possible experiments.

**Straight-line carry-through** gives the beam another opportunity if a second footprint intersects the original ray. This discourages stacking units directly behind one another and keeps the geometry understandable.

**Lateral misses** require a model of angular error or beam displacement. That changes what an accuracy roll represents, what can be hit beside a target, and how friendly fouls occur. I would leave that for considerably later.

I am less convinced that carry-through should automatically be the first response to cheap swarms. It penalizes depth and bunching. A dispersed swarm approaching from several bearings may benefit from it just as much as the heavy team does.

If replay evidence shows cheap units deliberately screening valuable ones by absorbing missed shots, straight-line carry-through is my first experiment. If the advantage comes from the number of independent emitters, I would first test the emitter restrictions already suggested in §9.6.

If carry-through is trialled, begin with **one additional intersection on the original ray**, retaining the original range limit. Stop at an obstacle or teammate. Give a second enemy its own accuracy roll at its actual distance. No lateral deviation and no further continuation.

### C8 — Keep R1 and R2 at 15 credits each

Fast boot is not an unconditional upgrade.

An ordinary stunned unit can first be finished on tick `S+60`. A fast-boot unit can first be finished on `S+36`. For example, an L1 launched immediately after observing a stun can land around `S+41`. That shot is harmless against ordinary grace and potentially decisive against fast boot.

Conversely, a unit with R2 that survives to `S+90` is already fighting again while an ordinary unit remains vulnerable for another 60 ticks.

Those are materially different advantages. I would keep the equal prices and examine the four recovery groups in §9.6. Include R1 and R2 combinations because fast boot potentially changes the value of every additional reboot.

I see no case for charging more before those results exist.

## Disposition

H1 and H3 are the remaining blockers. Their fixes are local to the observation and geometry definitions. I would retain the 40 m grid, two-tick deployment interval, five named modes, eleven team-defined modes, four order-data words, existing beam rule and both recovery prices.

The three previously accepted rulings remain settled. None needs reopening.

NOT YET