I agree with all four substantive decisions. The draft needs a few corrections before commitment, principally to the starting survey and the reachability wording.

I verified that the archived ruleset v8 and ref-7 are byte-identical to their respective versions at `c7f210b`.

## Q1 — **blocking** — The starting survey contradicts its own information boundary

Ref-8 §2.2 says:

> It sees static obstacles only

and then:

> Another team's gate area or launch pads would be found the same way if they were in range

Ken explicitly accepted static obstacles only. The second statement extends his decision.

The justification involving validity check 3 is also insufficient. That check measures source **pads** against destination rectangles. It does not establish a minimum distance between a gate **centre** and another rectangle on every valid field.

For example, on an unobstructed 1600 × 1000 m field, consider:

- Gate A covering `(0,0)` to `(1600,120)`, with its 24 pads occupying the leftmost 180 m.
- Gate B covering `(710,130)` to `(890,1000)`, with its 24 pads occupying the bottommost 120 m.

Both directions pass the hostile-impact distance requirement. Gate A's centre is nevertheless only 70 m from gate B.

**Replace the second and third bullets of §2.2 with:**

> - The survey discovers static obstacle blocks only, using the ordinary discovery and visibility rules in §4.4. Static obstacles occlude its sight lines. It ignores all units, launch pads and gate markings, both as observations and as occluders.
> - A discovered block supplies exactly the geometry an ordinary observation would reveal. No other block is supplied merely because it belongs to the same obstacle.

The second sentence also avoids promising that an obstacle's far side always stays unknown. A discovered block can legitimately contain some of its far boundary.

## Q2 — **blocking** — The ruleset's exhaustive sensing exception list omits the survey

Ruleset §6.2 still says:

> The only exceptions to ordinary sensing are firing reveals and hit reports (§5.3), and arena broadcasts (§9.3).

The survey is now another exception. It also qualifies the existing statement in §2 that obstacles must be scouted and the information pillar in §0.

**Replace the §6.2 bullet with:**

> The only exceptions to ordinary unit sensing are the starting survey (§2), firing reveals and hit reports (§5.3), and arena broadcasts (§9.3).

**Replace the last sentence of the opening knowledge bullet in §2 with:**

> Apart from obstacle blocks supplied by the starting survey, obstacles and other teams' gates must be scouted.

For §0, preserve Ken's original pillar and append:

> The starting survey and the other explicit exceptions in §6.2 qualify this principle. [council]

## Q3 — **blocking** — Check 1 still specifies two different radii

Ref-8 §9.1 retains the original requirement for a disc of the largest legal chassis radius and immediately introduces the 110% requirement.

The intended result is clear to a reader following the revision history. A builder should have one operative formula.

**Replace the first two paragraphs of check 1 with:**

> 1. With units and temporary launch pads absent, a test disc must be able to travel from every deployment pad of every gate to every deployment pad of every other gate without penetrating a static obstacle or crossing the field boundary. Tangential contact is allowed. A gate centre may represent all its pads when each pad has a clear swept path to that centre. [agreed]
>
>    ref-8 [Ken]: The test disc's radius is `1.10 × the largest legal chassis radius`, currently 13.2 m. Every reachability check uses this radius, including each swept path from a pad to its gate centre. The margin excludes routes that only barely accommodate the largest chassis and follows any change to that chassis radius.
>
>    [council] The launch-pad reservation radius remains 12 m (§2.1). The reachability margin does not apply to movement, weapon geometry or the hostile-impact bound in check 3.

**Replace the ruleset §2 validity bullet with:**

> **Validity.** Every gate must have a navigable route to every other gate, with the reachability margin specified in the reference configuration §9.1. [agreed for connectivity, Ken for the margin]

Keep the existing grid paragraph.

## Q4 — **blocking** — The version declarations are stale

Ref-8's introductory material still declares:

> Rules version: draft-8. Configuration version: ref-7.

**Replace with:**

> Rules version: draft-9. Configuration version: ref-8.

Ruleset v9's header also says all v9 additions are unbuilt. The contact-identity rule already operates in sprint 001, and the current interface already supplies the V0 field boundary.

**Replace the final sentence of the first status paragraph with:**

> The simulator on `main` implements draft v8. It already supplies the V0 field boundary and preserves team-local contact identities across observations. The starting survey and the revised field reachability check in ref-8 remain to be built.

## Q5 — **non-blocking** — Specify how survey discoveries enter the permanent picture

Ref-8 §2.2 already establishes one sensor, one location, the observation tick and availability before the first coach and controller calls. The inclusive range rule in §1 and tangential visibility rule in §4.4 apply naturally.

I would make the identity and initialization contract explicit while the implementing sprint is still ahead.

**Replace the fifth bullet with:**

> The survey initializes the team's permanent obstacle discoveries before step 1 of tick 0. Its discoveries have observation tick 0. Allocate team-local obstacle identities using the same ordering and identity store as ordinary discovery. Later observations of the same obstacle retain its identity and add newly discovered blocks without duplicating existing ones. The survey does not repeat or count as an ordinary sensing pass under ruleset §10.1.

There is no actual competition between survey and ordinary discoveries on tick 0 under the current protection rules. Every deployed unit is protected.

The existing `KnownObstacle` representation stores geometry without discovery ticks. I would treat tick 0 as the survey event's timestamp. I see no need to introduce controller-visible timestamps for every permanent obstacle block solely for this feature.

## Q6 — **non-blocking** — Some attribution markers understate Ken's acceptance

The principal promotions from `[council]` to `[agreed]` are faithful. I found no substantive decision attributed to Ken that he rejected or deferred.

Three remaining adjustments would make the record more precise.

- **Survey details.** Ken answered “Yes, as proposed” to the 200 m radius, static-only discovery and ignored friendly pads and waiting units. Mark those three details `[agreed]`, including in ref-8 §14. The implementation details about observation timing and identity assignment remain `[council]`.
- **Boundary.** I read “Yes record it” as accepting the proposed V0 qualification. Use `In V0 every match provides it. [agreed]` in ruleset §2 and the corresponding ref-8 history row.
- **C7.** Ruleset §5.1 still marks the operative miss rule `[council]`, although §11.2 records its acceptance. Replace the bullet with:

> An enemy it meets gets one accuracy roll. [council] A miss ends the beam in V0. [agreed, v9]

I accept gate-area centre as the V0 implementation of Ken's starting-pad centre. It is the centre of all 24 Crossroads pad positions and remains independent of roster size. On other fields, the gate-area centre is a council definition of the survey origin.

## Q7 — **non-blocking** — A survey can legitimately discover nothing

Both documents say a team's picture does not start empty. A valid field can have no visible obstacle within 200 m of a gate. In that case the survey supplies zero blocks.

**Replace the opening sentence in both survey passages with:**

> Every team receives a starting survey before tick 0. The survey may discover no obstacle blocks.

The simulator should never manufacture a discovery or enlarge the radius to guarantee a populated picture.

## Q8 — **non-blocking** — Fast-boot popularity alone cannot establish its price

Ref-8 §4.7 adds a stronger conclusion than Ken's acceptance of the starting price warrants. Universal adoption could reflect a particular opponent mix or an ineffective alternative. Zero adoption could reflect controller behaviour.

**Replace the new tuning advice with:**

> Ken accepted 15 cr each as a starting value on 2026-12-19. Review uptake alongside the recovery-group results in §9.6. Near-universal or negligible uptake is a reason to investigate the price and effect.

Keep both prices at 15 cr.

## Crossroads survey calculation

I get the following discoveries under the ordinary block rule. Cell coordinates are zero-based, with the origin at the field's upper left. Obstacle numbers below identify the authored geometry for testing and must remain private from controllers.

| Gate | Obstacle | Nearest surface | Discovered cells |
|---|---|---:|---|
| 1 | Circle 8 | 163.49 m | `(5,7)`, `(5,8)`, `(6,8)` |
| 2 | Circle 9 | 163.49 m | `(28,14)`, `(29,14)`, `(29,15)` |
| 3 | Rectangle 4 | 100 m | `(14,4)`, `(15,4)`, `(16,4)`, `(17,4)`, `(17,5)` |

**Gates 1 and 2.** Both circle centres are `√39400 = 198.49 m` away. The visible arc extends to tangent points at `√38175 = 195.38 m`. The entire directly visible arc therefore falls within range. Each side learns three blocks of one circle.

**Gate 3.** The entire north face of rectangle 4 is visible. The sight line from `(700,80)` down its east edge runs along the boundary without entering the obstacle. S1 therefore reveals the additional block `(17,5)`. This is a useful regression test for tangential visibility.

**Fairness.** The two ordinary starting gates receive equivalent information. Gate 3 learns more blocks and a useful warning about the wall directly ahead. That is appropriate to its different position, and league assignments distribute the advantage.

**I support 200 m.** It reveals one nearby obstacle at each gate, provides useful opening navigation and leaves most of the field undiscovered. The survey should supply no moving contacts, temporary pad observations, team labels or global obstacle identifiers. Its result should be invariant under roster changes, opposing assignments and obstacle-array permutations.

## Crossroads reachability calculation

**Crossroads passes at 13.2 m by direct geometry.** There is a simple witness on the existing 1 m grid.

- Gate 1 can travel from `(120,450)` to `(120,80)`.
- Gate 2 can travel from `(1280,450)` to `(1280,80)`.
- Gate 3 is already at `(700,80)`.
- The horizontal segment from `(120,80)` to `(1280,80)` connects all three.

The horizontal route has at least 70 m clearance from the obstacles. The two vertical routes have at least 80 m. All are comfortably inside the field.

Every Crossroads pad centre is at least 15 m inside its gate rectangle. The inset rectangle is convex, so every straight pad-to-centre sweep remains within it. A 13.2 m disc has at least **1.8 m spare clearance** even at the outermost pad.

The existing grid paragraph is sound. The nominal minimum corridor width becomes 26.4 m with tangency permitted. A poorly aligned corridor of exactly that width may still fail grid certification, which the paragraph already explains.

## Boundary and contact identity

**Field boundary — agree.** The conditional knowledge rule and universal V0 provision are compatible with rectangular fields, absolute coordinates, field-edge collisions and the 4-by-4 arena broadcasts. The parked unknown-boundary design will eventually need to settle how broadcasts disclose geography. Nothing additional is required for V0.

**Contact identity — agree as written.** Team-local describes the namespace. Team-wide describes who shares it. Segment-long describes its lifetime. Those properties are compatible.

A stale contact retains its last observed state and tick. A subsequent observation updates the same identity through stun, reboot or disable. A disabled marker remains associated with that identity. No continuous tracking or automatic notification follows from identity persistence. Firing reveals, hit reports and broadcasts still supply only their separately permitted information.

A team can count distinct enemies it has observed and infer a lower bound on roster size. That is legitimate scouting. It learns neither unseen roster entries nor opposing roster indices.

The emissions explanation is faithful to Ken's request and requires no additional simulation mechanism.

---

Q1–Q4 should be corrected before committing. Q5–Q8 are inexpensive clarifications. I would retain all four of Ken's decisions and both proposed numerical values.

NOT YET