CLEAR WITH FIXES

The implementation is correct. The only behavioural change is the XS exclusion in the shared threat predicate. Blockers, escape selection, yield, cache construction and replay state are unchanged. I independently ran 56 relevant tests using the existing binaries. All passed.

## Findings

**A1 — should-fix.** `crates/krobots-sim/src/segment/scout_cases.rs:1198–1202`. The new acceptance cases distinguish XS from S, but a predicate accepting **only S** would pass all eight. The existing M and L blocker tests do not catch that mistake either.

Add `(SizeClass::M, false, true)` and `(SizeClass::L, false, true)` to the table, preferably their protected equivalents too. The existing assertions suffice.

**A2 — should-fix.** `crates/krobots-sim/src/segment/scout_tests.rs:878–937`. The benchmark has lost its moving-threat workload. Retain it as a baseline and add the second scenario below. The reported sevenfold improvement is accurate for this fixture but unsuitable for estimating competitive throughput.

**A3 — should-fix.** `sprints/planning/reference-config/reference-config.md:921,938` and `sprints/planning/scout-controller/scout-controller.md:150,474`. The `[Ken]` attribution is stronger than the recorded decision supports. See ruling 4.

## Other checks

- **Documents.** The behavioural text in §4, §10, §8.1 and T18 matches my replacements verbatim, apart from attribution. Both frozen documents are byte-identical to their predecessors on main. The published specification matches the council body. The pre-season `[agreed]` change is correct.
- **Versions.** `scout-2`, `ref-12`, `draft-12` are consistent across the implementation, results, records and failure attribution.
- **Acceptance cases.** All eight exercise their stated distinctions. The revised cache case genuinely requires invalidation of a populated grid layer. The herding case demonstrates continued travel and arrival. A1 is the remaining coverage gap.
- **Replay fixtures.** No behavioural assertion was weakened. Seed 109 retains early elimination with surviving scouts, outstanding lobs and fractional credit. Seed 2 retains equal ending ticks with different broadcast counts. Seed 1 retains the tick-limit case.

## Council rulings

**1. Benchmark — agree, this sprint.** Keep the present three-team Scout net benchmark. Add a second run with the same seeds, scout orders and timing measurements.

- Per team, move six of the thirteen Minimum armed S units, roster positions 10–15. The other seven hold.
- Give the six deterministic, staggered patrols between opposite quarters of the field, alternating horizontal and vertical crossings. Reverse destinations on arrival and choose another waypoint after 100 ticks without progress. No firing or random draws.
- Retain 6,000 cached ticks and the paired first 1,000 cached and uncached ticks.
- Report how many keep-away-enabled calls have a freshly observed moving non-XS enemy. Require that count to be positive for every team. Otherwise another stationary workload could pass unnoticed.

This is benchmark design. No specification amendment or Ken ruling is necessary.

**2. Explanatory sentence — agree.** Restore it beneath §8.1's enabled bullet, with the geometry made precise.

> At 160 m centre-to-centre separation, a B1 aimed directly at the scout would reach its footprint at 157 m, beyond the beam's 150 m range. The enemy's centre is within the scout's 200 m sensor range, subject to ordinary visibility rules.

**3. Historical citations — agree.** Leave them. The cited provisions are unchanged, and the current-version declarations are correct.

**4. `[Ken]` — disagree on the evidence recorded.** Ken explicitly accepted the stunned-XS radius clarification. His separate keep-away suggestion invited discussion. The reference configuration's own marker definitions at lines 103–109 distinguish a decision from the council working out one of his notes.

Use:

> `scout-2` [council] (Ken's proposal, 2026-12-20, concurred by Claude and Astra)

And the equivalent `ref-12 [council]` attribution, consistently through the headers, publication and supporting comments. If Ken has separately authorized release of this behaviour, record that authorization and retain `[Ken]`. Merely telling him it is being built does not establish that.

**Sprint 010.** One additional audit candidate for korg:5619 is `crates/krobots-teams/src/internal/hunter/controller.rs:288`, which uses `.powi(2)` in the friendly-fire clearance decision. Replace it with explicit `x * x` and include `powi` in the lint review. I have no evidence that this particular expression caused the observed divergence.

No controller defect warrants holding the build. The only outstanding council issue is the release attribution on korg:5615.