SPRINT 008: CLEAR

D1–D6 are closed. The statistics, diagnostic precedence, admission, viewer ending label, versions and replay behaviour are correct. `krobots-scout` is untouched. I independently ran 50 relevant tests against the existing binaries, all green, and reproduced both seed results.

**E1 — should-fix — `contention_tests.rs:956–1004`.** D1 correctly checks opposing programs through tick 45. However, gate 1’s log is discarded, so skipping only the eliminated team’s coach would survive this test. Assert gate 1’s coach calls on ticks 20 and 40 in both runs. Correct the mutation claim at `sprints/008-armed-contention.md:292` if necessary.

**E2 — should-fix — `contention_tests.rs:856–867`.** The fifth friendly-involvement case hits an unarmed unit without disabling it. Removing the armed-target check alone would still pass. Add a case where the friendly lob disables C on the same tick hostile fire disables A and B. Expect `friendly == false` and zero remaining unarmed units.

**E3 — should-fix — `diagnostic.rs:131–155`, `metrics.rs:631–640`.** Exact fractions and hashing are implemented correctly, but the JSON assertion checks only an integer. Add a non-integral credit assertion and independently mutate each new metrics map to verify hash coverage. Seed 12 supplies `"1579/2"` and `"159/2"` for the survivor’s preceding and elimination-tick credits.

**E4 — note — `replay.rs:441,493–497`.** Change the stale seed-19 comment to seed 12. The fixture actually leaves six scouts worth 120 credits at elimination. Assert those values directly. Seed 19 correctly remains the configured-limit comparison fixture.

**E5 — note — `segment.rs:1250–1265`, `life.rs:215–223`.** The builder is right about invalid hits. Grace prevents disablement from every simultaneous hit, so removing `h.valid` alone cannot change this statistic under the current life rules. Keep the explicit check. No artificial unreachable-state test is needed.

No merge blocker. The §3.1 clarification is correctly marked `[council]` for Ken’s ordinary review.