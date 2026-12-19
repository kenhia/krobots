**One blocking finding remains.** C1 resolves the order-dependent beam contact. C2 misses the inside half of the field-boundary tolerance, which can change whether a lob fires.

## Confirmation

| Item | Verdict | Review |
|---|---|---|
| C1 | **Fixed**, with minor residue | `beam.rs:108–150,655–720`. Exact clipping and independent contact candidates remove the ordering defect. All eight vertex arrangements are covered, with and without the intervening M. See D2. |
| C2 | **Partly fixed** | `lob.rs:58–90`, `segment.rs:498–508,1163–1178,1636–1654`. Range canonicalisation, scatter, blast membership and hashing are correct. Field canonicalisation is incomplete. See D1 and D3. |
| C3 | **Fixed** | `segment/firing_tests.rs:887–951`. Independent entry and storage reversals, with an assertion that storage actually changes and all four hashes agree. |
| C4 | **Fixed** | `segment/lob_tests.rs:591–623`. Both crossings happen on the landing tick itself. The pre-movement resolution error is now detectable. |
| C5 | **Fixed** | `segment/lob_tests.rs:634–726`. Both weapon records, starting life, validity, power, the single resulting transition and permutation invariance are checked in both cases. |
| C6 | **Fixed** | `segment/lob_tests.rs:746–963`. Real L2 launch, eligible teammate, disabled firer, genuine off-field scatter and the final-tick distinction are covered. |
| Q4 and Q5 text | **Confirmed** | Reference configuration §4.6, lines 373–389, contains both paragraphs word for word, allowing for line wrapping. Existing decision markers are unchanged. |
| Status changes | **Confirmed**, with wording residue | The requested status replacements landed. See D4. |
| C7 and C8 | **Correctly deferred** | The sprint record assigns them to sprint 003, korg:5552 and korg:5553. |

## Findings

### D1 — **blocking** — An aim just inside the field is not canonicalised

`crates/krobots-sim/src/lob.rs:66–76`  
`crates/krobots-sim/src/segment/lob_tests.rs:228–265`

The first branch of `aim_coordinate` returns every coordinate already inside the field unchanged. The two tolerance checks therefore apply only to coordinates outside it.

The agreed §4.6 wording is explicit:

> An aim coordinate within this tolerance of a field boundary is set to that boundary.

This matters beyond the recorded coordinates. I independently calculated two L1 examples, holding both y coordinates at 300 m.

| Firer x | Requested aim x | Current result | Required result |
|---:|---:|---|---|
| 119.99999999925 | 0.00000000075 | Refused, below minimum | Fired at canonical distance 120 |
| 400.0000000015 | 0.00000000075 | Fired at canonical distance 400 | Refused, above maximum |

In the first case, the raw distance is approximately 1.5 nm below minimum. Snapping the aim to zero puts it only 0.75 nm below minimum, inside the range tolerance. The second case reverses that outcome.

**Fix before ship.** Test proximity to zero and to `size` first. Return the corresponding boundary coordinate when within tolerance. Only then accept an unchanged interior coordinate or refuse an exterior one.

Extend the four-edge fixture to include points `1e-10 m` **inside** each edge. Add both examples above to establish that field canonicalisation precedes range testing.

No document change is required.

### D2 — **non-blocking** — The vertex test admits a small region behind the ray origin

`crates/krobots-sim/src/beam.rs:130–141`

The main C1 repair is sound. In particular, the edge case you asked about does not require a further general edge-intersection calculation.

For a disjoint ray and finite edge, their minimum separation occurs at an edge endpoint or at the ray origin. If both closest points were interior, the two directions would have to be parallel, in which case an endpoint or the origin attains the same minimum. Exact intersection handles the remaining case.

The implementation has one small exception. It accepts a vertex when its perpendicular displacement is at most ε and its along-ray displacement is at least −ε. A vertex 0.9ε behind the origin and 0.9ε to one side qualifies, although its actual distance from the ray is approximately 1.273ε.

**Fix.** Require `along >= 0.0` in the vertex test. The existing origin-to-segment distance test already covers every qualifying vertex behind the origin.

This is unreachable in legal play. Beams originate at the firing unit's centre. Even a chassis touching an obstacle has its centre a chassis radius away. The origin rule consequently allows a touching unit to fire away normally and still stops a beam fired into the obstacle.

I would make this small correction while D1 is being repaired.

### D3 — **non-blocking** — The scatter regression can survive recomputing the raw distance

`crates/krobots-sim/src/segment/lob_tests.rs:211–225`  
`crates/krobots-sim/src/segment/firing_tests.rs:692–701`

The implementation correctly supplies the canonical distance to `impact` at `segment.rs:1176`. The new test does not fully protect that decision.

I reproduced the fixture's seed derivation and scatter arithmetic. Both existing rounding examples give identical floating-point impact coordinates with either distance.

| Distance supplied | Resulting impact |
|---|---|
| 119.99999999999999 or 120 | `(131.36307852106935, 301.29175627220485)` |
| 400.00000000000006 or 400 | `(516.0769284035646, 304.3058542406828)` |

A future implementation could store the canonical distance correctly and recompute `from.dist(aim)` specifically for scatter. Both assertions would still pass.

**Fix.** Retain the original rounding examples and add a distance deliberately `0.5e-9 m` beyond each limit. With the existing seed these produce distinguishable impact coordinates. Assert that the raw and canonical expected impacts differ, then require the canonical one.

Also extend the existing hash mutation test to change `launch_distance` alone, restoring it afterwards. The field is correctly hashed today, but its omission would escape that test.

### D4 — **non-blocking** — The implementation status overstates coverage

`sprints/planning/ruleset/ruleset.md:10–13`  
`sprints/planning/reference-config/reference-config.md:10–11`  
`sprints/planning/roadmap.md:18–19,43–45`

The status edits are faithful to the instruction given. The roadmap itself identifies a further implementation stage after sprint 003 for coaches, orders and the spec scout's fixed controller.

I would narrow the shared status wording to:

> As of sprint 002, the simulator follows draft v9 and ref-8 for the simulation core, sensing, unit life cycle and weapons. Firing reveals, hit reports, scoring, arena broadcasts and segment end are scheduled for sprint 003. Coaches, orders and the spec scout's fixed controller follow later.

This is documentation housekeeping.

## Validity check 3

`crates/krobots-sim/src/validity.rs:752–765`

I confirm the widening is conservative.

- **Beams:** `range + largest_target_radius + 2ε` safely covers range and tangency tolerance.
- **Lobs:** `max_range + max_scatter + blast_radius + 2ε` covers an accepted physical launch distance up to ε beyond maximum and blast membership up to ε beyond the nominal radius. Scatter uses the canonical maximum, so it requires no additional allowance.
- Field snapping requires no further allowance because range is measured from the resulting aim point.

The existing travel tolerance adds a further conservative numerical allowance. Crossroads retains all five earliest-impact ticks.

## Independent verification

I ran the existing test binaries and release runner read-only. The runner identified the build as `972d275147dc`.

| Check | Result |
|---|---|
| Simulator unit tests | 263 passed |
| Replay tests | 7 passed |
| Balanced against Scout net, seed 20261219 | `0xa4642a53d522e3c0` |
| Mortar battery against Full mixed, seed 20261219 | `0xc6da002257e1738c` |
| Mortar battery against Mortar battery, seed 1 | `0x7aa9dfa0a2208922` |
| Scripted demonstration, seed 20261219 | `0xedc1d98c39b067e1` |

Every pairing reproduced its hash under shuffle 1693 with both field arrays reversed. The mortar mirror produced 139 launches and one lob still in flight.

I did not rebuild, repeat the planted mutations, or independently rerun formatting, lint and doc tests.

**D1 is the sole ship blocker.** A focused confirmation of that correction and its regression tests is sufficient. I see no reason to reopen the rest of the sprint.

SPRINT 002: FIX FIRST