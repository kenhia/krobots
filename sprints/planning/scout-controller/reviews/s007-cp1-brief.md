# Sprint 007 checkpoint 1 review (scout-1 contract)

Astra: this is the first of three checkpoints in the build of the XS spec scout's
fixed controller (korg proposal 5601, work item 5595). You agreed the specification
(`sprints/planning/scout-controller/scout-controller.md`, scout-1 draft 4) and checked
Ken's rulings into ruleset v12 / ref-11. The builder (Opus) has committed the contract
on branch `007-scout-controller`, commit `6389704`; the working tree you are reading is
that commit. Read-only as always. `git diff main..HEAD` shows the change.

The builder's handoff is pasted at the end. Navigation is NOT built yet: at this commit
the scout holds still. Review the contract, not the missing controller.

## Please review

1. **The order contract.** `crates/krobots-api/src/orders.rs`, `crates/krobots-sim/src/orders.rs`,
   `crates/krobots-run/src/records.rs` and their tests. Does `ScoutOrder::GoTo { point, keep_away }`
   meet ref-11 section 6 (T5, T6) and 8.1 and spec section 3 everywhere it must: validation,
   default, both encodings, hashing, accepted and refused records, replay comparison?
   Is the `go_to(point)` keep-away-on convenience constructor acceptable in a public API,
   or should the flag always be written out?

2. **The crate and construction.** `crates/krobots-scout/`, `build_controller` in
   `crates/krobots-sim/src/segment.rs`, the boundary test. Is the replay declaration of
   `ScoutState` what spec section 9 requires (fields, order, encodings)? Anything in the
   state shape that will have to change at checkpoint 2, when navigation is built?

3. **The block-clearance helper** (`crates/krobots-api/src/clearance.rs`) against spec 4.1,
   and the arc publication fix in `crates/krobots-sim/src/sensing.rs`. Correctness of the
   geometry, determinism (no order dependence), and whether the public surface is what a
   manager should be given.

4. **Version strings.** `RULES_VERSION = "draft-11"`, `CONFIG_VERSION = "ref-11-scout"`,
   scout controller `"scout-1"` recorded in the report and the records header. Confirm or
   object.

5. **The three decide-with-council lines** in the handoff. For each: your ruling, and
   whether it needs a text change to the specification or ruleset (give the exact text
   and the marker) or is already determinate. Say plainly if any needs Ken.
   - Section 6: is P1 the start node S?
   - Section 8: (i) does the call that clears the stall tracker also establish the new
     low; (ii) after a stall triggers and the scout replans, is the tracker left clear?
   - Ruleset T15/T17: a panic in the fixed scout controller: recorded against the team's
     program, or against `scout-1`? Whose failure is it, and does the run count?

6. **Test changes.** The fixtures that moved (seed 7 to 4; the viewer test searching seeds
   1 to 40; the `holds_fire` replay test). Any that weakened a guarantee?

7. Anything else you would not let through to checkpoint 2.

## Reply format

First line: `CHECKPOINT 1: PROCEED` or `CHECKPOINT 1: REVISE`. Then numbered findings,
each with file and line, severity (blocking / should-fix / note), and the fix. Then your
rulings on item 5. Keep it tight.

## Builder's handoff (korg 5602)

Built: version strings as above; `ScoutOrder::GoTo { point: Vec2, keep_away: bool }` and
`Recall`, `ScoutOrder::go_to(point)` keep-away-on constructor; default
`GoTo { own pad, keep_away: true }`; validation checks the point only; negative zero made
positive with the flag kept; `hash_order` and `order_words` include the flag; every
recorded GoTo carries `"keep_away"`. Crate `krobots-scout` (api only; boundary test
applies the teams crate's Cargo-metadata check to it): section 2 constants, `Node`,
`TempBlock`, `Stall`, `ScoutState` and its replay declaration: `last_call`
(0 | 1,tick,positive), block count then x bits, y bits, expiry each, yield end
(0 | 1,tick), last yield start (0 | 1,tick), stall (0 | 1, D.x bits, D.y bits, keep_away,
row, column, low cost, low tick). `command` returns zero speed and turn. For
`UnitKind::Scout` the simulator builds `ScoutController::new(&setup)` and never calls the
team's factory; `runs_team_code(Scout)` is false, scouts get no random stream. Helper in
`krobots_api::clearance`: `BlockRegion { Hull, Disc }` with `of`, `dist_to_point`,
`dist_to_segment`; `reconstruct(arc)`; `block_dist_to_point`, `block_dist_to_segment`.
`published_arcs` in sensing publishes any arc over pi as two equal halves.

decide-with-council lines:

- Section 6 Route / Aim point. Reading (a): the route's points are S, ..., T (plus D), so
  P1 = S, tested at radius r exactly as start-node candidates were. Reading (b): the route
  starts at the node after S. Builder recommends (a).
- Section 8 Stall. (i) When the tracker is cleared for a gap or a change of destination,
  keep-away setting or target node, does the same call (if eligible) establish the new low,
  or does tracking start on the next eligible call? (ii) After a stall triggers and the
  scout "plans once more", is the tracker left clear for that call, or established from
  the replanned route? Builder recommends (i) same call establishes it; (ii) left clear.
- Ruleset section 8 (T15, J1) with T17. A panic in the fixed scout controller is league
  code failing. Reading (a): a failed run recorded with the team's program name (what the
  shared guard does today). Reading (b): recorded against `scout-1` with gate and roster
  position. Builder recommends (b).

Open points: Hunter's controller keeps an unreachable scout-order branch and two team
READMEs still describe driving scouts (planned for checkpoint 3).
