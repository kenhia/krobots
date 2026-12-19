# Sprint 002, checkpoint 2

**One blocking finding.** The beam geometry can miss an exact tangent, turn a genuine tie into a hit or foul, and reject a contact exactly at maximum range. The remainder of the beam implementation is sound against ref-8.

I reviewed both commits and the builder's handoffs, korg:5558 and korg:5559. I also ran the existing test binaries and release runner without rebuilding or modifying the working tree.

| Independent check | Result |
|---|---|
| Simulator unit tests | 222 passed |
| Replay tests | 5 passed |
| Seed 20261219, ordinary | `0x741ad56ff2c8f089` |
| Same seed, shuffle 99231, both field arrays reversed | `0x741ad56ff2c8f089` |
| Beam batteries against Beam batteries, ordinary and shuffled | `0x6b002b76c7aa891e` |
| Scripted demonstration, shuffle 31337, both field arrays reversed | `0xd7ab852478f9006b` |

The ordinary run reproduced the reported 391 shots, 90 hits, 69 valid hits, 27 fouls, 43 life events and zero faults. I did not independently repeat the planted mutations or the formatting, lint and doc-test gates.

## Part 1. Checkpoint 1 fixes

| Finding | Verdict | Review |
|---|---|---|
| A1 | **Fixed** | `movement.rs:414–425` canonicalizes both speed and velocity at rest. `segment.rs:2473` checks the actual enemy-visible bits across active, stunned and disabled states. |
| A2 | **Fixed** | `segment.rs:459–486,1002–1016,1063–1109,1139–1141`. The per-hit record has the requested provenance, power, validity and starting life state. Nonlethal and grace-invalid hits survive. Scripted hits remain separate. |
| A3 | **Fixed** | `segment.rs:2544`. The depleted Skirmisher fixture establishes 10, 10.5, 84.5 and 85, including the first controller call after reboot. |
| A4 | **Fixed** | `segment.rs:2658`. The simultaneous-hit fixture checks the individual transition counts, grace, reboot-before-disable ordering and permutations. The second unit has exhausted its reboots, so its last transition is correctly a disable. |
| A5 | **Fixed** | `validity.rs:1407`. The 13 m clearance fixture distinguishes the 12 m and 13.2 m checks and requires exactly the four expected violations. |
| A6 | **Fixed** | `krobots-run/src/lib.rs:237`, `main.rs:71–81`, `tests/replay.rs:224`. The CLI enforces the demonstration pairing, including when options arrive in a different order. |
| A7 | **Fixed** | `config.rs:87–98`, `unit.rs:309–323`, `life.rs:148–158,216`. Wide percentage arithmetic and validation of the latest deadlines cover the reported overflow cases. |
| A8 | **Fixed** | `segment.rs:2597`, `sensing.rs:915–927,1095–1103`. The test exercises actual segment construction over multiple seeds, assignments and observers. The comment now makes the narrower, supportable claim. |
| Q1 | **Fixed** | Reference configuration §9.1, lines 689–694. Exact agreed paragraph, allowing for line wrapping. The complete rule-document diff contains those six added lines only. No existing marker moved. |

## Part 2. Findings

### B1 — **blocking** — Beam geometry loses exact contacts through ordinary floating-point rounding

`crates/krobots-sim/src/beam.rs:71–83,88–114,163–204`  
`crates/krobots-sim/src/geom.rs:29–30`

The formulas are correct in real arithmetic. The comparisons assume that evaluating a heading and projecting a point onto the resulting ray preserves exact geometric equality.

It doesn't, even for an axis-aligned shot.

Consider this entirely legal arrangement.

| Object | Centre | Radius |
|---|---|---:|
| Firer | (300, 300) | Any |
| Upper M unit | (200, 292) | 8 |
| Lower M unit | (200, 308) | 8 |

Fire west at heading π. The footprints touch one another at (200, 300). The beam is tangent to both at 100 m. Their centres are equally distant.

Ref-8 §4.5 requires **no hit and no foul**.

Using the implementation's arithmetic, I independently get:

| Target | Absolute transverse distance | Computed result |
|---|---:|---|
| Upper | 7.999999999999988 | Contact at approximately 99.999999554 m |
| Lower | 8.000000000000012 | Rejected |

The cause is the tiny nonzero value of `sin(π)`, amplified by the square root in the circle intersection calculation.

The upper unit wins outright. Make that unit a teammate and an otherwise harmless tie becomes a foul. With only the lower unit present, the beam passes through a tangent that should have stopped it.

There is a separate exact-range failure, without tangency.

- Firer at (100, 300).
- B1 aimed at heading `atan2(3, 4)`.
- M target centred at (220, 202).
- The first boundary point is (220, 210), exactly 150 m from the firer.

I get a computed entry distance of `150.00000000000003`. Line 176 rejects it.

Polygon clipping has the same class of problem. A westward beam commanded along the top edge of a rectangle can be classified as departing immediately from the rectangle's supporting half-plane.

The existing tests use an exactly representable eastward direction for most boundary cases. The diagonal polygon test constructs its direction directly. Neither exercises these failures.

**Fix before korg:5551.**

Introduce a named spatial tolerance for beam geometry, `BEAM_EPSILON = 1e-9 m`, consistent with the existing movement, sight and route conventions.

- When a circle's transverse clearance differs from its radius by at most the tolerance, treat it as a tangent and set the half-chord to zero. Apply this on **both** sides of the radius. Merely relaxing the rejection comparison leaves the square-root error intact.
- Apply a spatially meaningful tolerance to polygon clipping, including collinear travel and vertex contact. Normalize edge distances or scale the tolerance by edge length.
- Accept an entry within the tolerance of maximum range and canonicalize it to maximum range.
- Resolve equal-distance candidates relative to the actual minimum contact distance, then the actual minimum centre distance among eligible footprints. Avoid a running pairwise approximate-equality comparison, which can introduce iteration-order dependence.
- Apply obstacle and edge precedence to that same nearest-contact group.

Add the two fixtures above, reverse both footprint orders, exchange friend and foe, mirror the directions, and include an actual polygon-edge tangent. Also test misses and separations comfortably outside the tolerance.

Suggested addition to ref §4.5:

> [council] In V0 beam geometry, a spatial discrepancy of at most `1e-9 m` is treated as equality when testing boundary contact, maximum range and contact ties. A ray within this tolerance of tangency is treated as tangent. For a tie, compare every candidate with the least contact distance, then every remaining footprint with the least centre distance. Numerical tolerance must not make the result depend on collection order.

### B2 — **non-blocking** — The replay declaration omits the test controller's firing mode

`crates/krobots-run/src/lib.rs:80–94,151–154,263–274`  
`crates/krobots-sim/src/segment.rs:104–115,1262–1264`

`WandererUnit` now holds four persistent fields. Its `replay_state()` declares three.

`holds_fire` changes future commands. Two otherwise identical deployed controllers with different firing modes can have identical declared state until a shot produces some other difference.

There is a mitigating point. `hold_fire` is a fixed match input, and the runner records it separately. The existing replay comparisons assume identical fixed inputs. This does not invalidate the demonstrated shuffle results.

Nevertheless, the controller's own declaration should be complete under the N8 contract.

**Fix now.** Include `holds_fire` in `WandererUnit::replay_state()`. Add a test comparing two otherwise identical matches, with empty scripts in both and different firing modes, after their first deployment but before any legal shot.

Their controller states and hashes should differ.

### B3 — **non-blocking** — No test establishes independent emitters or energy priority

`crates/krobots-sim/src/segment.rs:1307–1338`  
`crates/krobots-sim/src/segment/combat_tests.rs:47–49,439–486,538–593`

The implementation takes requests in order, charges immediately and keeps per-emitter readiness. I agree with it.

The dedicated combat fixtures use Troopers with one B2 each. The extra requests exercise invalid emitter numbers and duplicates. They never establish that two real emitters can fire independently.

The ordinary replay proves reproducibility, not the intended allocation of energy.

A builder could accidentally sort requests by emitter number, give a unit one shared cooldown, or accept only its first legal shot without these focused tests detecting the mistake.

**Fix now, before mixed beam and lob requests arrive.** Use the reference Beam battery, with five B1 emitters, and arrange the following post-movement energy balances.

| Energy | Requested emitters, in order | Expected fired emitters | Energy left |
|---:|---|---|---:|
| 16 | 4, 1, 3 | 4, 1 | 0 |
| 16 | 3, 1, 4 | 3, 1 | 0 |
| 40 | 4, 3, 2, 1, 0 | All five | 0 |
| 8 | 4, 4, 1 | 4, one duplicate fault | 0 |

Check the individual ready ticks. A refused emitter remains ready. A second emitter can fire while the first is cooling down.

Also fire two accepted emitters in both request orders and compare each emitter's draw by its identity. The current draw-independence test changes the number of other requests but never exchanges two accepted emitters on the same unit.

Remember that the canonical shot log is sorted by emitter. Ascending log order is correct even when affordability was decided in another order.

### B4 — **non-blocking** — The combat hash test does not exercise the hit log

`crates/krobots-sim/src/segment/combat_tests.rs:658–691`  
`crates/krobots-sim/src/segment.rs:1259–1286,1341–1425`

The test fires north on tick 2 or 3. Neither shot hits anything. Both hit logs are empty.

Meanwhile both the cooldown and the shot log change. Hashing either one is sufficient to pass the assertion. Removing hit-record hashing entirely also passes.

The implementation itself hashes the cooldown vector and all the fields of both records, including the distinction between a hit and miss, the draw, the grace flag and the target's starting life.

**Fix now.** Construct one segment containing a genuine hit. Record its hash, then independently change and restore one item at a time:

- one emitter's ready tick;
- one shot's recorded draw or outcome;
- one hit's validity flag;
- one hit's launch position or starting life;
- the fault count.

Each isolated change should alter the hash. Each restoration should recover it.

This will become particularly valuable when the same hit log acquires lob records.

### B5 — **non-blocking** — Post-movement firing and mutual stuns deserve direct tests

`crates/krobots-sim/src/segment.rs:912–959,984–990,1052–1109`  
`crates/krobots-sim/src/segment/combat_tests.rs:47–49,359–383,495–528,604–656`

The dedicated gunners all request zero speed. The standalone crossing-speed test validates the vector arithmetic but cannot establish which velocity the segment passes to it.

Similarly, the exchange test establishes that each side eventually suffers a stun. It does not require two opponents to stun one another on the same tick.

The code gets these cases right. The tests leave room for a regression.

**Fix now if inexpensive.** Add three small segment fixtures.

1. A target moves across a beam this tick. Compute the expected contact distance and chance from the resulting position and velocity. Repeat with a moving shooter and stationary target to establish that shooter velocity is excluded.
2. A protected unit crosses its gate boundary in step 4 and successfully fires in step 5. A unit stopping just inside remains refused. Include a movement-energy case where the unit could afford the shot before movement but cannot afterwards.
3. Two opponents at 2 IP fire B2s at one another on a tick whose draws both succeed. Require two valid records, both starting `Active`, and two stuns on that exact tick. Repeat with reversed entries and unit storage.

For the last fixture, let one unit fire on its actual reboot tick once its cooldown is already over. The present short-reboot test correctly establishes refusal when its cooldown is still running. It does not establish successful firing when ready on return.

### B6 — **non-blocking** — Validation of configurable beam rows is incomplete

`crates/krobots-sim/src/unit.rs:234–331`  
`crates/krobots-sim/src/catalogue.rs:115–125,329–333`  
`crates/krobots-sim/src/segment.rs:1331–1335`

The added accuracy constants receive useful validation. The actual beam rows still admit malformed values through `Rules::check()`.

For example, changing a beam's energy cost to `NaN` passes the affordability comparison because `energy < NaN` is false. Subtracting it then corrupts the unit's stored energy. A negative cost manufactures energy.

The reference catalogue is correct. This is a configurable-rules issue, analogous to A7.

**Fix during the next catalogue validation pass.** Check each beam row for finite positive range, finite nonnegative energy and reveal radius, and positive power. Check that the latest possible ready tick fits the representation if Q3 exposes that tick. Apply corresponding checks to the lob rows when they become operational.

Include a `NaN` energy regression and one negative-energy regression.

### B7 — **non-blocking** — Fault counters can overflow with unrestricted request vectors

`crates/krobots-sim/src/segment.rs:311,520,917,1311–1326`  
`crates/krobots-run/src/lib.rs:354`

Movement previously contributed at most one fault per unit per tick. Firing now accepts a `Vec` of requests and records a fault for each malformed request.

Both the per-unit counter and the runner's sum remain `u32`. A sufficiently faulty controller can now overflow them, producing a debug panic or release wraparound. The aggregate can overflow well before any individual counter.

This is pathological for the present trusted teams. It does not affect the reference runs.

**Fix cheaply now.** Use `u64` for per-unit fault counts and their aggregate. Keep the existing one-fault-per-malformed-request rule. No gameplay limit on request count needs to be invented for this repair.

## Other checks that passed

### Beam resolution

| Rule | Verdict |
|---|---|
| Catalogue values for B1, B2 and B3 | Correct |
| Absolute heading and firing from the post-movement centre | Correct |
| Firer's own footprint excluded | Correct |
| Protected units and disabled markers ignored | Correct |
| Stunned units block throughout grace | Correct |
| Closed launch pads block | Correct |
| First boundary distance used for accuracy | Correct, subject to B1 |
| Nearer centre, then neither footprint | Correct selection logic, subject to B1 |
| Target crossing velocity after movement | Correct |
| Accuracy formula and clamp | Correct |
| Strict `u < p` | Correct |
| Friendly contact produces a foul without a roll | Correct |
| Successful enemy roll during grace retained as invalid | Correct |
| Malformed requests, duplicates and ordinary refusals | Correct for the weapons implemented |
| Per-emitter energy and cooldown | Correct |
| Cooldown retained through reboot | Correct |

I independently recomputed the half-range figures.

| Target | Probability before rounding |
|---|---:|
| M stationary | 63% |
| L stationary | 94.5% |
| S stationary | 39.375% |
| S crossing at 3 | 15.75% |
| XS crossing at 3.5 | 8.590909% |

All five published figures follow.

### Simultaneity and ordering

`segment.rs:928–1109`

The step-5 footprint snapshot is taken after movement and protection changes. Taking requests mutates the firer's energy, readiness and fault count. None of those mutations enters another beam's contact or accuracy calculation.

Life changes wait until step 6. A unit hit lethally early in the engine's iteration still takes its own shot.

The temporary footprint key is an internal array index used to retrieve the corresponding unit. It never acts as a tie-break or becomes a published contact identity.

The step-6 indexing into `result.valid` correctly skips the scripted-hit prefix. Records are then put back into canonical firing order, independent of the target loop's storage order.

One instruction to carry into korg:5551: a lob can produce several records sharing the same firing gate, roster index and emitter. Several launches can also land together when flight times differ. Extend the canonical ordering to include launch tick and target identity when that happens. The present key is sufficient for beams.

### Randomness and controller boundary

`segment.rs:223–238,991–1001,1428–1465`  
`beam.rs:9–24`

The draw derives from the appropriate stable event identity. The segment seed, purpose, launch tick, firing unit and emitter are sufficient. The target, iteration index and number of preceding shots do not enter it.

Taking the upper 53 bits produces an exactly representable value in `[0,1)`. The event's purpose is distinct from the picture tie-break purpose.

I found no new route from a controller's `View` to the live segment, either combat log, enemy IP, readiness, reboots, hidden identities or random state.

`Segment::shots()` and `Segment::hits()` are public engine-side APIs. A controller can name their types but receives no reference to the running segment. This satisfies the existing pre-league isolation contract.

There is presently no additional hit confirmation.

### The 27 fouls

`crates/krobots-run/src/lib.rs:151–181`

Harmless as a test harness. I would keep them.

The relevant rate is **27 fouls in 391 fired beams, or 6.9%**. The 90 hits are a separate outcome category.

`Wanderer` chooses the nearest current enemy contact from the **team** picture, tests centre distance against range, and fires toward its observed position. It does not check a firing lane for teammates, account for movement between observation and launch, or exclude protected enemies.

A teammate elsewhere on the field can supply an observation that the firing unit cannot see directly. The firing unit can quite legitimately have a teammate standing between it and that target.

The test team is exercising exactly the friendly-blocking behaviour the simulator needs to demonstrate. The numbers give me no reason to suspect a targeting or contact-selection bug beyond B1.

I would leave tactical improvements to the real teams.

## Council rulings

### Q3 — Give the team emitter readiness and the firing controller its own request results

I agree with Claude on both parts.

The individual controller should know whether its own hardware accepted a command. Requiring it to reconstruct that information from movement expenditure, recharge and the costs of other emitters creates needless ambiguity.

Readiness also belongs in the active friendly report. It is useful to a coach coordinating a volley and has the same justification as reporting stored energy.

Request results should stay private to the issuing controller. The team can already coordinate through the agreed status reports and orders. An arbitrary-length list of request results in the shared picture would create another communication channel.

There are two details to settle explicitly.

- A controller that fires and is stunned in the same tick must still be able to retrieve its request results when it returns.
- Acknowledgement of firing must reveal nothing about how the shot resolved.

**Add to ruleset §6.2, immediately after the existing friendly-report bullet:**

> [council] An active unit, including a protected one, also reports the ready tick of each of its emitters, in emitter order. Its own controller, its teammates and its coach receive this information at the observation step. The reports of waiting, stunned and disabled units are unchanged.
>
> [council] A unit's controller alone receives the result of each firing request it issued, in request order. Each result says whether the request fired or was refused and, if refused, why. Results become available at the next observation step and are supplied once, on the controller's next call. A stun does not discard pending results. These acknowledgements reveal no contact, obstruction, impact, hit, miss, foul, accuracy draw or effect on any unit.

**Add to ref §4.9:**

> [council] An emitter's ready tick is initially its unit's deployment tick. An accepted shot on tick `t` sets that emitter's ready tick to `t + C`. The emitter is ready whenever the current tick is at least its ready tick. A refusal leaves the ready tick unchanged. Readiness alone does not establish that a request is legal or affordable.
>
> [council] A firing request returns `Fired` or one refusal reason. Where several reasons apply, use the first applicable reason in this order: nonexistent emitter, duplicate request, wrong aim kind, non-finite aim, protected unit, emitter not ready, lob aim outside the field, lob aim outside the emitter's permitted distance, insufficient energy. The first four reasons each record one controller fault. Naming an existing emitter reserves its request for that tick before the remaining checks, even when the request is refused. A request result describes acceptance for launch only.

The current initialization at `segment.rs:739` uses zero for every emitter. That works for internal eligibility because an undeployed unit cannot fire. Change it to the actual deployment tick when exposing the value.

Include pending acknowledgements in the state hash. Do not expose `BeamOutcome`, `BeamShot` or `HitRecord` through this interface.

I would implement Q3 alongside the shared request handling for korg:5551. Its absence at this checkpoint is consistent with the specification the builder received.

### Builder's five readings

| Reading | Ruling |
|---|---|
| Fault checks precede protection | **Agree.** The malformed request is a controller fault even when firing would independently have been refused. Q3's precedence paragraph makes this explicit. |
| Any finite beam heading is accepted | **Agree.** Ref §1 defines the mapping from radians to direction. It imposes no permitted interval. No wrapping requirement is necessary. |
| Obstacle and field edge at equal distance reported as obstacle | **Agree.** This is an engine-record convention. Both terminate the beam identically, and neither outcome is controller-visible. |
| A protected teammate is ignored | **Agree.** Ruleset §2 and ref §4.5 require this. It incurs no foul and the beam continues. |
| `in_grace` means stunned and `t < S + ceil(0.4 D)` | **Agree.** A stun on tick 100 with ordinary recovery is in grace through tick 159. A foul on tick 160 can incur the ordinary deduction. |

No further rule text is required for these five readings.

## Verdict

B1 needs repair before extending the weapons implementation. It changes actual game outcomes in legal arrangements, including which team receives a foul.

B2–B7 can be handled alongside the next work. The beam architecture, event-derived randomness, shared combat snapshot, per-hit record and controller isolation are suitable foundations for lobs.

CHECKPOINT 2: FIX FIRST