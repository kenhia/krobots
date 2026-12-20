# 007 — The XS spec scout's fixed controller (scout-1)

korg proposal 5601, work item 5595. Branch `007-scout-controller`.
Overseen sprint: Opus implements as a background subagent, unattended; the
overseer and Astra review at each of three checkpoints, and the ship waits
for the overseer's clearance.

## Goal

Build the fixed controller every XS spec scout runs, to the council's
specification `planning/scout-controller/scout-controller.md` (`scout-1`,
draft 4) under ruleset draft v12 and reference configuration ref-11, with
Ken's keep-away setting of 2026-12-20 (`ScoutOrder::GoTo { point,
keep_away }`). The specification is the contract: where the build would
have to guess, the question goes back to the council as a
"decide-with-council" line in the checkpoint handoff, not into code.

Three checkpoints (proposal notes):

1. **Contract.** The crate skeleton, the `ScoutOrder` change through api,
   sim and run records, how the simulator constructs the scout controller,
   the block-clearance helper, the version strings, and a full read of the
   specification for ambiguities.
2. **Controller.** Navigation, keep-away, right of way, stall and replay
   state (§3 to §9), with the §12 cases as tests.
3. **Wrap-up.** Benchmark, migrated replay tests, docs, the manager-facing
   copy of the specification, this record.

**Not in this sprint:** armed contention and the one-armed-unit entry rule
(ruleset v12 §3.1, §9.5, §9.6, §10.3; work item 5600). `Segment::contenders()`
is unchanged.

## Premise check (start of sprint)

- 5595: premise holds. Scouts ran their team's controller
  (`runs_team_code` returned true for `UnitKind::Scout`, with a private
  random stream), `ScoutOrder::GoTo` carried a point only, and there was no
  `krobots-scout` crate and no block-clearance helper. The observation
  representation published a circle internally tangent to a square side
  as one arc spanning 2π (its first and last samples equal), which no
  three-point reconstruction can use.

## Log

### Checkpoint 1: the contract

**Versions.** `RULES_VERSION` stays `draft-11`; `CONFIG_VERSION` is now
`ref-11-scout` (ref-10 plus ref-11's scout order and fixed controller,
without ref-11's armed contention); the scout controller is `scout-1`,
exported as `krobots_scout::VERSION` and `krobots_sim::SCOUT_CONTROLLER_VERSION`.
It is recorded with every result: the report prints `scout controller:
scout-1` and the JSON Lines header carries `"scout_controller":"scout-1"`.
`draft-12` / `ref-11` are kept for the build that also has armed
contention. Proposed for the overseer and Astra to confirm.

**The order.** `ScoutOrder::GoTo { point, keep_away }` and `Recall`, in
`krobots-api`, with `ScoutOrder::go_to(point)` for the default setting
(`keep_away: true`). Through the simulator: the default order is
`GoTo { own pad, keep_away: true }`; validation checks the point only (the
flag "accepts either value"); a negative-zero point is made positive and
the flag kept; the state hash and the bit-for-bit replay encoding both
include the flag, so a flag-only replacement is a different standing
order and a different record. In the run records every `GoTo`, accepted,
refused or retained, carries `"keep_away":true|false`; `Recall` is
recorded as before. Hunter's coach sends its scouts `GoTo` with keep-away
on.

**The crate.** `crates/krobots-scout`, depending on `krobots-api` alone;
the boundary test (`crates/krobots-run/tests/boundary.rs`) now holds it to
the same Cargo-metadata check as `krobots-teams`. It holds the §2
constants, the §9 state (`ScoutState`: previous call, temporary blocks,
yield end and last yield start, stall tracker) and its replay declaration
(absent entries explicit, coordinates by bits, blocks in insertion order
with their count), and `ScoutController`, which at this checkpoint holds
still and remembers its calls. Navigation is checkpoint 2.

**Construction.** `krobots-sim` depends on `krobots-scout`. A new
`build_controller` in `segment.rs` builds `ScoutController::new(&setup)`
for every `UnitKind::Scout`, irrespective of the team program, and asks
the team's factory (as a guarded program operation) for every other unit.
`runs_team_code(Scout)` is now false, so a scout has no random stream: the
transitional scout stream is gone, and the scout is lent the empty
`NoStream`. The scout's calls and replay declarations go through the same
per-tick path as every controller.

**The block-clearance helper (§4.1).** `krobots_api::clearance`:
`BlockRegion::of(cell, &BlockShape)` gives the region (a convex hull, or a
reconstructed disc clipped to the block's closed 40 m square), with
`dist_to_point(p)` and `dist_to_segment(a, b)` (zero inside or meeting;
the segment's ends taken in increasing `(x, y)` order). `reconstruct(&ArcPiece)`
is the §4.1 three-point formula with its rejection rules, exposed so a team
can use it. `block_dist_to_point` and `block_dist_to_segment` are
one-call conveniences. `DISCOVERY_CELL` and `cell_square` moved into the
api (the simulator re-exports the constant). Distances to a clipped disc
are computed exactly from a finite candidate set (chords along the
square's sides, radial projections, and the two circle points whose
normals are perpendicular to the segment), checked against sampling.

**The observation representation (§4.1).** The picture now publishes any
arc spanning more than π as two equal halves, so a circle internally
tangent to its square's side is two semicircles and a nearly complete
circle is two halves plus its short arc. Sensing still looks for the whole
piece; only the published samples change. A test cuts six circles
(wholly inside, tangent to one side, to two sides, just crossing a side,
and two large ones) and checks every published arc reconstructs the true
circle and every block's region, rebuilt from what is published, is the
true clipped disc.

**Tests changed because scouts no longer run team code.**
`the_firing_mode_is_declared_controller_state` plays until Balanced's
Trooper (its fifth unit) has deployed, since its first four are scouts;
the fighting-teams fixtures moved from seed 7 to seed 4 for the early
ending (to be re-chosen at checkpoint 2, when scouts move); the coach test
reads the scout's standing order from the segment instead of a team
controller call; the construction test expects no factory call for a
scout; the viewer's footprint test skips a pad's own outline (a scout left
at its pad is centred on it); the viewer's fight-framing test searches
seeds for its property instead of pinning one.

`just check`: green, 458 tests (446 at the end of sprint 006).

Hashes at checkpoint 1 (scouts hold still; these change again at
checkpoint 2):

| Arguments | Final state hash |
| --- | --- |
| `--seed 7` | `0x1edc18436e74856a` |
| `--seed 20261219` | `0xd2fa5e36b6aeaec1` |
| `--seed 4 --program1 wanderer --program2 hunter` | `0x1577fb0cbd7ab627` |

**Decide-with-council, from a full read of the specification:**

1. §6, *Route* and *Aim point*: whether the route's first point `P1` is
   the start node `S` (the route "from S [...] ends at T", and `P1` is
   tested at radius `r` exactly as a start-node candidate was) or the node
   after `S`. Recommended: `P1 = S`.
2. §8, *Stall*: when the tracker is cleared for a gap or a change of
   destination, keep-away setting or target node, whether the same call
   establishes the new low; and whether, after a stall triggers and the
   scout plans once more, the tracker stays clear for that call.
   Recommended: yes, and yes.
3. Ruleset §8 (T15, J1) and T17: a panic in the fixed scout controller is
   league code failing, not a team program. Whether it is recorded as a
   failed run against the team's program (what the shared guard does
   today) or against `scout-1`. Recommended: a failed run, recorded with
   program `scout-1`, the gate and roster position.

Open at this checkpoint: the scout holds still until checkpoint 2, so this
commit is a contract, not a playable build; Hunter's controller still has
a branch for scout orders, now unreachable, and the Hunter and Wanderer
READMEs still describe driving scouts (both go at checkpoint 3 with the
docs).

### Checkpoint 1 review and fixes

The overseer and Astra reviewed checkpoint 1 (handoff korg:5603; Astra's
reply and the brief are now `planning/scout-controller/reviews/s007-cp1-astra.md`
and `s007-cp1-brief.md`). The order contract, crate boundary, state
declaration, helper surface and version strings were accepted. Seven fixes,
in one commit before the controller:

- **A1** A whole circle inside its closed square, tangent to any number of
  sides, is now published as exactly two semicircles. Before, a circle
  tangent to two adjacent sides came out as three arcs (90°, 135°, 135°)
  and an inscribed one as four quadrants: every arc reconstructed, so the
  checkpoint 1 test passed, but §4.1 says two semicircles. The published
  arcs are chosen by containment before any splitting; sensing is
  unchanged.
- **A2** Hull edges are measured with their ends in increasing `(x, y)`
  order (§2), not winding order; Astra's triangle flips a `6 − 1e−9`
  clearance decision otherwise. Pinned for point and segment queries.
- **A3** Ruling 3 below: the fixed controller's construction, execution and
  both declarations are guarded, and a failure is recorded against
  `scout-1` as a league failure (`Failure::league`, and the report says
  "league failure: no team fault"). A scout's failed construction does not
  stop its team's or another team's other attempts in the phase; the
  lowest gate and roster position is reported whichever kind failed.
- **A4** Signed zeros are made positive before the hull sort.
- **A5** The records test sends an invalid destination to a scout holding
  its default `GoTo` (attempted flag false, retained flag true) and a
  flag-only replacement at one point.
- **A6** No scout has a stream position (checked in the coach test and the
  new `segment/scout_tests.rs`). The "scout acted on its tick-0 order"
  assertion returns at checkpoint 2.
- **A7** The viewer's fight test requires a lob and the firer's current
  separation over `FIGHT_REACH`; the footprint test recognises a pad
  outline by centre, radius and pen.

**Council rulings added to the planning documents during sprint 007,
awaiting Ken's review** (all three marked [council]; Claude and Astra
agree, Ken has not ruled):

1. Scout specification §6, *Aim point*: a grid route includes `S` as `P1`,
   even when `S = T`; a direct route is `D` alone.
2. Scout specification §8, *Stall*: a gap or a change of destination,
   keep-away setting or target node clears the tracker and the same call
   establishes the new low if eligible; a call on which a stall triggers
   leaves the tracker clear.
3. Ruleset §8, after K1 (`v12 [council]`): the fixed scout controller is a
   league program, its failures are failed runs recorded against its
   released version, with no team fault or penalty.

`just check`: green, 464 tests.

The fixes are commit `b4ecf15`.

### Checkpoint 2: the controller

`krobots-scout` now implements scout-1 §3 to §9. Its modules follow the
specification: `world.rs` is §4 (blockers, threats, the clearance and
temperature tests), `grid.rs` §5, `plan.rs` §6 with the caches of §9,
`motion.rs` §7, and `lib.rs` §3, §8 and the declared state.

- **Cached against uncached.** `ScoutController::new` is the cached
  controller the simulator builds; `ScoutController::uncached` rebuilds the
  graph on every call and finds its target and costs by exhaustive search.
  It shares the grid construction, heat pruning, route walk, movement and
  state machine, so it checks the caches and the early-ending searches,
  not the whole specification; the brute-force layer and heat-map tests
  check the pruning independently. Every bench case runs both side by side
  and requires identical command bits and identical declarations on every
  call, and two segment-prefix tests replace the simulator's scout factory
  with that twin (the first 400 ticks under reordered storage, and the
  first 300 under two different team programs).
- **What is cached**, each entry a pure function of the words it is keyed
  on: the grid; the base layer (discovered blocks and pads) and the whole
  layer, by every blocker's words; the heat map (hot nodes, cold edges)
  by the threat positions, with a generation that moves only when the map
  itself changes; and the searches. Searches end early, as §9 permits:
  travelling mode takes allowed nodes in order of distance from `D` and
  searches from each until one reaches `S` (a search that exhausts its
  component rules the component out), and stops once every node up to
  `cost(S) + 14` is settled, which is every cost the route walk reads.
  Escape mode stops at the first bucket holding a cold node. Nothing
  cached is declared, and discarding every cache changes no command or
  declaration (the twin tests).
- **Pruning is not caching.** A node or edge far from a blocker's box (by
  more than the clearance plus 1e-6 m) is clear of it, and an edge with
  both ends 8 m beyond `K` is cold; both are exact shortcuts, and tests
  compare the pruned layer and heat map with brute force.
- **Speed.** Wanderer against Hunter, seed 1, 6000 ticks: 7.4 s release
  (19.7 s before the search and heat work; the hash did not move). The
  ten-scouts benchmark is checkpoint 3.

**Fixtures re-chosen.** With the scouts moving, seeds 3, 10, 11, 13, 18, 19
and 22 of 1 to 24 end early (Wanderer v Hunter). The early-ending fixture
is seed 11 (ends after tick 4156, which is after 4125, so a 5500-tick
limit's later broadcast schedule still shows in the tick-limit test), and
the tick-limit fixture is seed 1 (seed 3 now ends early). A6's tick-0
assertion is back: the scout's tick-0 call asked for a positive speed and
it is moving.

**Every §12 case is a test** (the table is in the checkpoint 2 handoff).
The bench (`segment/scout_cases.rs`) gives one Swarm scout a view the test
writes and moves it with the simulator's own movement and collisions
against the real Crossroads field; the segment cases are in
`segment/scout_tests.rs`.

Things the build had to read closely, none of them a guess:

- Friendly units can observe closed pads after leaving protection. The
  bench supplies a deliberately stale picture to test schedule precedence.
  A segment case checks discovery by an earlier scout and deployment of a
  later scout while further pads remain closed. (Corrected at the
  checkpoint 2 review, B2: this paragraph first said the case could not
  arise, forgetting that protection ends on leaving the gate.)
- The 4 m wall case is a direct route (11 m, clear at `r`), as §6 intends.
- Exactly 160 m: the scout at `(494.75, 465)` escapes to the node
  `(495, 465)`, exactly 160 m from the threat and so cold, 0.25 m away.

`just check`: green, 499 tests (464 at the fixes commit), 1 min 29 s.

### Checkpoint 2 review and fixes

The overseer and Astra reviewed checkpoint 2 (handoff korg:5605). Astra's
reply and the brief are `planning/scout-controller/reviews/s007-cp2-astra.md`
and `s007-cp2-brief.md`. They accepted the controller against §3 to §9 and
the three early-ending optimisations as exact. One defect and six weak
tests, fixed in one commit:

- **B1** (blocking) A team factory failure no longer `break`s out of the
  team's deployments: a per-team flag skips only the team factory's later
  calls, so a later scout at that gate is still built (ruleset §8 K1). A
  test deploys a failing team unit, a scout and another team unit on one
  tick, counts every construction attempt, and gets the same failure with
  the teams stored in either order. It fails on the old code. The
  injected-fault test now tells the declaration straight after
  construction from the one after execution on the same tick.
- **B2** The paragraph above that said a scout could not see its own later
  pads closed was wrong, and is corrected. A Scout net segment case now
  checks it: scout 0 sees scout 6's pad closed on tick 11, and scout 6
  deploys there on tick 12 and arrives.
- **B3** Competing threats use Astra's fixture: the target `(955, 345)`,
  cost 110, wins the northern tie, under both contact orders. The all-hot
  case starts away from the gap and pins the lowest of four farthest
  nodes. Moving one threat 2 m leaves every node hot but moves the target.
- **B4** The flag-only escape starts 15 m inside the hot region and comes
  back to `D` with the threat still observed. New cases: a yield cancelled
  by entering escape (`yield_end` clears, `last_yield_start` survives), and
  a flag flip that keeps an existing contact block.
- **B5** A scripted-hit segment: the coach replaces the order during the
  stun, and the reboot-tick call has the replacement in its view and a
  different command from the old order's. The stall's block direction is
  pinned toward the aim point. Its command equals a fresh plan from a
  controller resumed with that block.
- **B6** The roaming test requires every ordered scout more than 50 m from
  its pad. The two whole-segment comparisons are described as
  segment-prefix comparisons (400 and 300 ticks).
- **B7** Stunned blockers: each size class's contact just inside its
  clearance forces a grid route at age 149 and not at 150. Just outside
  that clearance it never blocks. A disabled contact blocks nothing. A
  protected active contact blocks nothing and is a threat with
  keep-away on.
- **B8** The uncached twin is described for what it checks (above).

The controller gains two read-only additions for these tests:
`ScoutController::inspection` (what the last plan chose, which is neither
state nor declared) and `ScoutController::resumed` (an uncached
controller restored from a declared state). No strengthened test exposed
a controller defect.

**Council clarifications added during sprint 007.** Claude and Astra agree
on all five; Ken has not ruled on any of them:

1. to 3. are the checkpoint 1 rulings above, awaiting Ken's review.
4. Scout specification §4 item 4: an observed XS contact uses
   `mechanics.catalogue.scout.radius`, and S, M and L use the catalogue
   chassis radius of their size class.
5. Scout specification §3: two destinations are the same exactly when
   their coordinates' bits are equal, whichever order forms supplied them.

`just check`: green, 505 tests.

The fixes are commit `553bbf7`.

### Checkpoint 3: the wrap-up

**The benchmark** (§12: "a benchmark with ten scouts a team before any
finer grid is considered"). This is `just bench-scouts`, the ignored test
`ten_scouts_a_team_benchmark`. It runs three Scout net teams on
Crossroads: thirty scouts, each sent to a fresh pseudo-random point of the
field every 200 ticks, half of them with keep-away on. The teams' other
units hold still and nobody fires. Every scout call is timed. Release
build on cleo:

| Run | Ticks | Wall | Scout calls | In scout calls | Mean | Median | p99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| cached | 6000 | 56.3 s | 179,730 | 54.3 s (96%) | 302 µs | 29 µs | 1.33 ms | 5.4 ms |
| cached | 1000 | 10.0 s | 29,730 | 9.7 s (96%) | 325 µs | 25 µs | 1.82 ms | 3.4 ms |
| uncached | 1000 | 39.2 s | 29,730 | 38.8 s (99%) | 1304 µs | 1755 µs | 2.76 ms | 4.2 ms |

The caches buy about four times. The median call is cheap: the layer, the
heat map and the searches are reused. The mean is set by calls that must
search again, and those are mostly a scout with keep-away on whose threat
set moved in a way that changed its heat map. In play
the cost scales with the number of scouts. Hunter against Hunter with
Scout net (twenty scouts, fighting) takes 16.4 s for 5495 ticks; Wanderer
against Wanderer with Scout net takes 1.6 s for 6000 ticks, because its
scouts are never ordered and hold at their pads.

On the question the case asks: a finer grid should not be considered on
this evidence. At 10 m a thirty-scout segment already costs about a minute
of one core. A 5 m grid has approximately four times as many nodes and
edges. Its actual search cost needs measurement. The present throughput
gives us no reason to refine the grid yet. Whether a minute is acceptable league
throughput is Ken's call: korg work item 5606.

**The published specification.** `crates/krobots-scout/SPECIFICATION.md`
is the copy for managers, beside the source. It has its own header, and
below that it is the council's text word for word, clarifications
included; a test (`krobots-scout/tests/specification.rs`) fails if the two
drift. The crate has a README, and the teams README links the
specification where it explains that a team's scouts are not driven by its
own code.

**Hunter and Wanderer.** Hunter's controller loses its branch for scout
orders, which became unreachable at checkpoint 1: a scout order is never
given to a unit Hunter's controller runs, and the match arm now holds at
the pad with a comment saying why. Play is unchanged and the versions
stand. Both READMEs now say the XS spec scouts run `scout-1`. Hunter's
coach orders them `GoTo` the waypoint with keep-away on; Wanderer has no
coach, so its scouts keep their default order and stay at their pads.

**Docs.** CLAUDE.md (status, versions, the new crate, `just bench-scouts`,
the specification under "Read first") and the roadmap (sprint 007 and step
3 done; next, armed contention).

**Repaired in passing** (at the final review, authorised by the overseer):
the reference configuration's header and the ruleset's both still said
the simulator followed ref-10. Each now says it implements draft v11 with
ref-11's scout order (`CONFIG_VERSION` `ref-11-scout`, sprint 007), and
that armed contention (work item 5600) is still to be built. Only that
sentence changed in each.

`just check`: green, 506 tests passed and 1 ignored (the benchmark), 1 min 34 s.
