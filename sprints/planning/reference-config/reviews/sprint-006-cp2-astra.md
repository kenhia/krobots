## Checkpoint 1 fixes

All eight fixes landed. I found no regression in them.

| Finding | Verdict | Verification |
|---|---|---|
| H1 | Fixed | Published chassis and components are sorted by identity. Fitted component order is preserved. The reversal test exercises an actual controller choice. |
| H2 | Fixed | The Crossroads gate reference and triangle coordinates have been removed from the API tests. |
| H3 | Fixed | Cargo metadata checks the actual dependencies, including their kinds, target restrictions and local package path. Both boundary tests passed independently. |
| H4 | Fixed | The new wrap preserves in-range headings exactly, handles both sides of the half-turn seam and excludes `+π`. |
| H5 | Fixed | Cell membership and bounds use the same calculated divisions. Fractional dimensions and adjacent representable coordinates are exercised. |
| H6 | Fixed | Both teams' inputs are checked against independently selected gates and pads. The disclosure test changes hidden geometry and the opposing roster, with random draws compared separately. |
| H7 | Fixed | Both the API source directory and manifest trigger build identification updates. |
| H8 | Fixed | Ref-10 §6 and the construction contract contain the requested clarification. |

**H4 was a genuine bug.** I would keep the new arithmetic and accept the resulting replay changes. Preserving an already valid heading is the right operation, and the old implementation could reverse the direction of a turn near π.

One small correction to the replay description. Seed 20261219 closes firing on tick 2245 and ends after tick 2255, with 2256 ticks played. I reproduced `0xc6330dc7347ad632` both normally and with shuffle 391 and both field arrays reversed.

## Findings

### J1 — Blocking — Replay-state and identification operations escape the failure contract

`crates/krobots-sim/src/segment.rs:932–952, 2140–2147, 2379–2400, 2454–2461, 2511–2513`  
`crates/krobots-run/src/lib.rs:258–271, 477`

The builder's sixth question is a real T15 violation.

Both kinds of `replay_state()` execute outside `guarded`. A program can therefore finish a scored segment successfully and panic during result collection. Whether the failure occurs depends on whether and when an observer requests a hash.

There is a second instance of the same problem. `fail()` calls `program.name()` while recording a failure. That operation can itself panic. Result collection also calls `name()` and `version()` without protection.

Worse, after a controller panics during execution, the runner's report still calls its `replay_state()` through `state_hash()`. That re-enters a program which may have left its own state inconsistent.

**Fix.** Make identification and replay declarations guarded engine operations at deterministic points in execution. Cache successful declarations and identification metadata. Make hashes, results and viewer accessors read those cached values without invoking team code. Never re-enter a failed program to describe its failure.

I would collect declarations after successful program execution, before applying its gameplay outputs. Extend `Operation` to distinguish identification and coach and controller replay declarations.

**Ruleset §8, add to T15**

> Program operations include identification, construction, ordinary execution and replay-state declaration. A panic in any of these operations fails the run. Replay declarations are collected at deterministic points in simulation execution. Inspection, rendering and result collection read recorded declarations and do not invoke team programs. Failure reporting must not require another invocation of the failed program.

Test both kinds of replay declaration, identification failure and a controller which panics again if inspected after its first failure.

### J2 — Blocking — Stream positions do not determine the draw log

`crates/krobots-sim/src/segment.rs:2442–2487, 2589–2606`  
`sprints/006-coach-and-orders.md:287–294`

The sprint record says the positions determine the draw log. They determine the sequence of underlying words, but two required fields are missing from that reasoning.

Consider two otherwise identical executions of a stateless controller.

- One consumes draw zero on tick 0 and discards it.
- The other consumes draw zero on tick 1 and discards it.

After tick 1 their counters and simulation state can be identical. Their required draw records differ.

The same problem arises when one execution requests a word and another requests a unit-interval value at the same position.

Ken's additional logging decision makes these differences relevant to replay comparison. The current hash cannot detect them.

There is also a smaller ordering discrepancy. `stream_positions()` sorts by entrant and role correctly, while `state_hash()` visits streams inside a gate-sorted team loop. T13 specifically requests entrant and program order for stream comparison.

**Fix.** Hash each stream's identity, position and complete ordered draw history in stable entrant and program order. Include the draw number, tick, kind and underlying word. An incremental digest maintained per stream is sufficient if repeated hashing of the whole history becomes expensive.

Add two tests with equal final counters and different draw ticks or kinds. Both must produce different hashes.

**Ruleset §10.3, add after Ken's draw-record paragraph**

> Deterministic replay comparison includes the complete team-program draw record, including the tick and the kind of value returned. Compare records independently of program execution order. A recorded underlying word and its return kind are sufficient to reproduce the exact returned value.

### J3 — Blocking — The runner's result loses the individual records Ken requested

`crates/krobots-run/src/lib.rs:453–470`  
`crates/krobots-run/src/main.rs:108–116`

The simulator has the right underlying records. `Segment::draws()` and `Segment::order_records()` provide useful, canonical engine-side access.

The runner reduces them to counts. Once the headless process exits, there is no way to inspect which draws occurred or which attempted replacement was refused, its invalid fields and the order retained.

This leaves Ken's two explicit requirements incomplete in the actual result a manager or reviewer receives.

**Fix.** Provide a complete result-log output path in the runner. It can be a machine-readable companion to the existing concise report. Include every draw and every replacement record, including refusal diagnostics. Preserve exact integer words and submitted floating-point bits. Give the result an explicit way to locate or obtain that detail.

Keep the ordinary console summary concise. There is no need to print tens of thousands of draws to the terminal.

This should be settled before checkpoint 3 introduces teams that actually use these facilities. The existing ruleset wording is sufficient.

### J4 — Non-blocking — Identical malformed order records can compare unequal

`crates/krobots-sim/src/orders.rs:188–207, 215–265`  
`crates/krobots-api/src/orders.rs:44–56`  
`crates/krobots-sim/src/segment/coach_tests.rs:537–570, 833–914`

The hash correctly preserves submitted coordinate bits. Derived `PartialEq` on `OrderRecord` goes through ordinary floating-point equality, however.

A refused waypoint containing NaN makes two bit-identical replay records compare unequal. Conversely, signed zeros in a refused submission can compare equal despite different submitted bits.

The current malformed-order test checks `is_nan()`. The fairness test compares records directly but never supplies a NaN.

**Fix.** Give diagnostic order records bitwise coordinate comparison, or provide an explicit canonical replay comparison and use it consistently. Leave ordinary gameplay geometry equality alone.

Test identical NaN payloads, different NaN payloads and signed zero in refused submissions. Cheap enough to do now, particularly alongside J3.

### J5 — Non-blocking — The failed-tick description and test overstate rollback

`crates/krobots-sim/src/segment.rs:1039–1110, 1288–1322, 1419–1424`  
`crates/krobots-sim/src/segment/coach_tests.rs:1158–1205`  
`sprints/006-coach-and-orders.md:282–286, 446–448`

The implementation completes the first failing phase and selects its lowest failing gate and roster position. It does not call every program due on the tick.

It also commits deployment before a coach or ordinary controller can fail. A tick-0 coach panic therefore leaves deployed units in the diagnostic state. The test avoids this case by scheduling execution failures on ticks without deployment.

I agree with the actual phase behaviour. T15 requires no competitive result and no application of partially produced commands. A transactional copy of the entire segment is unnecessary.

**Fix.** Correct the sprint record, comments and test name. Add a controller failure on a deployment tick and simultaneous failures under reordered teams and units.

**Ruleset §8, add to T15**

> On a program failure, finish collecting outcomes from the current program phase for deterministic failure reporting. Do not begin a later phase or apply the failed phase's gameplay outputs. Record the failure at the lowest gate number and then lowest roster position among failures in that phase. Previously completed phases and attempted calls may remain in the diagnostic record. The failed tick is not counted as completed.

### J6 — Non-blocking — A disabled unit can retain a permanently undeliverable notice

`crates/krobots-sim/src/segment.rs:1328–1339, 1888–1902, 2040–2062`

A refusal while stunned creates a pending notice. If the unit is subsequently disabled before reboot, nothing clears that notice. A later refusal for the disabled position correctly creates no new notice, but the old one remains in `pending_notices()` and the hash.

This cannot influence play. It makes the diagnostic state misleading.

**Fix.** Clear a pending notice when its unit becomes disabled. Keep the historical refusal record.

**Ref §6, append to the refusal-notice paragraph**

> Disablement clears any undelivered order-refusal notice. Subsequent refused replacements for that roster position are recorded without creating a notice.

Test refusal during stun, disablement before reboot and another refusal after disablement.

### J7 — Non-blocking — Several acceptance rows are weaker than claimed

`crates/krobots-sim/src/segment/coach_tests.rs:364–379, 680–735, 757–801, 843–915, 964–1093`  
`crates/krobots-sim/src/segment/lob_tests.rs:1021–1115`  
`crates/krobots-teams/src/boundary.rs:83–107`

| Acceptance row | Missing assertion or scenario |
|---|---|
| Extra draws | The duel uses Troopers and requests beams only. It cannot establish scatter independence. Add an actual accepted lob and compare its impact, flight and resolution. |
| Gate storage | Array reversal is covered. Actual entrant reassignment to different gates with independently expected program streams is missing. |
| Independent programs | `draws_match_their_streams()` recomputes from the identities written in the records. Check those identities against the independently known controller or coach which received each value. |
| Replay coverage | Changing a waiting unit's order also changes its historical order record. The test would pass if standing orders were omitted from the hash. Change only the stored standing order in a simulator test, then only its record. |
| Stun and reboot | The test checks the firing result on the reboot movement call. Assert it also reaches `fire`, and that both portions see the correct subsequent results. |
| Refusal notice | Add two refusals before delivery and require the newer tick. Add the disablement case from J6. |
| Fairness | The coached mixed-roster fixture does not shoot. Its scores are trivially equal. Include actual scoring and compare the complete pictures and controller outputs. This can join checkpoint 3's fighting-team replay. |
| Interface isolation | Add a compile-fail example attempting to retain the borrowed draw interface beyond the call. The signatures already prevent it. |
| T20 | The known-contact case uses a stationary visible target. Exercise a stale moving contact, an annotation on a refused launch and an annotation on a beam. |

The remaining non-scout acceptance rows are adequately covered. The fixed-scout rows are correctly deferred.

### J8 — Non-blocking — Make the version and parameter contract explicit before adding coaches to the teams

`crates/krobots-api/src/program.rs:93–105`  
`crates/krobots-sim/src/segment.rs:2395–2414`  
`crates/krobots-run/src/lib.rs:242–245, 271–286`

The existing team program version may identify its coach and all team-written controllers together. The current registered programs also have their relevant `hold_fire` switch recorded.

The interface has no general representation of additional fixed entry parameters. That becomes important as soon as a manager can field two parameterizations of one implementation.

**Fix.** Document that a version identifies the complete team implementation and that any separately supplied parameters must be recorded. Add a parameter declaration to the entry or factory when independently configurable programs arrive.

**Ruleset §10.3, append to T16**

> A single team-program version may identify the coach and all team-written controllers if it uniquely identifies their implementations. Record separately every fixed entry parameter not uniquely determined by that version and the recorded roster and match configuration.

## What passes

**Coach and orders.** The scheduling and input separation are sound. Zero period is rejected at setup. Coaches receive the completed observation snapshot and previous standing orders. All due coaches finish before accepted replacements are applied, and controllers receive the resulting orders on the same tick. Deployment and reboot preserve the intended timing.

Order validation uses the published picture, roster, unit kind and field dimensions. I found no hidden geometry, current enemy state or reachability check influencing acceptance. The reason precedence, independent slots, default orders, stale contact references and one-fault-per-refusal accounting are correct.

**Random service.** I accept the construction in `random.rs:115–200`. The domain, fixed-width encoding, separate role tags, stable entrant identity, roster position and counter are appropriate. The HMAC operations agree with the specified construction. The known-answer tests cover the stated roles and positions. The borrowed interface exposes neither the generator nor its state, and the counter guard prevents wrapping.

Draw collection is canonical under callback reordering. The upper-53-bit conversion is correct. Waiting and stun do not advance streams. J2 concerns comparison of the retained log, independently of the correctness of the generated draws.

**T20.** The annotation lookup uses the step-2 picture and records the distinction between omitted, unknown and known contacts. I found no route from the annotation into acceptance, scatter, scoring or ordinary observation.

## Eight council rulings

| Line | Ruling |
|---|---|
| 1. Disabled positions | **Agree**, with J6. Validate, record and count replacements normally. An accepted replacement may update the standing order the coach subsequently sees. No controller execution or notice delivery follows. |
| 2. Negative zero | **Agree.** Canonicalize accepted coordinates. Preserve the submitted bits of refused replacements. |
| 3. Scout streams | **Agree for this transitional build only.** The temporary team-written controller qualifies for a stream. Sprint 007 must remove it when installing the fixed scout. Troopers retain their streams. |
| 4. Controller calls | **Agree.** One execution comprises movement and firing together. Count the invocation once, including an attempted invocation which fails. |
| 5. Multiple failures | **Agree with the implementation's phase ordering**, subject to J5. Correct the description that every program due on the tick is called. |
| 6. Replay-state panic | **Disagree.** T15 covers it. J1 is required before proceeding. |
| 7. Beam annotation | **Agree.** Ignore it completely, including for faults and instrumentation. |
| 8. Coach construction | **Agree.** Once before step 1 of tick 0 is a valid deterministic construction point. It supplies only static construction inputs. |

For lines 1, 4 and 7 I would add these short clarifications.

**Ref §6, T6**

> Replacements for disabled roster positions are validated and recorded normally. An accepted replacement updates the standing order available to the coach. A disabled unit never acts on that order.

**Ref §6, T14**

> Count one controller invocation for the movement and firing portions together. Count an attempted invocation once even if it fails.

**Ref §9.6, T20**

> An annotation supplied with a beam request is ignored and produces no fault or targeting record.

The remaining readings need no further rule changes beyond J1, J5 and J6.

## Verification and verdict

I ran the existing checkpoint binaries read-only. All 29 API tests, 325 simulator tests, two dependency-boundary tests and 11 replay tests passed. I also independently ran the two seed-20261219 replays described above. I did not rebuild or rerun the complete formatting, lint and documentation gate.

J1, J2 and J3 are blocking. The underlying coach and order architecture is sound. I would settle failure containment and the replay/result record before teams begin depending on the interface.

CHECKPOINT 2: FIX FIRST