# Sprint 002, checkpoint 3

**Two blocking findings.** B1 fixes the original beam examples, but polygon clipping still has an order-dependent case. Q4 also needs resolving before ship because the same rounding problem affects both lob acceptance and blast membership.

The shared combat snapshot, life-cycle integration, request acknowledgements, scatter, flight queue and hit-record architecture are otherwise sound.

## Part 1. Checkpoint 2 fixes

| Finding | Verdict | Review |
|---|---|---|
| B1 | **Partly fixed** | `beam.rs:79–134,166–237`. Circle tangency, range canonicalization and minimum-based contact grouping are correct. The original fixtures are covered, including friend/foe exchanges. Polygon clipping still has an order dependency. See C1. |
| B2 | **Fixed** | `krobots-run/src/lib.rs:88–95`, `tests/replay.rs:266–285`. Firing mode is declared controller state. The test distinguishes the hashes before any legal shot. |
| B3 | **Fixed** | `segment/firing_tests.rs:451–563`. All four energy-priority cases, independent readiness, subsequent firing and draw identity under exchanged requests are covered. |
| B4 | **Fixed** | `segment/firing_tests.rs:571–701`. A genuine hit is used, with individual mutations and restorations. Pending results, the lob log and in-flight state are covered too. |
| B5 | **Fixed**, with test residue | `segment/firing_tests.rs:712–941`. Crossing velocity, shooter motion, protection lapse, movement expenditure, mutual stun and reboot-tick firing are established. One reversal test cancels its own permutation. See C3. |
| B6 | **Fixed** | `unit.rs:344–385,774–867`. Beam and lob rows are checked, including finiteness, positive power, range ordering and representable deadlines. |
| B7 | **Fixed** | `segment.rs:331,666`, `segment/combat_tests.rs:759–779`, `krobots-run/src/lib.rs:380`. Per-unit and aggregate fault counters are `u64`. |
| Q3 | **Fixed** | `segment.rs:189–192,249–254,403–463,893–896,999,1023–1059,1150–1151,1550–1649`. The implementation follows the agreed interface, precedence, delivery and persistence rules. |

The rule-document diff against `b9dd2e1` is exactly the six council paragraphs, 29 added lines in the reference configuration and 11 in the ruleset. No deletions, existing marker changes or unapproved rule changes.

## Independent checks

I ran the existing test binaries and release runner read-only. The runner identified the build as `65ce176a8ba2`.

| Check | Result |
|---|---|
| Simulator unit tests | 252 passed |
| Replay tests | 7 passed |
| Balanced against Scout net, plain and shuffle 9191 with both arrays reversed | `0xcb07cf9ce9145afe` |
| Mortar battery against Full mixed, plain and shuffle 707 with both arrays reversed | `0x9770b2b2a908f5c6` |
| Scripted demonstration, shuffle 707 and reversed obstacles | `0xedc1d98c39b067e1` |
| Mortar battery against Mortar battery, seed 1, plain and shuffle 928 with both arrays reversed | `0xac2fcae6a7126df9` |

The last pairing is particularly useful. It reaches the tick limit with **139 launches and one lob still in flight**, and reproduces the same final hash under the permutation.

I did not rebuild, repeat the planted mutations or independently rerun formatting, lint and doc tests.

## Part 2. Findings

### C1 — **blocking** — Polygon clipping can depend on which vertex is listed first

`crates/krobots-sim/src/beam.rs:103–134`

The revised clipping calculation finds the greatest tolerant entry distance and remembers the exact entry distance of whichever edge established it.

The problem is here:

```rust
if tolerant > enter {
    enter = tolerant;
    enter_exact = -f0 / k;
}
```

Two edges can have equal tolerant entry distances and substantially different exact entry distances. The strict comparison retains whichever edge the polygon iterator encountered first.

I found a concrete case and independently reproduced the arithmetic.

| Quantity | Value |
|---|---|
| Firer | `(100, 299.999999985)` |
| Beam | B1, range 150 m |
| Rectangle | `(245,300)` to `(277,332)` |
| Heading | `-9.655180620236656e-11` radians |
| Optional M target | `(248,292)`, radius 8 |

Equivalently, construct the heading as

```text
-((300.0 - 299.999999985) - 1e-9) / (145.0 - 1e-9)
```

The ray travels almost horizontally east, grazing the rectangle's upper-left corner.

| Edge | Tolerant entry | Exact supporting-line entry |
|---|---:|---:|
| Top | 144.999999999 | 155.357134053065 |
| Left | 144.999999999 | 145 |

The tolerant entries are equal as floating-point values.

List the top edge first and the function returns approximately 155.357 m, beyond B1 range. List the left edge first and it returns 145 m, within range.

The optional M target is tangent under the new circle convention at approximately 148 m. Consequently, rotating the starting vertex of an otherwise identical polygon can change an obstacle termination into a shot against a unit.

This is stronger than a discrepancy in the recorded distance. It can change a hit or foul.

**Fix before ship.** Separate the exact intersection calculation from the tolerant boundary-contact calculation.

- Compute the exact clipping interval using the maximum exact entry and minimum exact exit across all edges.
- Independently consider near-tangent contacts with the polygon's finite boundary segments and vertices, using spatial distance.
- Select the earliest qualifying contact. Never recover an exact distance by remembering the first edge that supplied a tolerant maximum.

For the fixture above, the upper-left vertex is within `1e-9 m` of the ray. The rectangle should terminate the beam at approximately 145 m, regardless of vertex order.

Add the regression with every cyclic rotation of the vertex list, both windings, with and without the M target. Keep the original B1 fixtures.

The footprint-group selection at `beam.rs:203–237` is good. I would retain it.

No additional rule text is necessary. The existing B1 paragraph already requires this.

### C2 — **blocking** — Exact lob comparisons reject intended inclusive boundaries

`crates/krobots-sim/src/segment.rs:1630–1642,1158–1172`  
`crates/krobots-sim/src/lob.rs:46–52`

I agree with Claude on Q4 and would extend it one step further to blast membership.

These examples need no trigonometry. Hold the y coordinates equal and subtract the x coordinates.

| Test | Coordinates | Computed distance | Current result |
|---|---|---:|---|
| L1 minimum | 10.2 to 130.2 | 119.99999999999999 | Refused |
| L1 maximum | 112.2 to 512.2 | 400.00000000000006 | Refused |
| L1 blast boundary | 12.2 to 32.2 | 20.000000000000004 | Miss |

I independently evaluated all three in double precision.

The first two deny a legal request. The third allows a unit on the nominal blast boundary to escape an otherwise lethal hit.

The current tests use integer-valued differences for their exact boundaries. They do not detect these cases.

**Fix before ship.** Introduce `LOB_EPSILON = 1e-9 m` and implement the Q4 wording below. Add all three fixtures and corresponding cases `1e-6 m` outside the permitted boundary. Include field-edge tests on both axes.

Carry the canonical launch distance through acceptance to scatter generation. At present the distance is computed again at line 1170, which would silently undo canonicalization performed only in `judge`.

One small interaction with field validation deserves attention. `validity.rs:670,679–682,755–757` already gives check 3 a one-nanometre travel tolerance. If both accepted launch distance and blast reach can extend by a nanometre, ensure the validation bound remains conservative for their combined effect. The Crossroads results will not change.

### C3 — **non-blocking** — The mutual-stun reversal test restores the original unit order

`crates/krobots-sim/src/segment/firing_tests.rs:886–910`  
`crates/krobots-sim/src/segment.rs:772–819,883–899`

The mutual-stun fixture constructs its entries in reverse order, deploys them, then reverses `s.units` as well.

Segment construction preserves entry order. Deployment iterates teams in that order.

The resulting cases are therefore:

| Case | Team storage | Unit storage during the exchange |
|---|---|---|
| Ordinary | 1, 2 | 1, 2 |
| Reversed | 2, 1 | 1, 2 |

The test establishes the mutual stun and successful reboot-tick fire. It does not independently exercise reversed unit storage during that exchange.

**Fix now.** Use separate `reverse_entries` and `reverse_storage` booleans and run all four combinations, as the lob replay test already does.

### C4 — **non-blocking** — The lob dodge test does not establish movement on the landing tick

`crates/krobots-sim/src/segment/lob_tests.rs:382–423`  
`crates/krobots-sim/src/segment.rs:1062–1123`

The implementation correctly takes the landing snapshot after movement.

The target in `a_lob_can_be_dodged_during_its_flight` begins driving on tick 2. By the landing tick it has already been outside the blast for several ticks.

A mutant that resolves the lob before movement on its landing tick could still pass.

**Fix now.** Use the existing `land` helper for a 20 m blast. Arrange a target 19.95 m from impact immediately before step 4, moving outward by more than 0.05 m during that step. Require no hit. Mirror the fixture with a target moving from outside to inside.

This establishes the specific tick-order rule that the current test claims to cover.

### C5 — **non-blocking** — Add a direct mixed-weapon simultaneous-hit fixture

`crates/krobots-sim/src/segment.rs:1095–1143,1221–1240,1275–1334`  
`crates/krobots-sim/src/segment/lob_tests.rs:329–380`

I agree with the implementation. A landing lob and a successful beam contribute to the same per-target power list before `apply_hits` runs once.

The named `beam_hits` vector now contains both kinds of weapon. That is harmless, although I would rename it `weapon_hits`.

There is no focused test that requires a beam and a landing lob to hit the same active unit lethally on the same tick. The extensive beam tests and lob tests could survive a future separation of their resolution paths.

**Fix now.** Give a target 2 IP and a reboot. Arrange a successful B2 and a landing L1 against it on the same tick, preferably from different teams.

Require:

- two valid records, each with power 2 and starting life `Active`;
- both weapon kinds represented;
- one stun event with `valid_hits == 2`;
- no disable;
- unchanged results under team and unit permutations.

Repeat against a stunned target immediately after grace, requiring two valid finishing records and one disable.

This is also the fixture sprint 003 will need to establish overkill apportionment and distinct finishing-team credit.

### C6 — **non-blocking** — Some lob tests bypass the machinery they describe

`crates/krobots-sim/src/segment/lob_tests.rs:35–142,144–159,231–275,291–380`  
`crates/krobots-sim/src/lob.rs:75–139`

Four small coverage gaps remain.

1. **L2 never flies in a segment test.** The geometry test calls `impact` with 600 m and the expected fraction. It does not establish that the howitzer actually uses its 200–600 m interval, 60-tick flight, 28 m blast, 120-tick cooldown, power 3 and energy 70.
2. **The friendly-fire fixture hits the shooter and enemies.** Its only other friendly is protected. A mutant exempting eligible teammates while retaining self-hits could survive.
3. **The shooter-survival fixture stuns the shooter.** The disabled unit in the fixture is a target. It does not demonstrate a launched lob surviving the shooter's disable.
4. **The off-field blast fixture inserts the impact directly into `in_flight`.** It establishes that landing does not clamp an impact. A clamp introduced while constructing a real `LobShot` at launch could escape that test.

**Fix.** Add one real L2 launch test and extend the existing L1 fixtures with another eligible friendly, a disabled firer and an outward-scattering shot aimed at the field edge.

A useful L2 test would launch on tick 10 at a stationary target exactly 600 m away. It must land on 70, the ready tick must be 130, and the maximum scatter is 18 m, comfortably inside the 28 m blast.

These are cheap regression tests. The implementation already appears correct in all four respects.

### C7 — **non-blocking** — The firing-closure rule needs a request result for sprint 003

`crates/krobots-sim/src/segment.rs:403–430,1597–1649`  
Ruleset §9.6, lines 630–637  
Reference configuration §4.9, lines 444–451

This is a gap between Q3 and the segment-end rules that korg:5553 will encounter.

Once only one team remains in contention, firing closes while existing lobs finish their flights. An active surviving controller can still submit firing requests during that interval.

Q3 promises one result for every request. None of the nine refusal reasons covers firing being closed.

Silently dropping the requests would violate Q3. Reporting `NotReady` would contradict the published ready tick.

**Settle for korg:5553.** Add a `FiringClosed` ordinary refusal. I would put it after the four malformed-request checks and before protection.

Suggested addition to ref §4.9:

> [council] Once firing has closed under ruleset §9.6, every otherwise well-formed firing request is refused with `FiringClosed`, before the protection, readiness, aim-legality and energy checks. This refusal incurs no controller fault, spends no energy and leaves readiness unchanged. Lobs already in flight are unaffected.

This reveals that firing has closed to a surviving unit that attempts to fire. I consider that acceptable. It is a fact about the arena's permitted actions, and conveys no score, enemy identity or individual hit confirmation.

Keep this change with sprint 003.

### C8 — **non-blocking** — Capture reveal eligibility and scoring inputs before step 6 mutates the units

`crates/krobots-sim/src/segment.rs:1095–1105,1184–1209,1277–1322`  
Ruleset §§5.3 and 9.2

The existing records provide the right foundation. Two pieces of information required by sprint 003 are available during the tick but cannot reliably be recovered from the final unit summaries.

**For korg:5552, firing reveals.** Determine recipients from the step-5 positions, life states and protection flags. The current `footprints` vector includes stunned units because they block beams and can receive hits. Stunned units cannot receive firing reveals.

A receiver stunned or disabled in step 6 was nevertheless entitled to a reveal if it was active and unprotected at launch. Capture the eligible recipients before applying hits.

**For korg:5553, scoring.** Capture each target's current IP, active-life starting IP and value, remaining reboots and contribution ledger before applying that tick's hits.

`HitRecord::target_life` is sufficient to distinguish active-life and finishing hits. It cannot establish the IP remaining immediately before a simultaneous overkill or the hypothetical consequences of a beam foul by itself.

For example, a teammate with 2 IP remaining and one reboot has a different hypothetical B2 foul cost from the same teammate with no reboot. The `in_grace` flag alone cannot establish that.

The smallest implementation is to calculate these quantities inside the existing step-6 target loop, from its starting state and the scoring ledger. There is no need to expose additional controller information or expand every historical hit record.

Schedules for firing reveals and hit reports should use observation-safe records ordered by their permitted contents. Do not publish the engine's canonical hit-record order directly, because it is ordered by firing gate and roster position.

## Checks that passed

### Lobs

The launch and landing path implements the substantive mechanics correctly.

| Requirement | Verdict |
|---|---|
| Absolute aim from post-movement position | Correct |
| No enemy contact or sight line required | Correct |
| Field boundary and minimum/maximum range inclusive | Correct in principle, subject to C2 |
| Two distinct event-derived scatter draws | Correct |
| Uniform-area scatter using `sqrt(u)` | Correct |
| Scatter fraction shared with field validity | Correct |
| Impact determined at launch | Correct |
| Off-field impact retained | Correct |
| Landing on `t + flight` | Correct |
| Blast measured to centres only | Correct, subject to C2 |
| Shooter and unprotected teammates eligible | Correct |
| Obstacles and closed pads do not screen blast | Correct |
| Waiting units, protected units and disabled markers excluded | Correct |
| Grace hits retained as invalid | Correct |
| Firer subsequently stunned or disabled | Flight continues |
| Tick limit | No subsequent impact processing |

The scatter purposes differ from one another and the beam accuracy purpose. Both draws derive from the segment seed, launch tick, stable firing-unit identity and emitter number. The scatter formula uses the stipulated positive sine in field coordinates.

The distribution test's half-radius probability of one quarter and coordinate variance of \(R^2/4\) are correct. The test is a useful statistical regression alongside the direct formula tests.

I accept positive flight time as a catalogue well-formedness requirement.

### Simultaneity and canonical order

`segment.rs:1095–1338,1712–1726`

The in-flight queue is sorted by landing tick, launch tick, firing gate, roster position and emitter. The prefix drain is therefore safe under the engine's construction invariant.

Landing lobs are enumerated before new shots, but neither mutates the target's life state. Every beam and landing lob sees the same combat-phase state. Step 6 combines their powers with any scripted inputs, then applies one result per target.

The record key now accounts for both launch tick and target identity. The final record sort removes any dependence on the order targets happened to be visited.

The separate beam and lob launch logs are canonical too.

### Q3 and controller isolation

`segment.rs:972–1059,1145–1152,1550–1649`

The implementation gives active friendlies their readiness through the friendly reports. Protected friendlies are included. Waiting, stunned and disabled statuses remain restricted.

Taking `pending` after the active-state check is the right placement. The result survives a stun and reaches the unit's next active controller invocation. `command` and `fire` receive the same view for that invocation, as specified by the controller contract.

The acceptance result carries no trajectory, impact, hit, miss, foul, target or random information. There is no new route through `View` to a live segment or its logs.

Keeping undeliverable results on a disabled unit in the hash is acceptable. Clearing them on disable would also be possible, but there is no reason to change the convention now.

### State hash and the tick limit

`segment.rs:487–514,868–869,1336–1338,1468–1534,1727–1750`

The hash covers ready ticks, pending request results in order, the wide fault count, launch histories, in-flight lobs and weapon-tagged hit records. Each lob's impact point is included, together with its landing tick and provenance.

Ticks run from 0 through 5999. A lob landing on 5999 resolves. One scheduled for 6000 remains in the final in-flight state and produces no hit. There is no artificial extra tick to empty the queue.

I would add a small explicit regression for launches on ticks 5959 and 5960 with L1, but the current behaviour is correct.

Earlier firing closure and the full contention test remain properly assigned to sprint 003.

### Whole-sprint integration

I found no regression in the reachability margin, starting survey, persistent contact identities, signed-zero repair, recharge through stun, reboot handling or the distinction between blocking stunned units and non-blocking disabled markers.

The optional tournament contact annotation in ref §9.6 is still absent from `FireRequest` and `LobShot`. The reference expressly says it does not hold up the simulation core. Keep it for the tournament instrumentation work. Until an annotation exists, the engine cannot establish which contact a controller used to choose an aim point.

## Council rulings

### Q4 — Yes, extend the numerical convention to lob geometry

Use the same `1e-9 m` spatial tolerance for the field boundary, both range limits and blast membership.

Canonicalize the aim coordinates against the field first. Then calculate the range from the post-movement position, canonicalize the scalar launch distance against the range limits and use that distance for scatter.

Do not move the scattered impact or extend blast reach by the target's footprint.

**Add to ref §4.6:**

> ref-8 [council]: In V0 lob geometry, a spatial discrepancy of at most `1e-9 m` is treated as equality when testing the field boundary, either limit of the emitter's range, and the blast radius. Test the field boundary first. An aim coordinate within this tolerance of a field boundary is set to that boundary. Calculate the launch distance from the firing unit's centre after movement to the resulting aim point. A distance within this tolerance of a range limit is treated as that limit for acceptance and scatter. A unit whose centre is within this tolerance of the blast boundary is inside the blast. These conventions do not clamp or move the scattered impact point.

The distinction between canonicalizing the aim point and canonicalizing the scalar launch distance is intentional. Radially projecting an aim point onto the minimum-range circle can move it back outside the field.

### Q5 — No hit record for protected units

I agree with the implementation. The distinction between protection and stun grace is correct.

| Target at impact | Weapon hit record | Scoring or hit report |
|---|---|---|
| Waiting behind a pad | None | None |
| Protected active unit | None | None |
| Disabled marker | None | None |
| Stunned, in grace | Invalid record | None |
| Stunned, outside grace | Valid record | Ordinary finishing rules |
| Unprotected active unit | Valid record | Ordinary active-life rules |

A protected unit is excluded from weapon resolution. A stunned unit remains a combat target throughout grace. It blocks beams, undergoes their accuracy roll and can be covered by a lob blast. Grace then prevents the otherwise successful contact from taking effect.

Keeping invalid grace records makes it possible to measure wasted shots against stunned targets. Protected units need no such records.

**Add to ref §4.6:**

> ref-8 [council]: A lob blast is tested against the centres of deployed, unprotected active and stunned units, including the firing unit and its teammates. Waiting units, protected units and disabled markers are ignored and generate no hit record. A stunned unit inside grace generates an invalid hit record under ruleset §4. The blast is not screened by obstacles, launch pads, other units or the field boundary.

For sprint 003:

- Only valid weapon hits enter ordinary credit, friendly-lob deductions and hit-report delivery.
- A valid lob hit on the shooter is friendly fire.
- A friendly lob reaching a stunned teammate in grace incurs no deduction.
- A beam meeting that same teammate records a foul with zero deduction.
- A beam passing through a protected teammate records no foul.

No change to the current combat eligibility filter is needed.

## Ship recommendation

Repair C1 and C2, then run a short confirmation review of those changes. C3–C6 are worthwhile regression additions while the fixtures are at hand. C7 and C8 belong to sprint 003.

The remaining blockers are confined to numerical geometry. I would retain the rest of the combat implementation.

CHECKPOINT 3: FIX FIRST