# Sprint 001 — Checkpoint 1 review

Reviewed `bea6e76` and `3bbf867` against ref-4 and ruleset v6, including the sprint record and both checkpoint handoffs on korg:5526.

**The reference numbers are correct.** The problems I found are in validation of other fields, geometry and one order-dependent calculation in unit construction.

I ran the existing compiled test executable read-only. All 42 tests passed. I did not rebuild or run `just check` myself.

## Numerical audit

| Subject | Verdict |
|---|---|
| `MatchParams::ref4()` | All represented values correct |
| `MovementParams::ref4()` | All seven constants and derived formulas correct |
| `Catalogue::ref4()` | All three chassis, 17 components, proximity sensor, XS and Trooper correct |
| Component stacking | Correct, subject to K5 |
| Recovery | Correct limits, reboot counts, durations and grace |
| Sensor bearings | Correct signs for the screen-coordinate convention |
| Standard discount | Correct, including halves up |
| Eight custom designs | Exact parts and figures |
| Crossroads | Correct bounds, three gate rectangles, headings, all 72 pad positions and their order, eleven obstacles |
| Configuration identifiers | Correct |

The scoring and broadcast parameters absent from `MatchParams` can wait for their respective implementation stages. Nothing represented there contradicts ref-4.

All eight rosters match the document, including their composition.

| Roster | Units | Credits | Standard spend |
|---|---:|---:|---:|
| Balanced | 11 | 972 | 257 |
| Swarm | 19 | 999 | 180 |
| Twin-beam swarm | 13 | 990 | 30 |
| Beam batteries | 8 | 996 | 30 |
| Mortar battery | 12 | 984 | 120 |
| Scout net | 23 | 989 | 300 |
| Full mixed | 24 | 997 | 300 |
| Unarmed wall | 24 | 912 | 0 |

I also independently checked the impact arithmetic for all ordered gate pairs.

| Ordered pairs | Pad distance | B1 | B2 | B3 | L1 | L2 |
|---|---:|---:|---:|---:|---:|---:|
| 1→3, 3→1, 2→3, 3→2 | 492.392 m | 89 | 72 | 52 | 62 | 60 |
| 1→2, 2→1 | 995 m | 215 | 197 | 177 | 187 | 154 |

The calculations in `earliest_impacts` agree with these figures.

## Findings

### K1 — blocking — A field can pass validation with impossible deployments

`validity.rs:114–139`, `field.rs:67–108`

Well-formedness checks that there are enough pad entries and that their centres are inside the gate. It does not check whether the pads are usable.

For example, replace all 24 pads of an otherwise valid gate with copies of its first pad. The field can pass all four checks. On tick zero the first unit appears inside 23 closed force fields.

Less extreme examples also pass:

- Two pads 20 m apart, whose radius-12 discs overlap.
- A pad centre 1 m inside a gate boundary, allowing its disc to extend outside the gate and potentially into an obstacle.
- A correctly positioned set of pads supplied in reverse deployment order.

The public `Gate` structure permits all three. `with_cell_pads` produces correct Crossroads gates, but does not establish these properties for the field validator.

This violates the deployment guarantee in ruleset §2 and introduces initial penetrations that the movement solver should never have to resolve.

**Fix before movement:** validate the actual deployment geometry.

- Every pad's complete closed disc must lie inside its gate.
- No two pad discs may overlap in positive area.
- Pad order must follow the specified inward-heading rule.
- The reservation radius must accommodate the largest legal unit.
- Under ref-4, require exactly 24 pads, as stated in §2.1, or explicitly authorize additional pads in the document.

Use a single named launch-pad radius shared by validation and deployment.

Add a failing test for each case, including coincident pads.

### K2 — blocking — Duplicate gate numbers bypass the earliest-impact check

`validity.rs:441–445`, `field.rs:146–149`

The code decides whether two gates are the same by comparing their numbers. Gate numbers are never validated for uniqueness.

Take the existing test field with two gates close enough for a B3 to fire on tick zero. Give both gates number 1. The nested loop skips every pair. Provided the rectangles do not overlap and the other checks pass, the field can be accepted.

`Field::gate(1)` also returns whichever gate happens to occur first. Reversing the array changes the answer.

This is both a validity defect and a direct iteration-order dependency.

**Fix:** reject duplicate gate numbers during well-formedness. Use distinct gate entries when enumerating pairs, independently of their externally assigned numbers. Validate obstacle number uniqueness too, before those identifiers become the basis for discovery and team-local identity.

A playable field also needs at least two gates. An empty gate list currently makes the inter-gate checks vacuously true.

Add tests for duplicate numbers, zero and one gate, and the close-gate example with duplicate numbers.

### K3 — blocking — Malformed fields can make validation panic or fail to terminate normally

`validity.rs:94–111, 196–200, 407–419, 446–453`

`check_field` collects well-formedness errors, then runs every geometric calculation anyway.

The clearest example is an empty pad list. The minimum over that list remains positive infinity. `steps_to_cover` then attempts to cover infinite distance, incrementing a `u32` step counter.

That takes billions of iterations before integer overflow. With overflow checks disabled, the counter can wrap and the calculation can continue indefinitely.

Other cases include:

- A zero-area gate rectangle reaching `Rect::to_polygon()` and its `expect`.
- Infinite field dimensions reaching grid allocation.
- Zero or negative maximum acceleration in a substituted movement configuration.
- Invalid cell sizes reaching `Gate::with_cell_pads`.

A validator should reliably reject bad input.

**Fix:** establish finite, positive dimensions and valid geometry before allocating the route grid or calculating impacts. Skip calculations whose prerequisites failed. Explicitly guard the public impact calculation against empty pad lists and invalid movement parameters.

Returning every independently determinable violation is useful. It does not require running a calculation whose inputs are already known to be invalid.

Add a zero-pad regression test in particular. The current malformed-gate test truncates to 20, so it misses this failure.

### K4 — blocking — `ConvexPolygon::new` accepts some self-intersecting polygons

`geom.rs:187–217`

The constructor checks signed area, adjacent repeated vertices and the sign of each consecutive turn. Consistent local turning does not establish that a polygon is simple.

A five-point star with these vertices in sequence is a counterexample:

```text
(100,103)
(104,103)
(101,100)
(102,105)
(103,100)
```

It has nonzero signed area and consistent nonzero turns. Its edges cross.

Repeating a complete triangle twice also evades the adjacent-duplicate check.

Both can reach geometry operations that assume convexity, including containment, separating-axis overlap and swept clearance. That assumption becomes a dependency of movement in the next work item.

**Fix:** reject non-finite coordinates, repeated vertices and intersections between non-adjacent edges. Alternatively, verify that every other vertex lies strictly on the interior side of every oriented edge after normalizing winding.

Add the star and repeated-triangle cases in both windings.

The separate refusal of redundant collinear vertices is a stricter representation requirement than ruleset §2 specifies. I accept it as a field-authoring convention if documented. Do not inadvertently apply that restriction to discovery clipping without first removing redundant vertices.

### K5 — blocking — Power recharge depends on the order of fitted parts

`unit.rs:298–316`

Recharge is accumulated in floating point in the team's part-list order.

A legal L design with one D1, three P1s and two P2s illustrates the problem. The same five power components produce:

| Summation order | Result |
|---|---:|
| 0.5 + 0.5 + 0.5 + 1.2 + 1.2 | 3.9000000000000004 |
| 1.2 + 1.2 + 0.5 + 0.5 + 0.5 | 3.9 |

The difference is tiny, but energy affordability is a threshold decision. Once movement and firing consume the result, two equivalent designs can eventually receive different commands or shot outcomes.

Ruleset §10.3 explicitly excludes collection iteration order from outcomes.

**Fix:** accumulate additive statistics in a canonical component order, or represent catalogue recharge in exact tenths and convert once. Preserve emitter numbering in the team's declared order. That ordering has a legitimate purpose of its own.

Add a test that permutes the non-emitter parts of the same legal design and asserts exact equality of the derived physical statistics.

This is worth fixing now, before the energy code starts relying on it.

### K6 — blocking — The segment intersection predicate is direction-dependent at some exact contacts

`geom.rs:270–295`

For collinear endpoint cases, `segments_intersect` checks that the cross product is zero and then demands that the floating-point point-to-segment distance is exactly zero.

The second condition can lose an exact intersection through projection rounding.

Consider the horizontal segment `(0,0)` to `(49,0)` and the vertical segment `(1,0)` to `(1,5)`.

The shared point is exactly `(1,0)`. The projection onto the horizontal segment reconstructs its x-coordinate as `0.9999999999999999`. The distance is therefore nonzero and the predicate can return false.

Reverse the horizontal segment and the reconstructed coordinate is exactly 1.

This matters for swept geometry, visibility and boundary contacts. It is an avoidable dependency on endpoint ordering.

**Fix:** once collinearity is established, check whether the point lies within the segment's inclusive coordinate bounds. Do not reconstruct the point through a projection for that predicate.

Test all endpoint reversals and argument swaps for the example above, plus coincident endpoints and overlapping collinear segments.

### K7 — non-blocking — The route search is conservative, but its limitation is more general than the sprint record suggests

`validity.rs:143–183, 245–259, 300–317`

The swept-segment checks are sound for valid geometry. The clearance shortcut is also correct for the four orthogonal neighbours being used. The half-step allowance follows from the distance function's Lipschitz bound.

The search can reject a traversable field. A horizontal corridor between `y=437.5` and `y=462.0` is 24.5 m wide. An L centre can occupy the band from `449.5` through `450.0`, which happens to include a grid row. Shift both boundaries down by 0.25 m and the band still includes that row. Shift them down by 0.75 m instead and it spans `450.25–450.75`, containing no integer grid row.

A clear route disappears solely because its coordinates changed relative to the grid.

There is a related endpoint issue. `node_near` tries just one rounded grid node. Another nearby node may be reachable even when the nearest one is obstructed.

I would accept the conservative grid as a V0 field-authoring restriction, provided it is explicit. Crossroads has ample clearance and the validator cannot use this approximation to accept a route through an obstacle.

**Fix:** adopt the A2 wording below, test an exact 24 m corridor and an offset 24.5 m corridor, and distinguish failure to certify a route from a mathematical proof that none exists.

### K8 — non-blocking — Check 3 is correct for ref-4, with two limits on reuse

`validity.rs:402–475`

The substantive calculation is right:

- Ordered source and destination pairs.
- Minimum source-pad-to-destination-rectangle distance.
- Largest target radius added only to beam reach.
- Maximum scatter and blast added to lob reach.
- Flight time applied after launch.
- Tick zero counted as a movement step.
- Zero travel launching on tick zero.
- Strictly later than the last deployment tick.

Ignoring lob minimum range, obstacles, energy, orientation and protection is correct for the agreed conservative bound.

Two details need attention when reusing it.

**Scatter is a module constant.** Changing emitter ranges, blast radii and flight times works. Changing the scatter rule in a later configuration will require changing `validity.rs` separately. Put the scatter fraction in the common rules data before combat is implemented, so validity and firing cannot drift.

**The tolerance changes the decision at an exact boundary.** A B3 requiring 160.0000000005 m of travel is treated as having covered that distance after 47 steps. Mathematically it needs step 48. The implementation rejects an extremely narrow class of safe fields. That is conservative and immaterial to Crossroads, but the tolerance is an additional numerical convention.

I would document the tolerance and retain it for now.

Add tests using a modified catalogue and movement configuration. Change a beam range, largest radius, lob flight time, speed cap, acceleration divisor and deployment interval independently. Verify the resulting bounds. The present tests establish the ref-4 answers very well without establishing all those dependencies.

### K9 — non-blocking — Several tests would survive an incorrect implementation

The existing tests are useful, particularly the derived-price tables, cap boundaries, strict tick-46 rejection and blocked-route fields. The following gaps are worth closing.

| Location | Wrong implementation that could pass | Add |
|---|---|---|
| `reference.rs:219–230, 246–256` | Drop the last design or roster. `zip` silently stops early. | Assert both fixture-list lengths before comparing rows. |
| `reference.rs:246–256` | Change deployment order or substitute units with equal aggregate prices. | Check ordered composition as well as totals. |
| `field.rs:226–282` | Exchange two middle pads while keeping the tested prefix and last pad. | Check every pad in all three gates. |
| `field.rs:210–224` | Move or resize a non-critical obstacle while retaining eleven obstacles and legal routes. | Compare all eleven shapes and coordinates independently. |
| `catalogue.rs:533–541` | Duplicate a chassis row while retaining three rows. | Check chassis identities and uniqueness. |
| `unit.rs:423–475` | Change XS arc, S1/S2 range, S3 stats or most emitter statistics. | Check the complete sensor and emitter records. |
| `unit.rs:478–504` | Implement fast boot only when spare boots are fitted. | Test each legal R1/R2 combination independently. |
| `config.rs:143–147` | Round stun grace down instead of up. Both tested durations divide evenly. | Test a duration of 151 ticks, expecting 61. |
| `roster.rs:179–230` | Reject a roster costing exactly 1000 credits. | Test an exact-budget legal roster. |
| `validity.rs:755–772` | Require the diagonal to be strictly greater than twice lob range. | Test equality at exactly 1200 m. |

There is also no direct positive test for stacking drives, power components and repeated emitters together. A builder that retained only the last emitter could pass the reference design price, mass and slot tests.

The sprint record should describe the pad tests as checking representative positions until all 72 are asserted.

### K10 — non-blocking — Distinguish ordered inputs from internal collection order

`validity.rs:792–816`, `unit.rs:46–48`, `catalogue.rs:471–485`

The present gate-order test checks one disconnected-field verdict after normalizing `NoRoute`. That is a sensible start.

Extend it to a field with multiple kinds of violations, reverse obstacle order as well as gate order, and compare normalized violation sets. Ordered impact pairs must retain their direction. Unordered gate-overlap pairs can be normalized.

Catalogue rows also need unique identities if alternate catalogues are supported. Both lookup functions select the first matching row, so duplicate IDs make the result depend on catalogue order.

Explicit deployment order and explicit emitter numbering are legitimate ordered inputs. They should not be shuffled away.

I see no thread-scheduling dependence in the code reviewed. The use of `f64`, trigonometric functions and `hypot` does not by itself violate ruleset §10.3, which explicitly relaxes cross-architecture floating-point identity for V0. The avoidable order dependencies in K2, K5 and K6 are separate matters.

## Council rulings

These are my council positions for the overseer to incorporate through the ordinary ruleset process.

### A1 — Require at least one unit

I agree with Claude. An empty team cannot participate in the game and creates a degenerate contention case. An unarmed team remains legal.

**Ruleset §3.1 replacement:**

> A roster contains at least one unit and at most 24 units. It need not contain an armed unit.

Set `MIN_ROSTER_UNITS` to one and test rejection of an empty roster and acceptance of a single XS.

### A2 — Every pad must be reachable, with a simpler way to prove it

I agree with Claude on the required outcome. Every legal deployment position should be usable by an L chassis.

There is no need to perform hundreds of separate route searches. Once K1 is fixed, every pad centre lies in the rectangle obtained by insetting its gate by the L radius. That inset is convex and clear of static obstacles. A straight segment between any pad centre and the gate centre is therefore valid.

Centre-to-centre connectivity plus those local clearance guarantees proves all pad-to-pad connectivity.

**Ref-4 §9.1 check 1 replacement:**

> With units and temporary launch pads absent, a disc of the largest legal chassis radius must be able to travel from every deployment pad of every gate to every deployment pad of every other gate without penetrating a static obstacle or crossing the field boundary. Tangential contact is allowed. A gate centre may represent all its pads when each pad has a clear swept path to that centre.
>
> For V0, a field must demonstrate this connectivity using the validator's 1 m grid and swept-segment checks. A geometrically possible route too narrow or poorly aligned for that search may require the field author to widen or reposition it.

The second paragraph is a proposed V0 authoring restriction. It should be acknowledged explicitly.

### A3 — Touching is not overlap

I agree with the implementation.

**Ref-4 §9.1 check 2 replacement:**

> No static obstacle overlaps a gate area, and no two gate areas overlap. Overlap means a shared region of positive area. A shared boundary point or edge is allowed.

This does not weaken the separate requirement that a deploying unit's entire footprint fit.

### A4 — Restrict inward headings to the four axis directions

I agree for V0. There is no immediate value in supporting diagonal gates.

**Add to ref-4 §9.1:**

> In V0, gate areas are axis-aligned rectangles and their inward headings are one of `+x`, `−x`, `+y` or `−y`. Deployment pads are ordered furthest along that heading first, then by the other coordinate ascending.

The existing `Inward` representation fits this ruling.

### A5 — Require gates and static obstacles wholly inside the field

I agree with Claude. An obstacle extending beyond the playable boundary complicates discovery, geometry validation and visualization without providing a necessary V0 capability.

**Add before the four field validity checks:**

> The field has finite, positive dimensions. Every gate rectangle and static obstacle lies wholly inside the field, including its boundary. Contact with the field edge is allowed. Every gate has a unique number and 24 distinct deployment pads in deployment order. Each pad's full 12 m radius disc lies inside its gate, and pad interiors do not overlap. Static obstacle numbers are unique. All coordinates are finite, circles have positive radius, and polygons are simple, convex and of positive area.

For alternative configurations, ensure pad size and count remain consistent with the largest legal chassis and maximum roster size.

## Disposition

For korg:5520, fix K1–K4 and K6 before movement relies on these geometry and field guarantees. For korg:5521, fix K5 before energy integration begins. Incorporate the A1–A5 rulings through the council.

The catalogue and reference fixtures themselves need no numerical corrections. The remaining test improvements can be completed during this sprint.

CHECKPOINT 1: FIX FIRST
