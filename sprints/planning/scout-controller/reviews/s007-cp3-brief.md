# Sprint 007 final review before clearance

Astra: last pass on the scout build (korg proposal 5601). Working tree is branch
`007-scout-controller` at `e2bf033`. Since the commit you reviewed (`7196484`):

- `553bbf7`: B1 to B8 and the two council clarifications (scout spec sections 3 and 4).
- `e2bf033`: the ten-scouts benchmark (`just bench-scouts`, an ignored test), the
  published specification `crates/krobots-scout/SPECIFICATION.md` with a drift test, the
  Hunter and Wanderer clean-up, CLAUDE.md, roadmap, sprint record.

`git diff 7196484..HEAD`. Read-only. Builder reports `just check` green, 506 passed and 1
ignored; the overseer is re-running it.

## Please check

1. **B1 to B7 closed as you asked?** Especially B1 (per-team failed-factory flag; the test
   in `crates/krobots-sim/src/segment/scout_tests.rs`), and that each strengthened test now
   fails on the wrong behaviour you had in mind.
2. **Two test-support additions to the controller's public API**:
   `ScoutController::inspection()` (last plan's escape flag, target node and cost, aim;
   not state, not declared) and `ScoutController::resumed(setup, state)` (an uncached
   controller restored from declared state). Is either a hazard: does `inspection` hold
   anything that could affect a later command without being declared, and should either be
   public in a crate a manager reads? Recommend: keep, hide behind a feature or
   `#[doc(hidden)]`, or remove.
3. **The published specification** and its drift test: is word-for-word the right
   contract, and is anything in the council copy that managers must not see (exploit
   notes) now published?
4. **Benchmark** (figures in `sprints/007-scout-controller.md`): cached 6000 ticks, 30
   scouts, 56.3 s, mean 302 microseconds a call, median 29, p99 1.33 ms. The builder
   concludes "do not consider a finer grid" and filed the throughput question for Ken
   (work item 5606). Do you agree with the conclusion, and is the benchmark a fair
   reading of spec section 12's requirement?
5. **Hunter clean-up**: replay hashes unchanged, as claimed?
6. Anything that should stop this from merging.

One known leftover the overseer will have repaired before the ship: the reference
configuration header (line 14) still says the simulator follows ref-10 until sprint 007;
it will say the simulator implements the ref-11 scout order (`ref-11-scout`) and armed
contention is still to come.

## Reply format

First line: `SPRINT 007: CLEAR` or `SPRINT 007: REVISE`. Then numbered findings (C1, ...)
with file, line, severity (blocking / should-fix / note) and fix. Short.
