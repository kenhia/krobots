# 001 — Sim core without weapons

korg proposal 5526. Work items 5520 to 5525. Branch
`001-sim-core-without-weapons`. Overseen sprint: Claude (Fable) oversees and
Astra reviews at three checkpoints (handoff korg:5529); Opus implements as a
background subagent on cleo.

Spec: [reference configuration ref-4](planning/reference-config/reference-config.md)
and [ruleset draft v6](planning/ruleset/ruleset.md).

## Goal

Two teams of units that only drive and look play a full segment headless on
Crossroads, and the same seed and build give the same final state.

## Premise check (start of sprint)

- 5521 catalogue and rosters: premise holds. Every figure in ref-4 §9.2 to
  §9.5 and the Trooper (§8.2) was recomputed by hand from §3 to §5 before any
  code and agrees with the document.
- 5520 field and validity: premise holds, with one wording drift. The work
  item says "four field validity checks", the overseer brief says "three".
  ref-4 §9.1 lists four; all four are built.
- 5522 to 5525: not checked yet; they come after Checkpoint 1.

## Log

### Checkpoint 1: 5521, then 5520

#### 5521 — catalogue, unit construction, roster validation

What landed in `krobots-sim`:

- `config`: match parameters (ref-4 §2) and movement constants (§5) as data,
  with `CONFIG_VERSION = "ref-4"`. Stun grace is integer arithmetic
  (`ceil(40% × reboot)`), so 0.4 × 150 cannot round to 61 in binary.
- `catalogue`: the chassis and component tables as rows keyed by a typed id;
  per-unit limits (R1 ≤ 2, R2 ≤ 1) are a column, not code. The scout and the
  Trooper are catalogue entries; the Trooper's 137 cr is stored fixed and a
  test checks it against the §7 rounding rule (`discounted_price`, halves up).
- `unit`: `Rules::build` turns a scout, Trooper or custom design into a
  `UnitSpec` (price, mass, thrust, slots, IP, energy, sensors with mount
  bearings, emitters, reboots, reboot and grace ticks, top speed,
  acceleration, reverse, turn rate, energy per metre). An illegal design is
  refused with every reason, not the first.
- `roster`: budget, 30% standard cap (inclusive), 24 units; every reason.
- `reference`: the eight §9.2 designs and the eight §9.3 to §9.5 rosters as
  public data, because the reference opponents are permanent fixtures.

Tests: every §9.2 row (price, mass, slots, IP, top speed to two places),
every roster (count, total, standard spend), the scout's §8.1 figures
including the 0.42 energy a tick at a sprint, the Trooper's §8.2 figures and
intent 6's 1.12 to move, intent 8's cheapest figures, and refusals for each
illegal case.

Readings taken (not ambiguities, stated so a reviewer can check them):

- Every unit's sensor list starts with the free 40 m proximity sensor
  (ruleset §3.3, "free and massless on every unit"), the scout included.
- A sensor must be given a mount bearing, even the 360° S3 mast, because
  ref-4 §4.4 says the bearing is chosen when the unit is built. A bearing on
  a non-sensor part is refused.

Ambiguity found:

- **A1. No roster minimum.** ref-4 §2 gives "Max units per roster | 24" and
  ruleset §3.1 "A roster has at most 24 units"; neither gives a minimum, so
  an empty roster is legal as built. Behind `roster::MIN_ROSTER_UNITS`
  (`None`). An empty roster is never in contention (ruleset §9.6), so it
  matters only as a degenerate entry.

#### 5520 — field, static obstacles, gates, validity checks

What landed in `krobots-sim`:

- `geom`: points, rectangles, circles and convex polygons (either winding
  accepted, concave and degenerate refused), point and segment distances,
  separating-axis overlap with and without touching. Shapes are closed.
- `field`: a field is data: bounds, gates (area, inward direction, pads in
  deployment order) and numbered static obstacles. `Field::crossroads()` is
  ref-4 §9.1. Pads come from the gate's 30 m cells and are sorted by the
  §9.1 rule, and tests compare all three gates against the written-out
  table. Closed launch pads are not in the obstacle list (§2.1).
- `validity`: `check_field` runs well-formedness plus the four §9.1 checks
  and returns every violation. `earliest_impacts` computes the check-3 bound
  for every ordered pair of gates and every catalogue emitter from the
  catalogue and match parameters, not from typed-in figures.

Tests: Crossroads passes all four checks; its figures (gate centres 1160 and
688 m, nearest pad 492.4 m for 1–3, 2–3, 3–1 and 3–2, diagonal 1664 m)
match; the earliest-impact table (B1 89, B2 72, B3 52, L1 62 launching on
22, L2 60 launching on 0) is reproduced on all four nearest pairs; the
attacker's travel matches the `4n(n+1)/30` and `4n − 28` closed forms. One
failing field per check: a field cut in two, a 22 m gap between discs
(26 m passes), an obstacle in a gate (touching passes), overlapping gates,
gates too close for check 3, check 3 failing at exactly tick 46 (strict),
an 800 × 600 field for check 4, and malformed gates. Listing gates in
another order gives the same verdict.

Readings taken:

- The check-1 route search is a 1 m grid with every step tested as a swept
  segment, so it is sound (a route it finds is real) and not complete (a
  corridor within about a metre of 24 m may be missed). Crossroads has no
  corridor that close.
- Check 3 "a shot after `n` movement steps launches on tick `n − 1`" is
  read with a floor of tick 0, which is what the table's L2 row (0 m to
  travel, launch on tick 0) already does.
- Well-formedness beyond the four checks: a gate must have at least 24 pads
  (ruleset §2, "enough reserved deployment positions for a full roster"),
  each pad inside its gate area, and the gate area inside the field. The
  last is not written anywhere; a gate outside the field would put pads
  off the field. Flagged as A5 below.

Ambiguities found:

- **A2. Check 1's endpoints.** ref-4 §9.1: "Every gate has a route to every
  other gate wide enough for an L chassis (24 m)." It does not say from
  where to where. Built as gate-area centre to gate-area centre
  (`validity::route_endpoint`), the narrowest reading. "From every pad" or
  "from any point of the area" are the alternatives.
- **A3. Does touching count as overlap in check 2?** ref-4 §9.1: "No static
  obstacle overlaps a gate area, and gate areas do not overlap." Built as a
  shared region of positive area, so touching passes
  (`validity::TOUCHING_IS_OVERLAP = false`).
- **A4. Pad order is defined only for axis-aligned gates.** ref-4 §9.1:
  "pads furthest along the inward heading first, then by the other
  coordinate ascending." "The other coordinate" has no meaning for a
  diagonal inward heading, so a field can state only the four axis
  directions (`field::Inward`).
- **A5. Must a gate area lie inside the field?** Not stated; built as a
  well-formedness requirement (`FieldViolation::GateOutsideField`). Likewise
  nothing says whether a static obstacle may extend past the field edge;
  that is not checked.
- **A6. Three checks or four?** The work item says four, the overseer's
  brief says three, ref-4 §9.1 lists four. All four are built.

### Checkpoint 1 review and fixes

Reviewed by the overseer (handoff korg:5531) and Astra
([reviews/sprint-001-cp1-astra.md](planning/reference-config/reviews/sprint-001-cp1-astra.md)).
Every number was right. Six blocking defects and four non-blocking ones:

| | What was wrong | Fix | Commit |
| --- | --- | --- | --- |
| K1 | Pads were not validated as usable: coincident, overlapping, disc outside the gate, out of order all passed | Pads validated as deployed; `launch_pad_radius` in `MatchParams`, shared with deployment | 9453263 |
| K2 | Duplicate gate numbers skipped check 3; no minimum gate count | Duplicate gate and obstacle numbers refused; at least two gates; pairs by entry | 9453263 |
| K3 | Malformed fields could panic or spin (empty pad list, zero-area gate, infinite size, bad movement parameters) | `Rules::check`, well-formedness first, checks skipped when it fails, `earliest_impacts` returns `Result`, guarded grid and pad layout | 20060b5, 9453263 |
| K4 | `ConvexPolygon::new` accepted a five-point star and a doubled triangle | Every other vertex strictly inside every edge; non-finite refused | 20060b5 |
| K5 | Recharge summed in part-list order: 3.9000000000000004 or 3.9 | Additive statistics in canonical (component id) order | 03a8ef6 |
| K6 | Collinear segment contact depended on segment direction | Inclusive coordinate bounds, no projection | 20060b5 |
| K7 | Route search conservative; one endpoint node | Four nodes around the centre; `RouteNotCertified`; exact and offset corridor tests | 9453263 |
| K8 | Scatter fraction was a module constant; tolerance undocumented; check 3 tested on ref-4 only | Scatter in the catalogue; `IMPACT_TRAVEL_TOLERANCE` documented; each input varied alone | 9453263 |
| K9 | Tests a wrong implementation could pass | Every row the review listed now has a test | 9453263, 1 in 03a8ef6 |
| K10 | Shuffle test too narrow; duplicate catalogue rows unchecked | Multi-violation shuffle over gate and obstacle order; `Catalogue::duplicate_ids` | 9453263 |

K4, K5 and K6 were written as failing tests and seen to fail before the fix.
K1 to K3 and K7 to K10 were written together with the validity rewrite: the
new tests use violation kinds the old code did not have, so they could not
be run against it.

The council's rulings on A1 to A5 (Claude and Astra agree; Ken has not
ruled) are applied word for word, marked [council]: ruleset draft v7 §3.1
(A1) and reference configuration ref-5 §9.1 (A2 to A5). `RULES_VERSION` is
`draft-7`, `CONFIG_VERSION` is `ref-5`, and the `ref4()` constructors are
renamed `ref5()`; ref-5 changes no number, so every figure the tests cite
is unchanged. The "ruleset gap" constants are gone: `MIN_ROSTER_UNITS = 1`,
overlap is positive area, `Inward` cites ref-5. A6 needed nothing.

The pad tests now assert all 72 pads (earlier they checked representative
positions only).

## Checkpoint 2

### 5523 movement, collision and energy

`movement.rs`. `plan` is ref-5 §5 steps 1 to 3 for one unit;
`resolve_movement` is step 4 for all units together, and leaves each body's
velocity for step 5. Collisions follow §5's second half literally: advance
to the earliest contact, stop every unit in every contact at that moment
together, recompute for the rest of the tick. Each round stops at least one
unit, so the loop ends. A contact counts only when the relative motion
closes the gap, so touching units can separate, slide past each other, and
drive along a wall. `halt` is the state hook stun and disable will call.
Recharge is a capped add; where it sits in the tick is 5525's job.

Tests cover each step, energy charged for distance actually travelled (half
a tick's charge when a wall stops the unit halfway), the edge, circles,
triangles met at a vertex, closed pads, sliding, head-on units that stop and
then reverse apart, a rear-end contact (both stop: "stops every unit taking
part in that contact"), a 24-scout jam with no overlap, a fast design
slowing to its sustainable speed `recharge ÷ energy per metre`, and a
five-unit scene with body, obstacle and pad stops run in four orders with
bit-identical results.

Two numerical conventions of this build, named constants and not rules:
`CONTACT_EPSILON` (1e-9 m, how close counts as touching) and
`TANGENT_EPSILON` (1e-12 m/tick). The second was found by a failing test: a
unit driving up a wall at heading π/2 has an x-component of 6e-17, which is
"into the wall", so without it no unit could slide along anything but an
axis it happened to hit exactly. `TIME_EPSILON` (1e-12 tick) groups
contacts that are simultaneous in exact arithmetic.

### 5522 deployment, launch pads and protection

`deployment.rs`. `Schedule` gives unit `k` pad `k` on tick `2k`;
`closed_pads(t)` is every pad whose unit appears after tick `t`, so step 1
of the deployment tick opens the pad and the unit appears together, and
unused pads are never closed. Closed pads go into movement's
`Surroundings` as discs of `params.launch_pad_radius`, separate from the
static obstacles. `spawn` puts a unit on its pad stationary, heading
inward, with full energy. `Protection` is a flag: `start_of_tick` ends it
at `D + 60`, `after_movement` ends it when the centre is outside the
(closed) gate rectangle, and nothing turns it back on.

Tests: the schedule (24 units, last on tick 46, a 25-unit roster refused);
pads closing and opening; the spawn state at every gate; ref-5 §2.1's claim
that every inward path clears every still-closed pad by 6 m for an L
chassis, checked geometrically for all 72 Crossroads pads; the same played
out with 24 Heavies per gate driving inward at full speed and never stopped
by a pad; protection lapsing on tick `D + 60`, on leaving the gate (an edge
point still counts as inside), never regained, and lost well before tick
60 by a Trooper driving out.

No rule needed guessing in 5522. Vision and beam blocking by closed pads
and the protected flag in observations belong to 5524 and sprint 002.

### Checkpoint 2 ambiguities

None had to be guessed. One literal reading is flagged for the council:

- **O1, ref-5 §5:** `The engine advances to the earliest contact in the
  tick, stops every unit taking part in that contact where it is with speed
  zero.` Built literally: in a rear-end contact the slower front unit stops
  too (`a_rear_end_contact_stops_both_units`), so a friend can halt a unit
  by driving into its back. The narrowest alternative is to stop only units
  whose own motion closes the gap.

Checkpoint 2 handoff: korg:5532.

### Checkpoint 2 review and fixes

Reviewed by the overseer (handoff korg:5533) and Astra
([reviews/sprint-001-cp2-astra.md](planning/reference-config/reviews/sprint-001-cp2-astra.md)).
Deployment passed. Three blocking movement defects, five non-blocking, and
the council ruled on O1.

The six new tests for M1 to M3 and O1 were run against e28176d before the
fix and all six failed for the stated reason: the scout stopped at the
pads (`[Pad(0)]`), the body graze and polygon-corner graze stopped
(`[Body(1)]`, `[Obstacle(0)]`), A kept speed 1 with no edge stop after the
B-C collision, only `Body(1)` was reported for the B/C tie, and the front
unit in the rear-end case stopped (`[Body(0)]`).

| | What was wrong | Fix | Commit |
| --- | --- | --- | --- |
| M1 | A perfect graze stopped a unit | A contact needs the relative path to go deeper than `CONTACT_EPSILON` inside the touching distance and to close faster than `TANGENT_EPSILON` | 6f03ab3 |
| M2 | An end-of-tick contact was dropped after an unrelated collision | Contacts kept to `1 + TIME_EPSILON`, stop times clamped, positions from the tick start | 6f03ab3 |
| M3 | `stopped_by` picked the lowest index in a tie | `stopped_by` is the full canonical set | 6f03ab3 |
| O1 | Rear-end contact stopped the front unit (literal ref-5) | Ruled [council]: only a unit moving toward the other stops; ref-6 §5 | 6f03ab3, 2ed956d |
| M4 | Finite inputs could still make the validator spin | Closed-form step count, saturating ticks, derived-figure checks, bounded cell grids | dfafa27 |
| M5 | Orientation rounding depended on endpoint order | Canonical endpoint order | bd0a624 |
| M6 | NaN commands could corrupt state | Non-finite commands become zero speed and turn, `command_fault` set | 6f03ab3 |
| M7 | No genuine collision chains | Four chains in every body order, each with a bystander | 6f03ab3 |
| M8 | Weak positive tests | Strengthened as Astra listed | 6f03ab3 |

The depth criterion in M1 was found by a failing test: a closing-speed
test alone cannot tell rounding from a real crossing, because a
discriminant that is zero in exact arithmetic can come out about 1e-14
positive, and the closing speed at entry is `sqrt(disc) / r`, about 1e-8.
`CONTACT_EPSILON` is now the single tolerance for "touching", both for
discs that already touch and for paths that would cross.

The M6 response (zero speed, zero turn, a recorded controller fault) is an
engine safety convention, not a rule, and is for the council to confirm.

A closed pad behind a deployed unit cannot be reached before it opens: on
Crossroads the column behind opens 8 ticks later and no legal unit
reverses 6 m from rest that fast. So the "intentional collision with a
closed pad" test places a Trooper outside the gate beside the last pad.

The checkpoint 1 residue from Astra's Part 1 table is done (bd0a624): K1
non-adjacent overlap, K2 entry pairing under duplicate numbers, K7 blocked
floor node, K8 reach 628, K9 sensor count and full emitter records, K10
separate reversals.
## Checkpoint 3

### 5524 sensing, obstacle discovery by block and the team picture

`sensing.rs`. Each sensor is tested alone (range, arc, line of sight). A
sight line is blocked by static obstacles, closed launch pads and the
footprints of active unprotected or stunned units, other than the
observer and the observed unit. Obstacles are cut once per field into
blocks on the 40 m grid (`FieldBlocks`); a block is discovered when a point
of the obstacle's real boundary inside its closed square is sensed, so
grid edges never discover anything, and a point on a shared grid line
reveals both blocks. Enemy gates and closed pads are found the same way on
their boundaries; because the visible region is star-shaped about the
observer, a sensed point anywhere in a region implies a sensed point on its
boundary.

Exactness without sampling: along one boundary piece, visibility can only
change where the piece meets the range circle, an arc edge, a sight line
through an occluder's vertex or tangent, or an occluder's boundary. The
code tests those parameters and the midpoints between them. A test finds a
block visible only through a 0.2 m gap between two units.

The team picture holds contacts (team-local `ContactId`, last
observation: position, velocity, size, team, state with the protected
flag, tick), discovered obstacles (team-local `ObstacleId` and the clipped
block geometry), discovered enemy gates (rectangle, team) and observed
pads (last seen closed, first seen open). New identities are numbered by
what the team itself sees: contacts by observed position, obstacles by
first discovered cell, so they depend on neither unit order nor engine
identity. The public view carries no engine-wide identifier.

Tests: obstacle 1's 20 blocks (the bottom row at y = 520 has zero area and
is not a block); a unit west of it discovers exactly the four west-face
blocks with one obstacle identity; S2 does not lend range to proximity;
inclusive range and arc boundaries; footprints and closed pads block,
protected units do not, an opened pad is seen open; a grazing sight line
is not blocked and one 0.1 m deeper is; a circle discovered a block at a
time; enemy gates only; protected, stunned and disabled units do not
sense; contacts keep their identity and go stale; and the picture is
identical across four unit orders over three ticks.

Numerical conventions (not rules): `SIGHT_EPSILON` (1e-9 m, how far a
sight line must pass into an occluder to be blocked) and
`BOUNDARY_EPSILON` (1e-9, on range and arc tests at critical points).

Ambiguities, built to the narrowest reading:

- **S1, ref-6 §4.4:** "The open sight segment to that point must cross no
  vision-blocking footprint or obstacle". Read as passing through the
  interior: a sight line that only touches an occluder is not blocked,
  matching tangential contact in movement.
- **S2, ref-6 §2.1:** "Seeing the pad open or its location subsequently
  clear establishes that the obstacle is gone." Read as: a pad in the
  picture is marked open on the first tick a sensing unit passes the same
  test on its disc that would have observed it closed.
- **S3, ruleset §6.1:** "observed launch pads". The picture records every
  closed pad a unit senses, its own team's included (a team knows its own
  schedule anyway, and friendly units can see them after leaving
  protection, ref-6 §2.1).
### 5525 the tick, the controller interface, headless run and replay

`segment.rs` plays a segment tick by tick (ruleset §10.1):

1. Deploy, lapse protection, recharge.
2. Build one snapshot of every team's post-deployment state, then sense
   for every team from it.
3. Run every active unit's controller on that snapshot.
4. Resolve all movement together, then lapse protection for units that
   left their gate.
5. and 6. Empty (weapons).
7. End after the last tick.

`Segment::new` runs `Rules::check` before it builds any unit, as korg:5533
asked.

- **Controller interface.** A team supplies a `TeamProgram`, which makes one
  `Controller` per unit as the unit deploys. A controller's `View` holds:
  - its own unit: position, heading, speed, velocity, energy, protection,
    pad;
  - its built design;
  - the team's roster, with each unit's last report (waiting, or active
    with position, heading, velocity and protection);
  - the team picture;
  - the field's bounds and its own gate.

  It returns a `MoveCommand`. Nothing in the view carries an engine
  identity, and `TeamPicture`'s `Debug` output now prints only what its
  accessors expose, so a controller cannot even print one.
- **Fairness.** Teams are identified by gate and units by team and roster
  position. The snapshot and the movement inputs are sorted canonically.
  `Segment::permute_units` reorders the engine's units: it is a test hook
  that must change nothing.
- **Seeds.** `segment_seed` hashes the competition seed, the field name and
  the gate assignment (sorted by gate). `derive_seed` derives an event's seed
  from a seed and a stable event identity, ready for weapons. Both use FNV-1a
  with a SplitMix64 finish, which gives the same answer on every build and
  machine. Nothing is drawn at random yet.
- **State hash.** `Segment::state_hash` covers:
  - the tick and the seed;
  - every unit, bit for bit: position, heading, speed, energy, protection,
    faults;
  - every team picture: contacts, obstacle blocks, gates, pads.
- **`krobots-run`.** It is a library plus a binary.
  - `Wanderer` is a drive-and-look test team, not a real one: each unit
    patrols waypoints, heads for an enemy gate once one is found, and backs
    out when stuck.
  - The binary prints what ruleset §10.3 says a result records: build hash
    (from `build.rs`, `-dirty` for uncommitted tracked changes), rules and
    configuration versions, field, competition and segment seeds, rosters,
    and program names and versions. It also prints each team's picture
    counts, controller faults and the final-state hash.
  - One 6000-tick segment, Balanced against Scout net, takes about a second.

Tests:

- In `segment.rs`:
  - broken rules are refused before anything is built;
  - bad gate assignments are refused;
  - every team observes the complete post-deployment snapshot, in both
    team orders;
  - protected units do not look until tick 60;
  - leaving the gate ends protection, and NaN commands count as faults;
  - seeds depend on the assignment, not its listing order;
  - the picture's debug view shows no engine identity.
- In `crates/krobots-run/tests/replay.rs`, a whole segment is played three
  times: twice as given, and once with the teams reversed and the units
  reordered before every tick. All three give the same final-state hash,
  units and team summaries, and every unit deploys.

Planted-fault check:

- I removed the contact-id tie-break in `sense`. The sensing-level test
  `the_team_picture_does_not_depend_on_unit_order` failed.
- The end-to-end replay test still passed, both with that one change and
  with the segment's snapshot sort removed as well. In this segment, new
  contacts almost never appear two on the same tick, so the full-segment
  test does not exercise that tie.
- So the order-independence of contact ids rests on the sensing test, not
  on the replay test.

Ambiguities, built to the narrowest reading:

- **T1, ruleset §10.1 step 7:** "Record observations for the next tick and
  test for segment end." Step 2 already says "Build observations from the
  resulting state". Read as one sensing pass per tick, in step 2, on the
  post-deployment state. Step 7 only ends the segment. The other reading,
  a second pass on the post-movement state delivered next tick, would
  change what a controller sees.
- **T2, ruleset §6.2:** "A team always knows its own roster, deployment
  state and each unit's last reported status." What an active unit's status
  holds is not listed. Built as position, heading, velocity and protection.
  A friendly unit's energy is not in it; a unit's own energy is.
- **T3, ruleset §6.2 / ref-6 §6:** what a team knows of the field before
  sensing is not stated. Built as the field's width and height and the
  team's own gate rectangle, with no obstacles and no other gates. The
  field's name is not given to controllers.
- **T4, ref-6 §6:** "Controllers and coaches are deterministic and
  isolated." A Rust `TeamProgram` could share state between its
  controllers through `Rc<RefCell<…>>`, and the engine cannot see it. In
  pre-league this is a rule for the people writing teams, not something
  the engine enforces. The `krobots-teams` crate boundary is where it
  starts to bite.

### Checkpoint 3 review and fixes

Astra's pre-ship review
([sprint-001-cp3-astra.md](planning/reference-config/reviews/sprint-001-cp3-astra.md))
kept the tick sequencing, the shared snapshot, deployment and replay, and
found nine blocking faults (N1 to N9) and four non-blocking ones (N10 to
N13). The overseer's reply is korg:5536. Each blocking fault was shown
failing before its fix.

| Item | Fix | Test | Red before the fix |
| --- | --- | --- | --- |
| N1 | Each body-pair contact carries both units' signed normal approach components, computed once; their sum decides the contact and the same values choose who stops. Every solver round must stop someone (assert). | `movement::cp3_tests::n1_a_barely_closing_contact_cannot_loop_the_solver` (both orders, no overlap, 5 s timeout) | Timed out: the solver looped for ever on Astra's pair. |
| N2 | Contacts with fixed geometry are computed once from the original trajectory in absolute time; a contact just past the tick's end is kept when it lies within `CONTACT_EPSILON` in space. | `n2_a_slow_end_of_tick_stop_survives_an_unrelated_collision` | `stopped_by: []` instead of `[Edge]` at 1/64 m/tick. |
| N3 | Controllers get `Picture`, a plain record. `TeamPicture`, `sense`, `World`, `SeenUnit`, `UnitUid`, `TeamId` are crate-private. | `compile_fail` doc tests in `segment.rs`; the probe test was deleted with the API it used | An outside probe recognised 23 engine identities through the public `sense`. |
| N4 | A circular block publishes arc points (from, mid, to) and grid chords clipped to the disc, never the circle. | `n4_a_circle_block_does_not_publish_its_parent_circle`, `a_circle_is_discovered_a_block_at_a_time` | Debug of the published block printed `centre` and `radius`. |
| N5 | Engine team id is the gate number; storage index is separate; a controller sees a `TeamLabel` local to its team (0 is itself, enemies numbered in discovery order). Summaries sort by gate. | `replay.rs` (gate array reversed, obstacle array reversed, whole pictures and controller states compared); `gate_and_obstacle_order_do_not_change_the_picture`; `team_labels_are_local_to_the_observer` | With the gate array reversed, team summaries came back in the other order. |
| N6 | Segment/circle critical points by projection and closest distance; a tangent within `BOUNDARY_EPSILON` is one event; critical parameters are clamped, not dropped. Same for circle/circle and line/arc. | `n6_a_boundary_point_exactly_at_range_is_seen` | From (580, 450.2) the point (620, 450.2) at exactly 40 m was missed. |
| N7 | `Segment::new` runs `check_field` after `Rules::check`; synthetic scenes use the test-only `new_unvalidated`. | `n7_an_invalid_field_is_refused_at_setup` | Crossroads with a duplicate obstacle number was accepted. |
| N8 | `state_hash` covers the whole canonical state: units (incl. radius, velocity, protection expiry), each team's full picture with identity maps, counters and lengths, each team's entrant and roster size, and each controller's declared `replay_state`. The field, rules and roster designs are inputs, not state: they are fixed for the segment and not hashed (the seed carries the field's name); waiting units and closed pads follow from them and the tick. | `n8_the_hash_covers_controller_state`; `n8_the_picture_hash_sees_geometry_extents_and_associations` (vertex, gate far corner, identity swap) | Two programs with different controller state hashed alike. |
| N9 | `krobots_run::report` prints `compute: unmetered`. | `results_are_labelled_unmetered` (in process and through the binary) | The line was absent. |
| N10 | A new obstacle identity is ordered by all its newly observed geometry (blocks in cell order, every coordinate). | `gate_and_obstacle_order_do_not_change_the_picture` | Not run red separately. |
| N11 | `TeamEntry.entrant`; the segment seed hashes (gate, entrant) pairs; duplicate entrants are refused. | `seeds_depend_on_the_assignment_not_its_listing_order` (gate exchange), `a_different_seed_or_gate_exchange_changes_the_segment_seed` | Not run red separately (the field did not exist). |
| N12 | A unit inside an enemy gate discovers it; a unit inside a former pad disc sees it open. | `n12_a_unit_inside_an_enemy_gate_discovers_it` | Gates 0, want 1. |
| N13 | Long-sensor targets tested one at a time; narrow gap walled at both ends with a closed-gap control; exact circle cell set and geometry; own and unused gates in plain view excluded; contact reacquisition; snapshot test with moving recording controllers; a two-enemies-at-once fixture (spatial order opposite to engine order, both team orders, four unit permutations). | the tests named | Planted fault: removing the contact tie-break in `sense` now fails `two_enemies_seen_at_once_are_numbered_by_position` as well as the sensing test. |
| K7 residue | Gate 1 centred at (120.4, 450.4), where rounding and flooring both pick the blocked node. | `validity` K7 test | — |

Also from the council rulings, in code: a friendly unit's report now
carries its energy and pad (T2); the arena tells a controller its gate's
inward heading and the number of teams (T3); the validator refuses
overlapping obstacles (`ObstaclesOverlap`, ref-7 §9.1).

The council rulings went into the documents word for word as ruleset draft
v8 (S3, T1, T2, T3, §10.2) and ref-7 (S1, S2, T4, M6, §9.1 overlap), each
marked `[council]`. No sentence that was replaced carried `[Ken]` or
`[agreed]`. One borderline case: S2 replaces a sentence in a ref §2.1
sub-bullet. Its parent bullet reads "[Ken] … [council for the detail]", and
the sub-bullets are that detail, so it was replaced in place. T2 leaves the
stunned-unit rule in ruleset §7 ([Ken]) untouched; §6.2's new bullet
restates it unchanged.

New ambiguities, built to the narrowest reading:

- **Enemy team labels (N5).** What a controller calls an enemy team is not
  in the rules. Built as: 0 is its own team; enemy teams are numbered 1, 2…
  in the order the team first saw them, ties on the same tick broken by the
  smallest position seen. It reveals nothing a team does not already know.
- **Controller state in the hash (N8).** A controller declares its state
  through `Controller::replay_state` (default empty). The hash is engine
  state plus whatever the controller declares; an undeclared field is not
  covered. Team authors must declare everything they keep (T4 makes them
  responsible).
- **Arc points (N4).** A circular block is published as three points per
  arc piece plus grid chords. Whether a team may be given the arc's exact
  curvature (it can compute it from three points) is the same fact S1/§4.4
  already allows a team to infer.

Follow-ups for sprint 002 (from Astra, not code here):

- `segment.rs` around the unit loop: every deployed unit is treated as
  active unconditionally; stunned and disabled states arrive with weapons.
- `segment.rs` around the controller loop: every active unit's controller
  runs unconditionally; stunned units must not run.
- T2's current IP and the stunned and disabled report forms.
- The coach interface needs the team's actual roster designs (T2 note).

### Checkpoint 4: confirmation review

Astra confirmed N1 to N13 and the documents, including S2 replaced in place
([sprint-001-cp4-astra.md](planning/reference-config/reviews/sprint-001-cp4-astra.md);
overseer korg:5542). Two blocking faults came from the identity refactor.
Each test below was run against the unfixed code first and failed.

| Item | Fix | Test | Red before the fix |
| --- | --- | --- | --- |
| P1 | `UnitUid` is a `u64`: gate number high 32 bits, roster index low 32. | `p1_large_gate_numbers_build_and_deploy` (gates 65536 and `u32::MAX`, both array orders) | Panicked in `unit_uid` ("gate numbers are small"). |
| P2 | Enemy labels order by `(x, y, kind)`, a unit centre before a gate corner, both for each team's least key and for the sort. | `p2_an_exact_discovery_tie_does_not_reveal_hidden_team_order` (Astra's fixture, hidden team numbers exchanged) | The two pictures differed: the labels followed the hidden numbers. |
| P3 | The N11 integration test uses two copies of Balanced with distinct entrants. | `a_different_seed_or_gate_exchange_changes_the_segment_seed` | Planted fault (seed ignores entrants): equal seeds. Restored. |
| P4 | A whole circle is published as two semicircles. | `p4_a_whole_circle_is_published_as_two_semicircles` (centre (100, 100), radius 10) | One arc, from = to. |

The enemy-label ambiguity from checkpoint 3 is now a ruling: Astra's
paragraph is in ruleset §6.1, draft v8, `[council]`. The replay-state
contract is in the `Controller` trait's documentation. ref-7 §14's M6
line now says "target speed zero".
