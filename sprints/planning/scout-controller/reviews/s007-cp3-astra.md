SPRINT 007: CLEAR

B1, B2, B3, B5, B6 and B7 are closed. B4 has one remaining test gap. Both council clarifications are correctly placed. I found no production defect that should hold the merge.

**C1 — should-fix — `crates/krobots-sim/src/segment/scout_cases.rs:971–976`.** The strengthened B4 test waits until the scout has escaped and stopped before flipping the flag. It misses §12's replacement *while escaping*. Flip once the scout has travelled 4 m but remains hot. Assert `inspection().escape` immediately before replacement, its absence on the next call, and eventual return to the destination.

**C2 — note — `crates/krobots-sim/src/segment.rs:1160–1210`, `segment/scout_tests.rs:203–388`.** B1 is correctly fixed. The per-team flag preserves independent scout construction, the simultaneous-deployment test catches the old `break`, and the two declaration fault sites are now distinguishable. No further change.

**C3 — note — `crates/krobots-scout/src/lib.rs:174–225, 421–429`.** Keep both inspection and resumption facilities, with `#[doc(hidden)]` on the test-support methods and `Inspection`. Inspection is overwritten on every call and never consulted in planning. It needs no replay declaration. Neither facility gives team code access to a live scout.

**C4 — note — `crates/krobots-scout/tests/specification.rs:13–28`.** Word-for-word comparison below the publication header is appropriate. I found no prohibited exploit notes. Tighten the version assertion to check the header itself, since the body already contains `scout-1` independently.

**C5 — should-fix — `sprints/007-scout-controller.md:352–365`.** The benchmark satisfies §12. The 179,730 calls and reported mean reconcile. Keep the 10 m grid. Remove the claims that every moving enemy changes the heat map and that search cost necessarily increases at least fourfold. Replace the latter with:

> A 5 m grid has approximately four times as many nodes and edges. Its actual search cost needs measurement. The present throughput gives us no reason to refine the grid yet.

The league-throughput question is appropriately separate in korg:5606.

**C6 — should-fix — `crates/krobots-teams/src/internal/wanderer/README.md:60–65`, `hunter/README.md:47–48`.** Qualify the behavioural promises. Wanderer's scouts *attempt* to stay at their pads and still apply keep-away. Hunter's scouts *attempt* 160 m separation using recent team observations. Neither outcome is guaranteed.

**C7 — note — `crates/krobots-teams/src/internal/hunter/controller.rs:95–101`.** Cleanup accepted. I independently compared the existing `553bbf7` and `e2bf033` binaries.

| Seed | Identical final hash |
|---|---|
| 1 | `0xa46e0c75eb20b608` |
| 11 | `0x974a675df8746a3c` |

All 49 focused tests passed, with the benchmark intentionally ignored. I reviewed its implementation and reported measurements without rerunning it.

Clear to merge with the known reference-header correction. No further Ken ruling is needed for sprint 007.