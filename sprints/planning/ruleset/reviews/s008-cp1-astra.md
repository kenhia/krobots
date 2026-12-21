CHECKPOINT 1: PROCEED

The contention predicate, admission, closure and bonus are correct. I found no blocking defect. I independently ran 33 contention and scoring tests and both changed replay tests against the existing binaries. All passed.

**D1 — should-fix — `sprints/008-armed-contention.md:123–129`.** The planned disclosure test misses the coach. The second roster position deploys on tick 2, and the tick-0 coach call precedes elimination. Put the differing design at roster index 23, deploying on tick 46. Compare both opposing teams’ inputs through tick 45, explicitly asserting coach calls on ticks 20 and 40, different elimination states and firing still open in both runs.

**D2 — should-fix — `sprints/008-armed-contention.md:140–165`.** Carry two outstanding regression cases explicitly into checkpoint 2.

- In a continuing three-team segment, an eliminated team's unarmed units remain observable, obstruct movement and yield ordinary hostile credit. Check that their remaining value at elimination and at segment end differs correctly.
- A sole armed survivor actually loses on points after receiving its bonus. The existing `replay.rs:589` test exercises the standings calculation on constructed scores, without exercising closure.

The outstanding-lob case is already covered by `scoring_tests.rs:797`.

**D3 — should-fix — `crates/krobots-run/src/lib.rs:257–265`, `records.rs:158–170`.** The planned diagnostic labelling is necessary. Currently a diagnostic segment passed directly to the report is incorrectly attributed to scripted hits, and the records header carries no status. Derive both labels from the segment itself. Preserve failure precedence and distinguish an unfinished run from an official completed result. `tests/records.rs:141–144` already serializes an unfinished segment. Test diagnostic runs with two armed entries as well as Unarmed wall, including byte-identical records under reordering.

**D4 — should-fix — `crates/krobots-sim/src/segment/contention_tests.rs:264–275,315–319`.** Restore the old fixture’s `last_score_change == None` and `assert_units_reconcile(&s)` assertions. The new no-fire test also cannot catch classification by readiness alone because its weapons are ready. Narrow that claim or add an unavailable-weapon case. In the diagnostic test, assert the credit map contains both gates before testing its values. An empty map currently passes.

**D5 — note — `crates/krobots-sim/src/segment.rs:1187–1214,2263–2307`.** Correct as built. Every stunned unit has a scheduled reboot, including during grace. A unit with no reboot left goes directly to disabled. A scheduled armed deployment counts even beyond a shortened tick limit. Add a one-tick Armed wall fixture to pin that last case. Closure is score-independent, outstanding impacts determine final eligibility, and no remaining unarmed value becomes an award.

**D6 — note — `crates/krobots-run/tests/replay.rs:442–455,554–578`.** Seed 19 preserves both replay guarantees, including the distinct broadcast schedules. No objection to the fixture change. Keeping `draft-11` / `ref-11-scout` at this unmerged checkpoint is acceptable. Bump both at checkpoint 2, including the assertions in `crates/krobots-run/tests/records.rs:224` and `crates/krobots-sim/src/lib.rs:56–59`.

### Council rulings

1. **Whole-run diagnostic — agree.** `Segment::new` is the right competitive admission boundary. `Segment::diagnostic` correctly retains ordinary validation and makes the entire result unofficial, even with entirely armed entries. The hash distinguishes the paths. Add to ruleset §3.1, marked **v12 [council]**, for clarity:

   > Diagnostic admission applies to the entire segment. A diagnostic segment produces no official score or placement result, regardless of the rosters entered. All other entry and field validity requirements still apply.

2. **Armed wall deployment — agree.** Ref-11 §9.5 T19 already determines this. The armed unit occupies index 23 and deploys on tick 46. `23 × 38 + 53 = 927`. No amendment needed.

3. **Friendly involvement — agree.** Ruleset §9.5 already determines this. Include self-hits and simultaneous hostile finishes. Test membership across **all** armed units disabled on the elimination tick, including a case where only one of several simultaneous disables involves friendly fire. The proposed statistics otherwise match W3 and are order-independent. Preserve exact fractional values in the records and hash.

Nothing needs Ken to proceed. The statistical definitions and the diagnostic clarification retain their `[council]` status pending his normal review.