# Sprint 003 — checkpoint 2

**Three blocking findings.** The scoring arithmetic and segment-end machinery are sound. The outstanding problems concern the completeness of the scoring record, per-unit statistics and reproducibility.

I reviewed `9961344..065bad6`, the sprint record and korg:5570. I independently ran the existing 305 unit tests and nine replay tests, and reproduced all three reported competitive hashes and the scripted hash under a different shuffle with both reversals. I did not rebuild or repeat the lint and documentation gates.

## Checkpoint 1 fixes

| Finding | Verdict | Evidence |
|---|---|---|
| E1 | **Fixed** | Third surviving team, plus the separate final-tick fixture checking pending records, delivered histories, summary counts and controller calls. |
| E2 | **Fixed** | Stale contact remains unchanged. Unknown shooters allocate no team label through either a reveal or a report. |
| E3 | **Fixed** | Both moving-receiver cases, both moving-shooter cases and the intervening wall are exercised. |
| E4 | **Fixed** | Explicit expected histories, coordinate ties, launch-tick precedence and exchanged hidden firing teams. |
| E5 | **Partly** | The principal fixtures use real mortar emitters. One hash fixture still attributes two lobs to a Trooper. See F6. |

## Findings

### F1 — blocking — The scoring record loses its connection to individual shots

`crates/krobots-sim/src/segment.rs:1613–1617,1673–1676,1825–1885`  
`crates/krobots-sim/src/metrics.rs:375–393`

`Ledger::resolve` produces correctly attributed `Payout` records. `combine` consumes them, adds their amounts to team, weapon and unit totals, then discards them. The individual beam-foul costs disappear in the same way.

The surviving contribution maps retain effective IP removal, but they cannot tell a viewer which shot earned a particular finishing share, or how much an individual offending beam cost. A stunned finishing hit contributes zero IP and therefore has no entry in the cumulative removal history.

This falls short of S17, ruleset §9.5 lines 825–838 and §10.3 lines 1003–1005.

**Fix.** Retain an engine-only scoring record keyed by source and target, containing effective IP removed and the exact amounts attributed under each share category. Retain each offending beam's deduction, including zero. Aggregation by source and target is sufficient. There is no requirement for a growing list of intermediate arithmetic operations.

Expose the record to result and replay tools, include it in the canonical hash, and test that its signed totals reproduce `H`, `F` and `Q` exactly. Keep `L` team-only.

### F2 — blocking — The per-unit box-score collection is incomplete

`crates/krobots-sim/src/metrics.rs:276–295`  
`crates/krobots-sim/src/segment.rs:943–948,1373–1380,1557–1592,1838–1841`

Korg:5553 explicitly requires the available metrics to be collected per team and per unit. `UnitTally` currently holds first contact, credit, valid hits and hits received.

In particular, firing requests and refusals by reason are accumulated only for the team. Once a controller consumes its previous results, that information is gone. Two units can exchange their refusal histories without changing the retained team tally.

The unit map also omits units that never trigger an insertion.

**Fix.** Initialise one line for every roster position. Retain requests, refusals by reason, accepted shots by weapon, beam outcomes including fouls, valid and grace-invalid hits, effective IP removed and hostile-tag spans per unit. Existing shot and hit records may supply derived counts where that avoids duplication.

Hash the retained quantities. Add a fixture with two units producing different refusal reasons and a third doing nothing. Require the unit lines to reconcile with the team totals.

Presentation can still wait for the box-score sprint.

### F3 — blocking — An overridden segment length is missing from the result

`crates/krobots-run/src/lib.rs:560–564,596–623,652–664`  
`crates/krobots-sim/src/segment.rs:967–969`  
`crates/krobots-sim/src/unit.rs:302–333`

I reproduced this with seed 7.

| Configured ticks | Ticks played | Broadcasts per team | Final hash |
|---:|---:|---:|---|
| 2500 | 2419 | 9 | `0xdd3f827687fcd87a` |
| 3000 | 2419 | 5 | `0xa916be351efba3ba` |
| 6000 | 2419 | 4 | `0xfb4b52815a1a40dc` |

All three report ref-9, the same seeds and an early end after tick 2418. None records the configured tick limit. That limit determines the broadcast schedule and can change play.

I also ran `--ticks 0`. It succeeds, prints `score: official` and `ending: not ended (0 ticks played)`. `finished()` is true while `ending()` is absent.

**Fix.** Reject a zero segment length in `Rules::check`. Record the effective configured tick limit separately from actual duration. Identify overrides in the result and include the effective limit in replay configuration comparison. If `--ticks` is intended exclusively for shorter fixtures, reject values above 6000 in the runner too.

**Add to ruleset §10.3 [council]**

> Record the configured segment tick limit separately from the number of ticks actually played. Record any override of a named configuration needed to reproduce the segment. A segment must have a positive configured tick limit.

### F4 — non-blocking — The protected-lob reading contradicts both the rule and the implementation

`crates/krobots-sim/src/metrics.rs:169–170`  
`crates/krobots-sim/src/segment.rs:1292–1302,1338–1342,1889–1893`  
`sprints/003-combat-reveals-hit-reports-scoring-segment-end.md:351–353`

The code is correct. Protected units are excluded from the footprint list before the blast test. They cannot contribute an invalid hit to the tally.

Ref-9 §4.6 is already explicit. Preserve that behaviour.

**Replace the sprint-record bullet with**

> A protected unit inside a lob blast generates no hit record and contributes nothing to the hit tally. An invalid lob hit is a hit on a stunned unit inside grace.

Correct the `lob_invalid_hits` comment accordingly. Extend `segment/lob_tests.rs:383–427` to assert exactly one invalid lob hit in its existing protected-plus-grace fixture.

Cheap enough to do now.

### F5 — non-blocking — A current contact masks a separate stale contact at the same aim

`crates/krobots-sim/src/segment.rs:1414–1424`  
`crates/krobots-sim/src/metrics.rs:62–74`

The three-way `AimContact` classification is sufficient for the initial blind-fire statistic. It loses a detail in S19's wording.

Suppose the blast neighbourhood contains a current observation of enemy A and a stale observation of enemy B. The code records `Current` and loses the fact that B was present only as a stale observation.

I would retain two independent flags while the contacts are already being examined.

**Replace the last sentence of ref §9.6's first lob-instrumentation paragraph with [council]**

> Independently record whether the same neighbourhood contains at least one non-disabled enemy contact last observed before the launch tick. A launch may have both a current contact and a stale contact at aim. Count it as stale-only when the latter is present and the former is absent.

The blind-fire totals remain unchanged. Add the fourth combination to the existing three-case test.

### F6 — non-blocking — One E5 fixture still uses an impossible source

`crates/krobots-sim/src/segment/reveal_tests.rs:1127–1156`

The hash test constructs gate 1 with a Trooper at roster position 0 and a light mortar at position 1. Both synthetic lobs name `(1, 0, 0)`. They also share launch tick 0, giving them the same scoring source despite different launch positions and landing ticks.

**Fix.** Name `(1, 1, 0)` and give the shots distinct launch ticks. Prefer having the helper verify that the named emitter is a lob, as `scoring_tests.rs:133–149` already does.

### F7 — non-blocking — The claimed S7 table coverage misses the zero-cost case

`crates/krobots-sim/src/scoring.rs:609–640`  
`crates/krobots-sim/src/segment/combat_tests.rs:262–293`

The ledger test checks 12, 15, 37.5 and 52.5. Its local `cost` helper bypasses grace entirely. The segment test checks that the middle foul carries `in_grace: true`, but never asserts the deduction.

A regression charging every grace foul could survive these particular tests.

**Fix.** Establish the stun with attributed weapon hits, record `Q` immediately before the in-grace interception and require it to be unchanged afterwards. Then require the correct positive deduction for an interception after grace. Check the real target's ledger remains unchanged throughout.

### F8 — non-blocking — Some segment-end and broadcast regressions are weaker than their descriptions

`crates/krobots-sim/src/segment/scoring_tests.rs:492–542,551–569,632–673,701–834,882–925`

I would strengthen these before the next sprint.

- The “two unarmed teams” test uses two armed mortars instructed to hold fire. Use genuinely unarmed units.
- Exercise elimination **on** the final tick and a lob due exactly on tick `N`. The present cutoff fixture uses tick 80 against a limit of 75.
- Assert `FiringClosed` leaves energy and readiness unchanged. The current test establishes refusal, fault count and absence of launch.
- Test Crossroads grid lines `(350,225)` and `(700,450)`, and positions immediately on either side.
- Exchange the hidden unit counts in the identical-cell fixture. Currently gate 2 always has three units and gate 3 always has two. A count-based tie-break could pass.
- Mutate a contribution map entry alone. Calling `ledger.reboot(1)` also changes the starting IP and value, so omitting contribution maps from the hash could survive that mutation.
- The scored C5 counterpart at lines 949–976 uses two lobs. Add a real beam alongside a landing lob and assert the mixed stun classification and split weapon credit.

The implementation reads correctly in these cases.

### F9 — non-blocking — Final-tick observations are inaccessible to result consumers

`crates/krobots-sim/src/sensing.rs:1205–1209`  
`crates/krobots-sim/src/segment.rs:1741–1768,2061–2064`

The pending records survive the final tick and are hashed. E1 now proves that. The only accessor to the pending records is compiled under `#[cfg(test)]`, while `Segment::picture()` correctly returns only delivered observations.

A viewer or replay consumer cannot inspect those final records through the production API without reconstructing them.

**Fix.** Provide a read-only engine-result accessor for final pending combat observations, separate from `Picture` and `View`. This can accompany the F1 result work.

### F10 — non-blocking — Validate the new configurable scoring parameters

`crates/krobots-sim/src/config.rs:103–115`  
`crates/krobots-sim/src/unit.rs:243–341`

The ref-9 defaults are right. However, a zero broadcast period silently becomes one tick, and arbitrary hit and stun percentages can produce negative unawarded values.

**Fix.** Reject zero broadcast periods and reject hit plus stun percentages exceeding 100, using widened arithmetic. Remove the silent period substitution for validated configurations. This matters when the council starts running parameter experiments.

## Arithmetic and simulation verdicts

| Area | Verdict |
|---|---|
| S5 | Correct. The `8, 1.5, 0.5` removal example yields hit shares `32, 6, 2` and stun shares `8, 1.5, 0.5`. |
| S6 | Correct. The reboot example yields 60 and 40. Active finishing, stunned finishing and lifetime contribution use their respective denominators. Friendly shares retain their sign even when awarded later. |
| S7 | Correct implementation. Each foul uses independent pre-combat vitals and histories. Targets receiving only fouls are included. Grace gives zero. |
| S8–S9 | Correct. Arbitrary-precision reduced fractions, exact comparisons, separate `H`, `F`, `Q`, `L`, and no score floor. The intermediate power products fit under ref-9. |
| S10–S12 | Correct for positive segment lengths. Closure follows all combat, outstanding lobs survive elimination, stunned and waiting units count, final eligibility is separate from closure, and `tick()` counts completed ticks. |
| S13–S15 | Correct. Seven early and fifteen late broadcasts, ordinary discovery first, deduplicated row-major cell sets, persistent local labels and no contact refresh. |
| S16–S19 | The calculations checked are correct, subject to F1, F2 and F5. |
| S20–S22 | Hunter is a genuinely different fighting program. No live score or new enemy information crosses the controller boundary. Replay covers the newly retained mutable state. Complete the result record as above. No conduct machinery is needed. |

## Builder's readings

- **Protected lob hits:** Reject the reading. Keep the code. See F4.
- **All-zero weights:** Accept for unscored scripted simulations. A competitive segment encountering a nonzero award with zero total weight would indicate an engine inconsistency. I would assert that invariant in competitive tests.
- **Last score change:** Accept. Compare each team's exact `H − F − Q` before and after the whole tick. Cancellation within that team is no change. Changes on different teams do not cancel one another.
- **Survivor loss and ties:** Accept computing these in the runner from exact scores. One small clarification for three or more teams, since the current independent comparisons can report both loss and tie.

  **Add to ruleset §9.5 [council]**

  > For the sole-survivor statistic, record a tie for highest score when no other team has a greater raw score and at least one other team has an equal raw score. A survivor tied with another team below the highest score records a loss.

- **Targeting annotation and tournament experiments:** Accept the deferral. Ref §9.6 explicitly permits the targeting annotation to wait for the controller interface. The tournament experiments require multiple segments.

## Are the deductions plausible?

**Yes. I see no evidence of a scoring fault in either example.**

Mortar battery against Unarmed wall is particularly informative. The wall is worth exactly `24 × 38 = 912`. Every unit was disabled, and the unarmed opponent earned no hostile credit. The mortar side lost two units and suffered three friendly stuns in total. Its `153` deduction is consistent with a disabled light mortar, a disabled scout and one additional scout's first stun:

`108 + 30 + 15 = 153`

The raw score is correctly `912 − 153 + 1000 = 1759`.

In the tick-limit game, gate 1 had six friendly beam interceptions. Its `137.7` deduction corresponds to `91.8` of hypothetical friendly-lob costs before the multiplier. Wanderer aims at the nearest current enemy without checking teammates in the firing line. Expensive interceptions are an expected consequence.

The reported total is correct:

`830 − 63 − 137.7 = 629.3`

I cannot independently reconcile those six individual foul amounts from the retained result. That is a practical demonstration of F1.

I would leave the scoring numbers alone and finish the record-keeping fixes on korg:5553 before shipping.

SPRINT 003: FIX FIRST