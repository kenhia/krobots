CHECKPOINT 2: REVISE

The navigation implementation is sound against scout-1. I found one remaining failure-handling defect and several acceptance tests that would survive incorrect behaviour.

### Checkpoint 1 fixes

| Finding | Verdict |
|---|---|
| A1 | Fixed. Whole-circle containment precedes arc splitting. The new tests check semicircle counts and diameters. |
| A2 | Fixed. Hull edges are canonicalised for distance calculations, with the numerical regression pinned. |
| A3 | Partly. Attribution, guards at all four sites and canonical failure selection are correct. Independent construction still has B1 below. |
| A4 | Fixed. Signed zeros are normalised before sorting. |
| A5 | Fixed. Both retained and attempted flags and the flag-only replacement are exercised. |
| A6 | Fixed. Tick-zero movement and declaration are checked, and scouts have no stream positions. |
| A7 | Fixed. Both viewer predicates now identify the intended cases. |

All three council paragraphs match the authorised text and markers.

### Findings

**B1 — blocking — `crates/krobots-sim/src/segment.rs:1192–1203`, `segment/scout_tests.rs:236–250`.** A team factory failure still executes `break`, skipping any later independent fixed-scout constructions at that gate. This violates §8 K1 when deployment interval is zero. The new independence test has only one deployment per gate and measures no construction attempts.

Keep a per-team failed-factory flag and skip subsequent team-factory calls only. Test simultaneous deployment with a failing team controller, a scout and another team controller, in that order. Count attempts, reverse team storage and verify the same failure. Also distinguish declaration immediately after construction from declaration after execution in the injected fault test. Both presently use the same tick.

**B2 — should-fix — `sprints/007-scout-controller.md:257–262`, `segment/scout_cases.rs:887–918`.** The deployment impossibility claim is wrong. Protection ends on leaving the gate. At gate 1, scout 0 travelling straight east from `(195,405)` covers 15.4 m in its first eleven movements, leaving protection on tick 10. On tick 11 it can see scout 6's closed pad at `(165,465)`, which opens on tick 12.

Keep the synthetic stale-picture bench and add this real segment case with Scout net. Replace the sprint-record paragraph with:

> Friendly units can observe closed pads after leaving protection. The bench supplies a deliberately stale picture to test schedule precedence. A segment case checks discovery by an earlier scout and deployment of a later scout while further pads remain closed.

**B3 — should-fix — `segment/scout_cases.rs:590–635`.** The competing-threat fixture starts 360 m from its first threat. Escaping the second alone satisfies the assertions. The all-hot fixture starts beside the maximum-separation node, and merely reaching the nearest start node would pass.

- Use `(955,455)` with threats at `(835,455)` and `(1075,455)`. Both constrain the escape. Pin the initial target `(955,345)`, cost 110, winning the northern tie. Reverse contact order.
- In the all-hot fixture, start away from the missing lattice point and assert the actual maximum-separation target, including its lowest-node tie-break. Move a threat without changing the heat map and verify the target is reconsidered.

**B4 — should-fix — `segment/scout_cases.rs:835–885`.** The flag-only escape test starts 0.25 m from the cold node, inside the 0.5 m arrival tolerance. Ignoring the replacement and finishing the escape can pass. The yielding test covers retaining a yield but misses cancellation on entering escape.

Use a destination several metres inside the hot region, require return there while the threat remains observed, and add a yield-to-escape transition asserting that `yield_end` clears and `last_yield_start` survives. Exercise a flag flip with an existing temporary block as well.

**B5 — should-fix — `segment/scout_cases.rs:683–708, 768–786`.** The stun test changes the order after skipping the calls. It proves gap handling but does not exercise a coach replacement during stun. The stall test checks block distance and tracker clearing but would pass if the second plan's command were discarded.

Add a scripted-hit segment with an accepted replacement during stun and check the reboot-tick command. For the stall, pin the block direction and compare the triggering command with a fresh plan containing that block.

**B6 — should-fix — `segment/scout_tests.rs:432–458`.** The assertion that scouts went somewhere uses `speed > 0 || roster_index < 6`. Every deployed scout satisfies it while stationary. Require actual displacement from a scout's pad. Also describe these as segment-prefix comparisons in the handoff. They run for 400 and 300 ticks respectively.

**B7 — should-fix — `crates/krobots-scout/src/world.rs:225–243`, `segment/scout_cases.rs:200–212`.** The stunned-enemy implementation reads correctly, but the bench always constructs S contacts and never exercises the stunned blocker rule. Add XS and ordinary chassis cases at observation ages 149 and 150, a disabled contact at the same point, and a protected active contact with keep-away enabled.

**B8 — note — `crates/krobots-scout/src/plan.rs:85–144, 219–312, 445–559, 626–728`.** I accept the three optimisations.

- Travelling search settles every neighbour the route can inspect. Positive edge costs make route costs strictly decrease, and 14 is the largest edge cost.
- Escape search examines the entire first cold cost bucket before choosing the lowest node.
- Every point of a grid edge lies within approximately 7.0711 m of an endpoint. The 8 m exclusion is conservative.

The uncached twin genuinely rebuilds the graph and uses exhaustive target and cost searches. It shares the grid construction, heat pruning, route walk, movement and state machine. That satisfies §9's cache comparison requirement. The separate brute-force layer and heat tests carry the independent checks for pruning. Avoid describing the twin as an independent implementation of the entire specification.

**B9 — note — `crates/krobots-scout/src/{lib,world,grid,plan,motion}.rs`.** I find no further departure in §§3–9. Effective orders, blocker handling, candidate and compass ties, direct routes, `P1 = S`, arrival, braking arithmetic, obstruction, yield, stall and replay state all follow the text. The all-hot search correctly avoids reusing a result based solely on unchanged heat bits.

The seed 11 and seed 1 substitutions preserve the replay guarantees, including the differing broadcast schedules. I ran 58 focused tests from the existing binaries, including both changed replay fixtures. All passed.

### Council rulings

**1. Stunned XS radius — agree.** Already determinate from the sole XS design. Add to scout-1 §4 item 4, `[council]`:

> For an observed XS contact use `mechanics.catalogue.scout.radius`. For S, M and L use the catalogue chassis radius of the observed size class.

**2. Destination equality — agree.** The bitwise comparison is appropriate for the replay declaration and canonicalised orders. Add to scout-1 §3, `[council]`:

> In this section and §8, two destinations are the same exactly when the binary64 bits of their respective x and y coordinates are equal. Compare the effective destinations and keep-away settings, irrespective of the order forms that supplied them.

Neither clarification needs Ken before implementation. B1 should be corrected before proceeding to wrap-up.