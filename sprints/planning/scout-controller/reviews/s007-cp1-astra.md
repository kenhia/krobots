CHECKPOINT 1: REVISE

### Findings

**A1 — blocking — `crates/krobots-sim/src/sensing.rs:240–241, 270–279, 373–449`.** A whole circle internally tangent to two adjacent square sides is published as three arcs. The existing `(90,90), r=10` fixture produces spans of 90°, 135° and 135°. An inscribed circle produces four quadrants. Both violate §4.1's two-semicircle requirement.

Detect whole-disc containment in the closed square before splitting arcs for publication. Publish two semicircles in every such case. Leave sensing geometry unchanged. At lines 2273–2333, assert the count and diameter chords for all enclosed fixtures, including four-side tangency. Reconstruction alone passes despite this defect.

**A2 — blocking — `crates/krobots-api/src/clearance.rs:129–131, 171–173`.** Hull edges are evaluated in winding order, contrary to §2's increasing endpoint order. This can change a clearance decision. For the triangle `(0,0), (13,0), (0,27)` and point `(13.596010017653597, 12.592893712203583)`, reversing the hypotenuse changes the calculated distance from just above `6−1e−9` to just below it.

Canonicalise each hull edge before distance calculations, retaining winding order for containment. Pin this example for both point and segment queries.

**A3 — blocking — `crates/krobots-sim/src/segment.rs:737–745, 985–1004, 1143–1153`.** Fixed-controller construction bypasses `guarded`, and a subsequent scout panic is attributed to the team's program. Apply the ruling below to construction, execution and both replay-declaration sites. Preserve independent construction attempts in the failing phase. Test each failure operation, attribution and canonical failure selection.

**A4 — should-fix — `crates/krobots-api/src/clearance.rs:291–296`.** `total_cmp` distinguishes signed zeros before comparing y. The collinear input `(-0,5), (+0,0), (+0,10)` consequently loses the endpoint `(0,0)` during hull construction. Canonicalise zero coordinates before sorting and add a regression test. The public helper should handle this even if ordinary published geometry rarely encounters it.

**A5 — should-fix — `crates/krobots-run/tests/records.rs:57–80, 270–290`.** The refused `GoTo` addresses a non-scout. Consequently the test never exercises a retained `GoTo`. Add an invalid destination addressed to a scout with an existing `GoTo`, verify both attempted and retained flags independently, and exercise an accepted flag-only replacement at the same point.

**A6 — should-fix — `crates/krobots-sim/src/segment/coach_tests.rs:540–594`.** The revised tick-zero test establishes the standing order but no longer establishes that the scout acted on it. Restore that assertion through observable movement or declared controller state at checkpoint 2. Also assert that no scout roster position appears in `stream_positions()`.

**A7 — should-fix — `crates/krobots-shell/src/scene.rs:620–627, 754–771`.** Searching seeds is sound, but the predicate permits a long beam and measures launch position whereas `latest_fight` uses the firer's current position. Require `Weapon::Lob` and current separation greater than `FIGHT_REACH`. Identify pad outlines by their rendering attributes and pad location as well as radius, so an erroneous oversized body ring cannot disappear from the footprint test.

**A8 — note — contract accepted.** The order definition, validation, default, signed-zero handling, both encodings, hashing and JSON representation are correct. Keep `go_to(point)` as a documented convenience. The crate boundary and `ScoutState::declare` meet §§1 and 9, including field order and absence markers. No additional persistent state is needed for navigation. The clearance helper's public surface and clipped-disc distance construction are sound.

I accept `draft-11`, `ref-11-scout` and `scout-1` for this intermediate build. The seed 4 substitution and delayed `hold_fire` comparison preserve their guarantees.

I ran 21 focused tests from the existing binaries successfully. I did not rebuild or rerun the full gate.

### Council rulings

**1. §6 — P1 is S.** Reading (a). Add to *Aim point* `[council]`:

> A grid route includes its start node `S` as `P1`, including when `S = T`. A direct route consists of `D` alone.

**2. §8 — same-call baseline, clear after triggering.** Both builder recommendations accepted. Add to *Stall* `[council]`:

> When a gap or a change of destination, effective keep-away setting or target node clears the tracker, the current call establishes the new low if eligible. A call on which a stall triggers leaves the tracker clear, including after any second plan. The next eligible call establishes a new low.

**3. Ruleset §8 — fixed-controller failure belongs to the league.** Reading (b). Add after K1, `v12 [council]`:

> The fixed scout controller is a league program. Its construction, execution and replay-state declaration are subject to the same failed-run rules as team programs. Record a failure of that controller against its released controller version, with the gate, roster position, operation and tick. It is a league failure and incurs no team fault or penalty. The run supplies no competitive result or placement.

All three are clarifications of the existing contract. None requires a fresh ruling from Ken before implementation.