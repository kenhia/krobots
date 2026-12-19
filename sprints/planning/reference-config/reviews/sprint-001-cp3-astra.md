## Part 1 — Checkpoint 2 fixes

I reviewed `8ee2572..a9a9dcb`, the sprint record and the builder's wrap-up on korg:5534.

| Finding | Verdict | Assessment |
|---|---|---|
| M1 | **fixed** | Swept grazes are rejected. The scout gap, body graze and polygon corner tests all include genuine inward crossings. |
| M2 | **partly** | The original regression passes. A slower version of the same example still fails mathematically. See N2. |
| M3 | **fixed** | All simultaneous stopping contacts are retained. The permutation test correctly remaps identities before comparing sets. |
| M4 | **fixed** | Closed-form travel calculation, saturation, derived acceleration checks and cell-grid dimension limits address the reported cases. |
| M5 | **fixed** | Canonical endpoint orientation implements the minimum fix requested. All eight argument arrangements of the counterexample are tested. |
| M6 | **fixed** | Non-finite commands are sanitized before movement and counted per unit. The replacement is zero **target** speed, with ordinary braking. |
| M7 | **fixed** | All four collision-chain cases are present, with permutations, independent movers and substantive assertions. |
| M8 | **fixed** | Deployment counts, progress, pad obstruction, exact protection loss, sustainable movement and clearing velocity are now tested. |
| O1 | **partly** | The physical rule is implemented correctly in ordinary cases. Its numerical termination guarantee has a counterexample. See N1. |
| K1, K2 residue | **fixed** | Non-adjacent pad overlap and entry-based impact enumeration are directly tested. |
| K7 residue | **partly** | The intended implementation is present. The new test blocks the floor node, but the old implementation used `round()`. At `(120.5,450.5)` it selects the clear node `(121,451)` and would still pass. Move the centre to `(120.4,450.4)` and adjust the obstruction accordingly. |
| K8, K9, K10 residue | **fixed** | Modified scatter reach, fitted sensor count, complete emitter records, independent shuffles and simulation-entry rules validation all landed. |

**Document audit — passed.** `2ed956d` incorporates the exact O1 paragraph, marked `[council]`, and preserves the following paragraph. The other reference-document changes are version, status and history material. The archived ref-5 is byte-identical to its predecessor. The ruleset is unchanged.

## Part 2 — Ship review

### Verification

I ran the existing compiled executables read-only.

| Check | Result |
|---|---|
| Simulation unit tests | 147 passed |
| Runner replay tests | 2 passed |
| Balanced vs Scout net, seed 20261219 | `0x2d65e34b6912257d` |
| Same, shuffle 777 | `0x2d65e34b6912257d` |
| Swarm vs Swarm, seed 71 | `0xf8f98ccd364853b1` |
| Same, shuffle 1009 | `0xf8f98ccd364853b1` |

The runner reported build `a9a9dcb9e473`. Both segments completed 6000 ticks with zero controller faults. `git diff --check` passed and the working tree remains clean.

I did not rebuild or run `just check`. The new numerical counterexamples below are independently checked calculations against the source. I did not compile additional regression tests.

### N1 — **blocking** — O1 can leave the collision solver in an infinite loop

`movement.rs:272–364, 440–475`

The implementation accepts a pair contact when the relative closing speed exceeds `1e-12`. It independently decides which participants stop by comparing their individual approach components against `5e-13`.

The mathematical argument that at least one must stop is correct in real arithmetic. These particular floating-point calculations do not preserve that implication.

Here is a concrete touching configuration using legal chassis radii, with both units maintaining their current speed and commanding zero turn.

| Quantity | A | B |
|---|---:|---:|
| Radius | 3 | 12 |
| Position | `(500,500)` | `(509,512)` |
| Heading | 0.643501108792981 | 0.6435011087935876 |
| Speed | 1.64849549757066 | 1.64849549757066 |

The contact normal is `(0.6,0.8)`. Evaluating the two expressions as written gives:

| Calculation | Result |
|---|---:|
| Relative closing speed | `1.00000008274037e-12` |
| A's individual approach | `4.99933427988708e-13` |
| B's individual approach | `4.99933427988708e-13` |

The contact is accepted at time zero. Neither body enters `stops`. The next iteration has exactly the same state.

I reproduced those figures with two independent floating-point calculations, including the heading wrapping.

**Fix:** compute the two individual signed normal components once. Use their sum for the closing decision and those same values for participant selection. Make it impossible to retain a body contact without at least one selected moving participant.

Also assert that every successful solver round reduces the moving count. Add this configuration in both body orders.

This is an extremely narrow numerical case, but a simulation engine must terminate on legal commands.

### N2 — **blocking** — The end-of-tick fix still depends on movement speed

`movement.rs:272–288, 333–353`

The new absolute-time calculation improves matters, but the time of the next contact is still recomputed from a rounded intermediate position.

Use the original M2 example, changing only the independent Trooper:

- Start at `(1391.984375,300)`.
- Move right at `0.015625` m/tick, exactly `1/64`.
- Keep the other two Troopers colliding after one third of a tick.

Alone, the Trooper reaches the edge exactly at tick end and stops.

With the unrelated collision, its reconstructed edge-contact time is:

`1.0000000000048506`

That exceeds `1 + TIME_EPSILON`. The contact is discarded and the Trooper retains its speed.

The underlying problem is that a fixed positional rounding error becomes a larger time error as velocity decreases.

**Fix:** calculate contacts against stationary geometry from the original trajectory in absolute tick time while the body remains moving. For recomputed contacts, use a spatial endpoint tolerance as well as the time tolerance. Clamp accepted endpoint events to the available interval.

Increasing `TIME_EPSILON` alone merely moves the failure to another speed.

### N3 — **blocking** — Controllers can recover private engine identities through the public picture API

`sensing.rs:723–745, 799–816`, `segment.rs:121–136`, `lib.rs`

The custom `Debug` implementation correctly excludes the private map keys. The controller nevertheless receives the actual `TeamPicture`, which implements `Clone` and `PartialEq`. The public `sense` function accepts a mutable picture and a publicly constructible `World`.

Consequently, a controller can clone its picture, provide a synthetic observation carrying a candidate `UnitUid`, and distinguish an update to an existing contact from the creation of a new one.

That reveals the relationship between team-local contacts and engine identities. The engine identity encodes team and opposing roster position (`segment.rs:640–642`). Similar probing is possible for obstacle indices.

This requires ordinary safe Rust and the published API. It is separate from T4's question about controllers secretly sharing mutable state.

**Fix:** give controllers an observation-only picture type containing exclusively the permitted records. Keep identity maps, counters and observation-update machinery in the engine. At minimum, make the update machinery inaccessible outside the simulation crate and ensure controller-visible equality cannot compare private mappings.

The existing negative test checks only whether the debug string contains `UnitUid`. It cannot establish this boundary.

### N4 — **blocking** — Circular obstacle discovery supplies the entire parent circle

`sensing.rs:143–155, 221–232, 763–774`

`BlockShape::Disc` publicly contains the original `Circle`, including its centre and radius, alongside the clipping cell.

Ref-6 §4.4 explicitly says:

> A team may infer the rest of a circle from an arc; it is not told.

The current representation tells it directly. For Crossroads obstacle 5, discovering one block immediately supplies `(450,650)` and radius 60.

There is a further distinction for a block whose only visible real boundary contribution is an isolated point. The observation can supply information that the visible point alone would not establish.

**Fix:** retain the complete parent circle privately for sensing. Publish the clipped block as its actual boundary geometry, using clipped straight segments and circular arcs represented by points on those arcs. Do not include a parent-circle record.

The circle test checks discovered cell numbers. It never checks the information contained in those cells.

### N5 — **blocking** — Team identity is a field-array index

`segment.rs:272–280, 402–404, 498, 522–570`, `sensing.rs:57–63, 748–750`

The engine constructs `TeamId` from `gi`, the position of the gate in `field.gates`. This value reaches controllers through `picture.team()`, enemy observations and discovered gates.

Reverse the physical gate array without changing the numbered gates, their geometry or the assignments. The same team now has a different controller-visible identity. Its engine unit identities change too. The public summaries described as ordered by gate actually sort by this index.

The current shuffle reverses the team entries and permutes units. It never changes the field's gate array.

**Fix:** separate storage indices, stable internal team identities and controller-visible team labels. Use the assigned gate number or a stable entrant identity internally. Give controllers segment-local team labels that disclose no gate-array position or unscouted gate assignment. Sort result summaries by actual gate number.

Test the same assignment with the field's gate array reversed and independently with its obstacles reversed. Compare controller-visible records as well as physical state.

### N6 — **blocking** — A visible exterior point exactly at sensor range can be missed

`sensing.rs:440–470, 572–633`

The critical-parameter method is a good design. In exact arithmetic the relevant events partition a boundary piece into intervals on which the visibility decision is constant. Testing the event points handles isolated visibility, and testing the interval interiors handles visible stretches.

The implementation loses some event points before its boundary tolerance can help.

Use Crossroads obstacle 1 and a unit with only its 40 m proximity sensor at `(580,450.2)`.

The west face of block `(15,11)` runs from `(620,480)` to `(620,440)`. The point `(620,450.2)` is exactly 40 m away and visible. Every other point of that face is beyond range.

The segment/range-circle quadratic at lines 449–456 produces a discriminant of:

`−9.313225746154785e-10`

It should be zero. The code therefore adds no range-contact parameter. Neither endpoint nor the remaining candidate midpoints supplies the missing point.

Ref-6 makes the range boundary inclusive.

**Fix:** use a projection and closest-distance calculation for segment/circle intersections, treating a tangent within the existing spatial tolerance as one event. Apply equivalent roundoff treatment to circle/circle and line/arc tangencies before rejecting or evaluating inverse trigonometric functions.

Add the example, then move the observer slightly closer and slightly farther away.

I found no general route through the hidden face of an ordinary convex obstacle. The implementation keeps the target obstacle in the occluder set and searches real exterior pieces only. The artificial grid edges do not independently trigger discovery. Those decisions are correct.

### N7 — **blocking** — Segment construction bypasses field validity

`segment.rs:256–316`

`Segment::new` checks the rules, team count, assigned gates, rosters and schedule lengths. It never calls `check_field`.

A field with 24 coincident pads, duplicate obstacle numbers or overlapping gates can therefore reach the actual simulator despite the checkpoint 1 fixes. A schedule checks that a pad exists, without establishing that its position is usable.

The close-quarters tests demonstrate the bypass. They deliberately construct a field that fails several reference validity requirements and successfully run it through the public constructor.

**Fix:** validate the field before building schedules or discovery blocks, returning a field-specific setup error. If repeated validation is expensive, accept a previously validated field object. Give synthetic test scenes a private test-only construction route.

The current runner uses a valid Crossroads fixture, so its recorded results are unaffected. The public simulation entry point still needs to enforce the agreed prerequisites.

### N8 — **blocking** — The replay hash does not cover the claimed state

`segment.rs:581–636`, `krobots-run/src/lib.rs:55–61`

The hash covers a useful subset of state. The claim that agreement establishes equality of everything simulated this sprint is too strong.

| Omission | Why it matters |
|---|---|
| Discovered block geometry | Only obstacle identity and cell coordinates are hashed. Different clipped geometry can produce the same hash and different controller decisions. |
| Discovered gate maximum corner | The minimum corner is hashed. A changed width or height is missed. |
| Observed pad radius | The reported disc is incompletely represented. |
| Private contact and obstacle associations | Equal current observations with different underlying associations can update different contacts on the next tick. |
| Controller state | `WandererUnit.next`, `stuck` and `escape` all affect future commands. None is represented. |
| Collection boundaries | Variable-length records lack explicit counts or equivalent delimiters. Distinct record structures can produce the same sequence of words. |

Velocity and protection expiry deserve a different treatment. They can be derived from other state and fixed inputs under the current implementation. I would still hash velocity directly because it is an explicit sensor input and will be a beam input.

**Fix before ship:** hash the complete canonical engine-managed state and complete observation records, including stable identity associations and collection lengths. Directly compare complete pictures in replay tests too.

For controllers, either provide a deterministic state contribution from the controller trait or explicitly define this as an engine-state hash and independently compare the test team's controller state. Sprint 003 can settle general controller serialization.

Add mutation tests demonstrating that changing one revealed vertex, gate extent or identity association changes the comparison.

### N9 — **blocking** — The runner omits the required unmetered label

`crates/krobots-run/src/main.rs`, ruleset §8, ref-6 §6

Ken's pre-league exception explicitly requires results to be labelled unmetered. The actual runner output contains no such label.

**Fix:** print `compute: unmetered` in every result and assert its presence in a runner-output test.

This is a small change and should be done now.

### N10 — **non-blocking** — The obstacle identity tie-break is incomplete

`sensing.rs:960–994`

Fresh obstacles are ordered by their first discovered cell and that cell's geometry. Equal keys retain the preceding obstacle-index order.

The field rules do not prohibit overlapping static obstacles. Consider two rectangles with the same west, north and south edges but different east edges. An observer west of both can discover identical first blocks of both obstacles. Their local identities then depend on array order. Later discovery of their different extents makes that choice observable.

**Fix:** compare all newly observed geometry in canonical order. Where two obstacles remain genuinely indistinguishable, retain an unresolved equivalence until observations distinguish them, or bring an explicit field-authoring restriction against overlapping obstacle interiors to the council.

The latter is considerably simpler for V0. Crossroads does not require overlapping obstacles.

Do the full observed-geometry comparison now. The remaining indistinguishable-parent case can wait for sprint 002 if Crossroads remains the only playable field.

### N11 — **non-blocking** — Roster names are insufficient to identify a gate assignment

`segment.rs:311–315, 683–700`

Sorting the assignment by gate is correct. The competition seed, field identifier and individual event derivation are also suitable for V0.

The assignment currently identifies entrants by roster display name. Two different teams can field the same roster, use different programs and exchange gates. Their assignment then hashes identically.

Ruleset §1 says the segment seed differs across assignments.

**Fix:** supply a stable entrant identity independent of roster name, program name, listing order and gate. Use `(gate number, entrant identity)` in the seed derivation. Keep that identity private from controllers.

Settle this before sprint 002 begins using random outcomes. It is cheap enough to do now.

### N12 — **non-blocking** — Gate discovery assumes the observer is outside the rectangle

`sensing.rs:23–26, 887–899`

A visible point inside a region implies a visible boundary point along the same ray when the observer starts outside the region. The argument does not hold when the observer is inside.

For example, a proximity-only unit at the centre of gate 2 is 60 m from its nearest boundary. The gate marking is beneath it, but the boundary search finds nothing.

Ordinary continuous approaches will usually have discovered the gate earlier. The sensing predicate should nevertheless implement the stated rule for any valid snapshot.

**Fix:** discover the enemy gate if its closed rectangle contains the sensing unit's centre, or if its boundary search succeeds. Apply the analogous containment case when checking a previously observed pad's cleared location.

Cheap enough to do now.

### N13 — **non-blocking** — Some sensing and replay tests admit false positives

| Test | Weakness | Improvement |
|---|---|---|
| `sensing.rs:1179` | The nearer enemy behind the observer also screens the farther enemy. An implementation combining the long range with the all-round arc could still pass. | Put the two rear targets on different bearings, or run them separately. |
| `sensing.rs:1300` | The west-face block can also be seen around the lower screen near `(620,480)`. Discovery does not establish that the narrow gap was used. | Screen both ends of the block and add a control where closing the opening removes discovery. |
| `sensing.rs:1322` | The circle test permits almost every expected cell to go missing. | Assert the complete expected cell set and the permitted clipped geometry. |
| `sensing.rs:1353` | The own and unused gates are outside the observer's range. | Put an observer within range of each and assert exclusion. |
| `sensing.rs:1394` | Staleness is tested without reacquisition. | Bring the contact back after a gap and verify the original identity. |
| `segment.rs:826` | Both controllers stand still. Some incorrect observation/movement interleavings would give the same result. | Use moving controllers that record the positions they were given before movement. |
| `segment.rs:914` | A string check for `UnitUid` misses numeric identity leakage and the public API in N3. | Exercise the actual restricted controller-facing type. |

The first two are particularly worth fixing now.

**The planted-fault result is acceptable in principle.** A focused sensing test that reliably fails when the contact tie-break is removed is good evidence. A 6000-tick replay need not independently trigger every branch.

I would add a short deterministic segment fixture in which two new enemies become visible together, with their spatial order deliberately opposite their engine order. Compare the resulting contact identities in both team orders and several unit permutations. That is stronger and cheaper than trying seeds until Wanderer happens to produce the desired encounter.

## Tick and controller verdict

The tick's principal sequencing is correct.

- All teams deploy before the sensing snapshot is constructed.
- Protection expiry and recharge happen before sensing.
- Every team's observations are built before any controller runs.
- Friendly reports and physical positions remain unchanged during command collection.
- Movement resolves together.
- Gate-exit protection loss happens before the empty weapon stages.

The weapon stages are in the right place. Sprint 002 must replace the unconditional active state at `segment.rs:395` and unconditional controller execution at line 484 with the actual lifecycle rules. Stunned units remain stationary blockers. Disabled units remain observable markers and must be excluded from movement.

I found no enemy component list in `Observation`, no direct enemy energy or reboot disclosure, and no live score or random state in `View`. N3–N5 are the information-boundary exceptions.

The current `Wanderer` factory also controls XS units. I accept that as a sprint 001 test harness, since the roadmap explicitly schedules the fixed scout controller for sprint 003. It must remain identified as test behaviour until the league controller takes over.

## Council rulings

### S1 — Agree. Tangential sight is clear.

Add to ref-6 §4.4:

> A sight line is blocked when its open segment passes through the interior of a vision-blocking footprint or obstacle. Touching a boundary at a point, or running along it without entering the interior, does not block sight.

This applies to ordinary sensing and discovery. It does not change beam contact geometry.

### S2 — Agree. Positive observation establishes clearance.

Replace the relevant sentence in ref-6 §2.1:

> A previously observed launch pad is recorded as open on the first observation step in which it is no longer closed and a sensing unit can see any point of its former disc within a single sensor's range and arc. Until then, its last closed observation remains in the team picture.

Lack of a current observation does not establish that the pad has opened.

### S3 — Agree. Friendly pads are included.

Add to ruleset §6.1:

> Observed launch pads include a team's own launch pads. Knowledge of its own deployment schedule is separate from its observations of the field.

### T1 — Agree. One sensing pass per tick.

Replace ruleset §10.1 step 2:

> Build ordinary observations once, from the shared state after every team's step 1. Deliver reports and firing reveals due this tick and update each team's picture before any coach or controller runs.

Replace step 7:

> Record this tick's events for delivery at the next observation step as required by the rules, including hit reports, firing reveals and reportable state changes. Test for segment end. Do not perform another ordinary sensing pass.

The qualification about reportable changes matters. An enemy state change must not become an automatic hit confirmation.

### T2 — Agree for active units, subject to Ken's existing stunned-unit restriction.

Ruleset §7 already limits a stunned unit's report to its condition and scheduled return. I would preserve that restriction.

Replace the friendly-status bullet in §6.2:

> A team always knows its own roster, each unit's deployment state and its last reported status. A waiting unit's pad and deployment tick are known. An active unit, including a protected one, reports its position, heading, velocity, current IP, energy and protection flag at the observation step. A stunned unit reports only its condition and scheduled return. A disabled unit reports its final change of state. Earlier reports may be retained with their observation ticks. Hit reports remain subject to §5.3.

Add friendly energy now. Current IP and the other states belong with sprint 002.

The present friendly report contains roster indices and statuses. The eventual coach interface must also have access to the team's actual roster designs.

### T3 — Agree. Add the number of participating teams.

Ruleset §2 already establishes field boundary and own-gate knowledge. Replace its first unknown-field sentence with:

> At the start of a segment each team knows the field boundary, its own gate area and inward heading, its own deployment pads and schedule, and the number of participating teams. It receives no field identifier, other gate locations or assignments, obstacle list or opposing roster information.

The team count is useful for legitimate tactics and does not compromise scouting. The controller-facing team labels should follow N5.

### T4 — Agree. Isolation is an author obligation in pre-league.

Add to ref-6 §6:

> In the pre-league build, team authors are responsible for deterministic controllers and coaches and for respecting the permitted communication channels. Each controller and coach may retain its own private state within a segment. They must not share mutable state, communicate through side effects, inspect simulator internals, use external randomness or time, or retain information across segments. The simulator supplies a restricted observation interface. Enforcement of arbitrary team code is deferred to the sandboxed league build.

This does not excuse an avoidable information leak in the interface the simulator supplies.

### M6 — Document the convention. No scoring consequence in V0.

Add to ref-6 §6:

> If either number in a movement command is non-finite, the engine replaces the entire movement command with target speed zero and turn zero and records one controller fault against that unit. The ordinary movement rules, including braking, still apply. In the pre-league build a controller fault carries no scoring penalty.

This matches the implementation. An instantaneous forced halt would give invalid commands a braking advantage.

### Ruleset §10.2 — Align with O1.

Replace the second bullet with:

> In V0, a contact stops movement only when continued relative motion would cause overlap. Of the units involved, only those whose own velocity points into the contact stop, as specified in the reference configuration §5. Simultaneous contacts are resolved together using the velocities before any stop is applied. There is no pushing, transfer of motion or other collision effect, and no team-order priority.

## Disposition

For korg:5523, fix N1 and N2. For korg:5524, fix the picture boundary, circular geometry disclosure and missed inclusive contact in N3, N4 and N6. For korg:5525, fix N5 and N7–N9.

The ordinary Crossroads runs are encouraging, and the snapshot architecture is sound. The outstanding problems affect termination, the agreed fog-of-war boundary and the evidence used to certify replay. Those are core deliverables of sprint 001.

CHECKPOINT 3: FIX FIRST