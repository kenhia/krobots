# Sprint 003 — confirmation review

**All ten findings are fixed. No new blocking findings.**

I reviewed `065bad6..e1ff868`, korg:5571 and korg:5572. I independently ran the existing 312 unit tests and 11 replay tests. All passed. I reproduced all five hashes in the handoff using `--shuffle 38337 --reverse-gates --reverse-obstacles` and confirmed that both `--ticks 0` and `--ticks 6001` are refused.

## F1–F10

| Finding | Verdict | Confirmation |
|---|---|---|
| F1 | **Fixed** | Exact contributions and individual foul deductions retained by source and target, including zero-cost fouls and zero-IP finishing hits. Canonical hash coverage and reconciliation against H, F and Q. |
| F2 | **Fixed** | Every roster position has a line from setup. Requests, refusal reasons, weapon outcomes, hits, IP removal, credit and tag spans are collected and hashed. |
| F3 | **Fixed** | Positive tick limit enforced. Configured limit recorded independently of actual duration, identified in the runner and included in replay comparison and hashing. The runner's 6000-tick ceiling is reasonable. |
| F4 | **Fixed** | Documentation corrected. The protected-plus-grace fixture requires exactly one invalid hit and no protected-unit hit. |
| F5 | **Fixed** | Independent current and stale flags, all four combinations tested. Mixed current/stale remains classified as current for blind-fire statistics. |
| F6 | **Fixed** | Correct mortar roster position, distinct source ticks and emitter-type verification in the helper. |
| F7 | **Fixed** | Real interception path checks deductions of `137/10`, zero and `411/8`, with the target ledger unchanged throughout. |
| F8 | **Fixed** | All seven requested strengthenings are present. One additional termination-precedence case would be useful below. |
| F9 | **Fixed** | Pending observations are available through the engine-result API, separate from `Picture` and `View`. Replay comparison includes them. |
| F10 | **Fixed** | Zero broadcast periods and excessive combined shares rejected, widened arithmetic used, exactly 100% accepted. |

The three council passages concerning tick limits, survivor ties and stale aim observations match my proposed text. The survivor comparison correctly makes loss and tie mutually exclusive.

## Ken's broadcast ruling

**Accepted as written and implemented.**

`ruleset.md:724–729,743–765` and `segment.rs:1158–1176` agree.

- Active and stunned units contribute their centres, with protection and stun grace irrelevant to occupancy.
- Each occupied cell appears once per team, with no indication of state or multiplicity.
- Waiting and disabled units contribute nothing.
- Every participating team receives the broadcast, including an eliminated team while the segment continues.
- The existing label machinery consumes only the disclosed cell lists. No ordinary contact is created or refreshed.

I found no remaining contradiction.

**S13.** The old active-only omission rule has been replaced in the operative specification. The historical pre-build review should remain unchanged.

**S15.** No change required. Introducing a team through its stunned unit follows exactly the same label rule.

**§9.6.** Contention and occupancy remain separate concepts. Under §4, a unit reaching zero IP without a reboot goes directly to disabled. Consequently every stunned unit currently has a scheduled reboot. The broader broadcast wording is harmless and does not extend contention.

**Absence is not an elimination announcement.** Keep that sentence. A team with only waiting units can remain in contention without occupying a broadcast cell. Under ordinary Crossroads timings, observers may sometimes deduce elimination from absence. That is a legitimate inference.

The changed competitive results are expected. Hunter pursues broadcast cells, so changing which cells are disclosed can change subsequent movement and combat.

## New findings

### G1 — non-blocking — The final-tick fixture does not test termination precedence

`crates/krobots-sim/src/segment/scoring_tests.rs:673–700`

The fixture eliminates the last opponent on tick 65 of a 66-tick segment, but deliberately leaves a lob due on tick 66. Consequently `limit` is true and `quiet` is false. Only one termination condition holds.

The implementation at `segment.rs:1852–1869` correctly gives the tick limit precedence when both hold.

**Fix.** Run the fixture twice, with and without the lob due on tick 66. Require `TickLimit` in both cases, identical closure tick, contenders and bonus, and the appropriate unresolved-lob count.

### G2 — non-blocking — Grid-line test comment reverses the vertical direction

`crates/krobots-sim/src/segment/scoring_tests.rs:1465`

The comment says “above and to the right”. Field y increases downward. The implementation and assertions are correct.

**Replacement**

> A centre exactly on an internal grid line belongs to the cell below or to the right of it.

### G3 — non-blocking — The per-unit fixture checks initialisation too late

`crates/krobots-sim/src/segment/scoring_tests.rs:1426–1455`

The assertion labelled “every roster position, from the start” runs after tick 50. The fixture deploys every unit on tick 0. An implementation creating lines at deployment would pass.

**Fix.** Assert that all four lines exist and equal their defaults immediately after construction, before the first `step()`. Keep the existing post-request assertions.

## Termination-reason ruling

**Keep `TickLimit` precedence.** It gives the useful invariant that every `FiringClosed` termination ended strictly before its configured limit. The separate closure tick preserves the elimination information. Bonus eligibility remains independent of the reason.

Add to ruleset §9.6, immediately after the tick-limit bullet:

> v10 [council]: Record the termination reason as `TickLimit` whenever the final tick played is the configured last tick, including when firing is also closed and no lobs remain in flight. Record `FiringClosed` only when the segment ends before that limit. Record the firing-closure tick independently. The termination reason does not affect bonus eligibility or scoring.

No change to the production implementation is needed.

The three new findings are small test or wording improvements. None should hold up korg:5555.

SPRINT 003: CLEAR TO SHIP