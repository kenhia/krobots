# Sprint 003 — checkpoint 1

**No blocking findings.** I reviewed `a16b5de..9961344` against ruleset v10 and ref-9, including both korg handoffs.

| Requirement | Verdict |
|---|---|
| S1 — Reveal eligibility | **Correct.** Post-movement centres and protection, pre-combat life states, inclusive tolerance, opposing teams only, one reveal per team per accepted shot. |
| S2 — Reveal contents | **Correct.** Exactly firing tick and launch centre. |
| S3 — Hit reports | **Correct.** Derived from valid weapon records, including friendly and self-hits. No shooter confirmation, grace-invalid report or foul report. |
| S4 — Delivery and retention | **Correct.** Pending in step 7, delivered in the following step 2, retained independently of controller execution. |
| S21 — Observation ordering | **Correct.** Both histories are sorted solely by disclosed fields. Identical records retain their multiplicity. |
| S21 — Hash coverage | **Correct.** Both pending and delivered histories, their lengths and every record field are included. |

## Findings

### E1 — non-blocking — A new test will conflict with checkpoint 2's early termination

`crates/krobots-sim/src/segment/reveal_tests.rs:444–479`

`a_receiver_counts_as_it_was_at_launch` disables gate 2's only unit on tick 160, then advances through tick 161 to check delivery.

Under v10 §9.6, firing closes and the segment ends on tick 160. There are no outstanding lobs. Tick 161 must never happen.

**Fix with korg:5553.** Add a third, surviving team outside reveal range. Gate 2 should still have no active controller when delivery occurs.

Also add a separate final-tick fixture requiring:

- A valid hit and reveal on the last tick.
- Both observations recorded as pending.
- Neither added to the delivered history or its summary count.
- No additional controller call.

This preserves both rules and makes their distinction explicit.

### E2 — non-blocking — The contact-independence test cannot detect an illicit stale-contact refresh

`crates/krobots-sim/src/segment/reveal_tests.rs:647–706`

The shooter is ordinarily visible throughout the test. An implementation that refreshes a known contact on receiving a reveal could still pass because ordinary sensing already refreshes it every tick.

**Fix now.** Establish an ordinary contact, move the receiver beyond its sensor range but within the B2 reveal radius, then fire. Require the reveal to arrive while the contact retains its old position, velocity, state and observation tick.

Also assert that a previously unknown shooter revealed without ordinary observation leaves `teams_seen` unchanged. The existing B3 fixture provides a convenient equivalent check for hit reports.

The production implementation correctly keeps these mechanisms separate.

### E3 — non-blocking — Post-movement eligibility needs a moving regression

`crates/krobots-sim/src/segment/reveal_tests.rs:33–55,173–223,395–429`

The new test controllers stand still. The protected-unit fixture moves the shooter by directly changing its position between ticks.

Consequently, a future implementation that measures reveal distance before movement could survive these tests.

**Fix now.** For a B2, arrange a receiver 250.5 m away immediately before movement and 249.5 m away afterwards. Require a reveal. Reverse the movement and require none. Include a moving shooter and assert its reported launch position is its post-movement centre.

I would also put a wall between shooter and receiver in one fixture. The current beyond-range test places the shooter directly inside the receiver's forward sensor arc, and all the new fields are obstacle-free.

The implementation at `segment.rs:1094–1137,1188–1205` has the right timing.

### E4 — non-blocking — A deterministic ordering error could survive the shuffle tests

`crates/krobots-sim/src/segment/reveal_tests.rs:531–590,724–798`

The simultaneous-report fixture originates every shot from gate 1. Its earlier launch also has the smaller x coordinate. The three-team fixture checks invariance under storage permutations, but does not independently specify the expected observation order.

A wrong implementation using a stable hidden gate number could therefore remain deterministic and pass a shuffle comparison.

**Fix now.** Add an explicit ordering fixture in which:

- Gate 1 fires from the larger x coordinate.
- Gate 3 fires from the smaller x coordinate on the same tick.
- A further shot has equal x and a different y.
- Simultaneous lob reports include an earlier launch from a larger x coordinate.

Assert the complete expected lists. Exchange the hidden firing-team assignments while preserving the disclosed observations and require identical controller-visible histories.

The current comparators at `sensing.rs:885–898,921–938` are correct.

### E5 — non-blocking — Some synthetic lob records name nonexistent emitters

`crates/krobots-sim/src/segment/reveal_tests.rs:483–506,531–554,806–835`

The report fixture inserts lobs attributed to Troopers, including an emitter numbered 1. A Trooper has one emitter, numbered 0, and it is a beam.

This works for the present observation tests because the report derives from `HitRecord` alone. Checkpoint 2's weapon attribution could reasonably consult the firing unit's fitted emitters and encounter a nonexistent one.

**Fix with korg:5553.** Use legal mortar designs and emitter identities in these fixtures, or explicitly construct synthetic hit records at the observation-test boundary. Keep the duplicate-report and self-hit assertions.

## Information boundary

I found no new information leak.

- `FiringReveal` and `HitReport` contain only permitted fields. Their derived `Debug` representations expose no additional data.
- Receiver deduplication happens separately for each shot. No observer identity or observer count enters the published record.
- `pos_order` uses `total_cmp`. Signed zero presents no practical disclosure here because legal firing centres are separated from the field edges by the chassis radius. These records contain no velocity or heading components from which signed zero could reveal orientation.
- A team can infer a relationship between a reveal and a hit report from matching positions and launch ticks. R9 expressly permits that inference. The engine supplies no association.
- `Picture` contains the delivered histories. The private `TeamPicture` retains the pending queues and identity maps. The controller cannot reach those through its view.

The incremental `refresh_view` implementation is sound. The published histories are append-only, and the canonical histories remain the source for hashing. There is no need to hash the derived copy twice.

## Broadcast readiness

The design leaves sufficient room for checkpoint 2.

Keep the existing `TeamPicture::labels` map. The step-2 sequence should become:

1. Deliver pending combat observations.
2. Perform ordinary sensing and allocate ordinary labels.
3. Construct any scheduled broadcast and allocate remaining labels under S15.
4. Refresh the controller-visible picture.
5. Run controllers.

Broadcasts need no pending queue. They are delivered on their stated tick.

## Builder's two questions

**Delivery tick — accept as built.** It is derivable without ambiguity. Reveal delivery is `tick + 1`, and report delivery is `impact_tick + 1`, provided that tick exists. Adding a field would conflict with the exact-content wording of §5.3.

**Version constants — accept the temporary arrangement.** Move both constants together when checkpoint 2 completes draft-10 and ref-9. The intermediate build hash identifies these checkpoint runs. They should remain development results and must not enter a comparison labelled as ordinary draft-9/ref-8 competition results.

No additional rule text is needed.

## Independent verification

I ran the existing binaries read-only. The runner identified build `99613444934d`.

| Check | Result |
|---|---|
| Simulator unit tests | 275 passed |
| Replay tests | 7 passed |
| Default replay, seed 20261219 | `0x8b0ad76f0c1bed98` |
| Shuffle 31337, both arrays reversed | `0x8b0ad76f0c1bed98` |
| Scripted demonstration, shuffled and reversed | `0xab8dddccb7600a5e` |

The ordinary replay produced 317 delivered reveals and 66 reports, matching its 66 valid weapon hits. The scripted demonstration produced neither.

I did not rebuild or repeat the builder's planted mutations, formatting, lint or documentation tests.

E2–E4 are cheap regression improvements. E1 and E5 should travel with checkpoint 2. None requires holding up the scoring build.

CHECKPOINT 1: PROCEED