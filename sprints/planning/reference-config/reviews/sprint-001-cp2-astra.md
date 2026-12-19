## Part 1 — Checkpoint 1 fixes

I reviewed the commits through `8ee2572`, the sprint record and the builder's handoff on korg:5532. All 108 tests passed when I ran the existing compiled test executable. I did not rebuild or run `just check`. The working tree remains clean.

| Finding | Verdict | Assessment |
|---|---|---|
| K1 | **fixed** | Pad count, containment, separation, deployment order and reservation radius are checked. Add a non-adjacent overlapping pair to catch an implementation that compares only consecutive pads. |
| K2 | **fixed** | Unique gate and obstacle numbers, minimum gate count and entry-based impact enumeration are implemented. The duplicate-number impact test exercises rejection before enumeration, so it would survive a return to number-based enumeration. |
| K3 | **partly** | The original malformed-input cases are addressed. Positive finite inputs can still cause excessive or unbounded computation. See M4. |
| K4 | **fixed** | The all-vertices-against-every-edge test establishes strict convexity and rejects both counterexamples in either winding. |
| K5 | **fixed** | Additive statistics use canonical component order. Sensors and emitters retain their declared order. The regression test exercises the original rounding difference. |
| K6 | **partly** | The projection error is fixed exactly as requested. A separate direction-dependent rounding case remains in the orientation calculation. See M5. |
| K7 | **fixed** | Pad-to-centre sweeps, grid certification, surrounding-node search and both corridor cases are present. The off-grid centre test would also pass with the old single-node search because the surrounding field is clear. |
| K8 | **fixed** | Scatter comes from the catalogue, the tolerance is documented and the requested parameter changes are exercised. The zero-scatter L2 test should assert reach 628 m as well as impact tick 60, since the latter is unchanged. |
| K9 | **partly** | Nearly all requested coverage landed. `unit.rs:733` introduces another unchecked `zip`, so dropping S3 from the fitted sensors can pass. Assert four sensors including proximity. The complete fitted-emitter comparison covers B3 alone. |
| K10 | **fixed** | Duplicate catalogue IDs are detected by `Rules::check`, and the multi-violation shuffle preserves directed impacts. The eventual simulation entry point must enforce that validation before building units. The shuffle would be stronger with separate gate and obstacle reversals. |

The builder's account of which tests were seen failing is reasonable. The explanation that all the other tests required new violation kinds is too broad. Several K7–K10 tests exercise existing functionality and could have been run against the earlier implementation with minor API-name adjustments.

**Document audit — passed.** `b2df194` incorporates A1–A5 word for word, allowing for wrapping, the v7 label and the `[council]` markers. The other document changes are version, status and history material. No `[Ken]` or `[agreed]` marker moved. Both archived drafts are byte-for-byte identical to their respective predecessors.

## Part 2 — Movement and deployment

The five-step movement calculation is substantially correct. The speed, acceleration, reverse and turn limits agree with ref-5. The energy cap preserves direction and overrides braking. Movement charges for elapsed travel before a stop, and final velocity reflects the stop. `halt` clears both speed and velocity. Its connection to actual stun and disable transitions remains future work, as the sprint record says.

I found three movement issues that should be fixed before sensing.

### M1 — **blocking** — A perfect graze stops a moving unit

`movement.rs:366–385, 391, 436–439`

The already-touching branch correctly distinguishes inward motion from tangential motion. The swept branch accepts a zero quadratic discriminant as a collision.

A zero discriminant means the paths touch at exactly one instant without entering overlap. Ref-5 §5 expressly permits that motion.

There is a particularly good regression case using Crossroads itself. Take two closed pads at `(165,435)` and `(165,465)`. An XS scout moves from `(164,450)` to `(166,450)`.

The combined radius is 15 m. At half a tick the scout touches both pads exactly. It fits through the stated 6 m gap.

The current solver stops it at `(165,450)` and clears its speed.

The same problem affects other bodies, circular obstacles and polygon vertices. It also undermines the exact-width corridor that K7 now certifies.

**Fix:** accept a swept contact only when the relative trajectory enters the interior. Reject exact tangency and handle rounding near tangency consistently, while retaining genuine shallow crossings.

Test the scout example, a body-to-body graze, a polygon corner and a slightly inward variation of each.

### M2 — **blocking** — An unrelated collision can change a unit's final velocity

`movement.rs:217–269, 323–329`

The solver discards contacts beyond `remaining` before applying `TIME_EPSILON`. A contact that should occur at the end of the tick can therefore disappear after another collision subdivides the tick.

Consider an open 1400 m field and three Troopers.

- A starts at `x=1391`, moving right at 1 m/tick. Its radius is 8 m.
- B and C are elsewhere, 17 m apart, approaching head-on at 1.5 m/tick each.

Alone, A reaches the field edge at exactly tick end and stops.

B and C collide after one third of a tick. Following that advance, the recomputed figures for A are:

| Quantity | Value |
|---|---:|
| Remaining tick fraction | 0.6666666666666667 |
| Time to edge | 0.6666666666667425 |
| Difference | 7.57 × 10⁻¹⁴ |

The contact is discarded at line 254. A ends at the same position with speed **1 instead of 0**.

That changes beam accuracy and the next tick's acceleration. It also makes a distant collision relevant to an otherwise independent trajectory.

**Fix:** retain contacts through `remaining + TIME_EPSILON`, clamp accepted event times to the available interval, and use the same endpoint convention throughout the solver. Consider calculating moving positions from their tick-start positions and absolute elapsed time to reduce accumulated rounding.

Add the example above and compare A's complete outcome with and without B and C.

### M3 — **blocking** — Simultaneous contact identity depends on array order

`movement.rs:151–154, 267–281, 314–321`

The physical stop set is resolved together. The reported `MoveOutcome.stopped_by` selects the lowest array index within each contact category.

Take three S units of radius 5 m:

- A starts at `(99,100)` and moves right at 2 m/tick.
- B is stationary at `(106,108)`.
- C is stationary at `(106,92)`.

At half a tick A reaches `(100,100)` and contacts both B and C. Each separation is exactly 10 m.

Exchange B and C in the input array. Even after mapping indices back to their original identities, the reported blocker changes.

The same defect applies to simultaneous obstacles and pads. The existing permutation test misses it because its scene lacks a same-category tie.

**Fix:** report the complete set of simultaneous stopping contacts, with stable identities or indices that callers can remap into an unordered set. Alternatively, report a multiple-contact result if individual identity is unnecessary. Keep this information internal unless the observation rules authorize disclosure.

The physical resolution already has the right simultaneous structure for this case.

### M4 — **non-blocking** — K3 still has finite-input termination holes

`validity.rs:626–633, 686–697`, `field.rs:87–108`

`Rules::check` accepts a positive finite speed cap of `1e-9`. Covering even 180 m then requires more than 180 billion movement steps. The counter in `steps_to_cover` is a `u32`.

There is also a separate cell-grid case. A sufficiently wide rectangle with a height below half a cell produces an enormous column count and zero rows. The product passes the allocation guard, leaving an enormous empty outer loop.

Neither occurs with ref-5 and Crossroads.

**Fix:** bound impact computation with a checked analytical calculation or bounded search, reject unrepresentable tick counts and check flight-time addition. Require both rounded grid dimensions to be positive and individually bounded before iteration.

### M5 — **non-blocking** — K6's orientation predicate still has a direction-dependent case

`geom.rs:338–353`

The original projection defect has gone. The cross product used to establish collinearity can itself round differently when the segment is reversed.

An exact binary example uses `e = 2⁻⁴⁶`:

- A = `(0,0)`
- B = `(100,300)`
- C = `(1+e, 3+3e)`
- D = `(1+e, 4)`

C lies exactly on AB. The forward orientation of C evaluates to zero. Reversing AB gives approximately `−3.638 × 10⁻¹²`, on the same side as D. The intersection disappears.

**Fix:** use a robust orientation predicate for this shared geometry operation. At minimum, canonicalize segment endpoint order before evaluating it so endpoint reversal cannot change the verdict. Add the example in all endpoint and argument permutations.

I would address this alongside sensing's boundary tests.

### M6 — **non-blocking** — Invalid movement commands can corrupt simulation state

`movement.rs:168–184, 199–205`

A NaN target speed or turn survives floating-point clamping. It can produce a NaN displacement, position or velocity and defeat subsequent geometric comparisons.

The current controller population is trusted, but an accidental invalid calculation in one controller should not contaminate the shared simulation.

**Fix:** require finite command values at the controller boundary, with a documented deterministic response to an invalid command. My preference is to reject the command and substitute zero target speed and zero turn, recording a controller fault.

### M7 — **non-blocking** — The contact tests need a genuine collision chain

`movement.rs:707–899`

The current three-body test has two colliding units and an unrelated free mover. The crowd test checks termination and separation, but an implementation that stops everyone immediately could satisfy its principal assertion.

Add these cases with expected positions, speeds and energy charges:

1. A moving unit reaches a wall, then a following unit reaches the newly stationary unit later in the same tick.
2. Three touching units approach a wall together. Stopping the front unit creates a succession of zero-time contacts.
3. Two opposing units contact a third simultaneously.
4. A unit is pinned between a wall and another unit, then attempts to move tangentially on the following tick.

Run each in every body permutation. Include at least one independent unit that must receive its entire movement allowance.

The existing solver's termination argument is sound for finite valid inputs under the current rule. Each successful round removes at least one moving body, including zero-time rounds. I found no general loss of remaining time apart from the endpoint issue in M2.

The comment at lines 709–710 also needs correcting. An 18 m centre separation and 16 m combined radius at 3 m/tick closing speed give contact after **two thirds** of a tick.

### M8 — **non-blocking** — Several positive tests have weaker assertions than their names suggest

| Test | Incorrect implementation that could pass | Smallest improvement |
|---|---|---|
| `deployment.rs:258–296` | Heavies remain stationary, scheduled pads are ignored, or the last deployments occur after tick 46. | Assert 72 bodies on tick 46, actual forward progress, and an intentional collision with a scheduled closed pad. |
| `deployment.rs:333–363` | Protection expires several ticks after the gate exit, provided it expires before tick 60. | Assert the first outside movement step and loss on that same step. The stated Trooper exits on tick 15. |
| `movement.rs:910–929` | The sustainable design never reaches or maintains top speed. | Exercise a Trooper as the positive case and check sustained speed over the late interval. |
| `movement.rs:932–939` | `halt` leaves stale velocity. | Initialize a nonzero velocity and assert that it is cleared. |

## Numerical conventions and deployment verdict

I accept all three epsilon magnitudes for V0, subject to the corrections above.

| Constant | Assessment |
|---|---|
| `CONTACT_EPSILON = 1e-9 m` | A reasonable positional tolerance. It can stop inward motion fractionally early. |
| `TIME_EPSILON = 1e-12 tick` | Reasonable for grouping simultaneous events. It needs consistent application at tick boundaries. |
| `TANGENT_EPSILON = 1e-12 m/tick` | Reasonable for suppressing residual normal motion from trigonometric rounding. |

The tangent convention permits microscopic inward creep. Its nominal allowance over 6000 ticks is 6 nanometres, plus floating-point rounding. That is immaterial at ref-5 scales. I found no credible way for a legal unit to tunnel through an obstacle using these tolerances. A long-running near-tangent regression test would still be worthwhile.

**Deployment itself is correct at this checkpoint.** Scheduled pads are separate 12 m discs, unused pads are absent, and the deployment tick excludes the opening pad from the closed list. Spawn position, heading, energy and stationary velocity agree with §2.1. Protection expires at the start of `D + 60` or upon centre exit during movement, includes the rectangle boundary and cannot return.

I found no additional team-order dependency in the deployment helpers. The tick driver must construct the complete post-deployment snapshot for all teams before observations. Opacity, protected observations, firing eligibility and emitter readiness belong to their scheduled later work.

## O1 — Stop only units whose own motion carries them into contact

I agree with Claude's leaning. The builder implemented the present wording correctly. I recommend changing the rule.

Under the current rule, a faster unit gains a repeatable means of braking another unit from behind. The victim loses its speed and must accelerate again. A cheap pursuit unit can interfere with a much more valuable unit without getting in front of it.

Under the proposed rule, the rear unit stops and the front unit continues. There is no momentum transfer and no shoving past. A genuine head-on collision still stops both. A stationary blocker remains effective. A unit can still deliberately obstruct another by occupying its future path.

The important distinction is between determining whether a collision exists and determining which participants stop. Relative motion answers the first question. Each participant's own velocity answers the second.

**Replace the first paragraph under “Units colliding with each other” in ref-5 §5 with:**

> **Units colliding with each other.** All units move together. The engine advances to the earliest contact in the tick at which continued relative motion would cause overlap. For every such simultaneous contact, using the velocities immediately before resolving any of them, a unit stops where it is with speed zero if its own velocity has a positive component along the line from its centre toward the other unit's centre. A unit moving away or tangentially keeps its velocity unless another simultaneous contact stops it. All required stops take effect together. No unit imparts motion to another. The engine recomputes contacts at that instant and continues until the tick's movement is used up. No team or array order is involved.

Keep the following paragraph about touching, separation and stationary contacts.

For implementation, form the union of required stops from the shared pre-contact snapshot. Ensure the numerical closing test and the individual approach tests cannot accept a collision while selecting zero moving participants to stop. Otherwise the new rule could introduce an infinite zero-time loop.

Replace the current rear-end test with one that contacts halfway through the tick. Two Troopers starting 16.5 m apart at speeds 1.5 and 0.5 m/tick give a simple example. The rear travels 0.75 m and stops. The front travels its full 0.5 m and retains its speed.

For korg:5523, fix M1–M3 and incorporate the O1 ruling before sensing relies on movement outcomes. I have no separate blocking finding against korg:5522.

CHECKPOINT 2: FIX FIRST