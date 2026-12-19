# 002 — Combat: unit life cycle, beams and lobs

korg proposal 5554. Work items 5548 to 5551. Branch
`002-combat-life-cycle-beams-lobs`. Overseen sprint: Claude oversees and
Astra reviews at three checkpoints (opening brief, handoff korg:5556); Opus
implements as a background subagent on cleo.

Spec: [ruleset draft v9](planning/ruleset/ruleset.md) and
[reference configuration ref-8](planning/reference-config/reference-config.md).
Astra's pre-build clarifications R1 to R8
([ken-rulings-confirm-astra.md](planning/reference-config/reviews/ken-rulings-confirm-astra.md))
are already in both documents and in the work items.

## Goal

The simulator catches up to ref-8 and draft v9, then learns what a hit does
(integrity, stun, grace, reboot, disable) and the two weapons (beams, lobs).
No firing reveals, hit reports or scoring: those are sprint 003.

## Premise check (start of sprint)

- 5548, ref-8 catch-up: premise holds. `CONFIG_VERSION` was `ref-7`,
  `RULES_VERSION` `draft-8`, the constructors were still `ref6()`, check 1
  used `largest_radius()` (12 m) and no survey existed.
- 5549, life cycle: premise holds. `segment.rs` built every deployed unit's
  `SeenUnit` as `UnitState::Active` and ran every controller, exactly the
  two sprint 001 placeholders the proposal names.
- 5550, beams: premise holds. Step 5 was an empty comment, `MoveCommand`
  carried no firing requests, and `UnitSpec::emitters` already kept the
  declared order the numbering needs.
- 5551, lobs: not checked yet; it comes after checkpoint 2.

## Log

### Checkpoint 1: 5548, then 5549

#### 5548 — catch up to ref-8

- **Versions.** `CONFIG_VERSION` is `ref-8`, `RULES_VERSION` `draft-9`, and
  every `ref6()` constructor is `ref8()`, so the name stops lying. Test names
  that cite a ref-6 table (`chassis_rows_match_ref6_3` and the like) keep
  their names: the tables they check have not changed since ref-6.
- **Reachability margin** (ref-8 §9.1 check 1 [Ken]). The margin is one
  named value in the rules data, `MatchParams::reachability_margin_percent`
  (10), and `Rules::reachability_radius()` is `largest radius × 110 ÷ 100`.
  It is held as an integer percentage because `12 × 1.10` is an ulp above
  13.2 in binary, which would have made the radius itself fail an exact
  comparison. `check_field` passes this radius to check 1 for both the
  gate-to-gate search and every pad's swept path; the 12 m launch-pad
  radius, movement, weapon geometry and check 3 do not use it.
  - Tests: a 26 m corridor (and a 26 m gap between two discs) refused and a
    26.4 m one certified, both centred on a grid row; the offset-corridor
    K7 pair redone at the new width; the radius follows the largest chassis
    and the margin; Crossroads passes at 13.2 m.
  - `ROUTE_TOLERANCE` (1e-9 m), a numerical convention, not a rule: 13.2 is
    not a binary fraction, so a corridor exactly 26.4 m wide measured
    13.199999999999989 m to each wall and failed. Check 1 allows tangential
    contact; the tolerance keeps rounding from forbidding it. With the
    tolerance set to zero, three of the new tests fail (seen).
- **Starting survey** (ruleset v9 §2, ref-8 §2.2). `sensing::survey` is one
  observation by a notional 360° sensor at the gate area's centre with the
  survey radius (`MatchParams::survey_radius`, 200 m). Its only occluders
  and its only targets are the static obstacles' blocks, by the ordinary
  block rule (the same `Eye::sees_piece` machinery). It enters the picture
  through `record_blocks`, the identity store ordinary sensing now shares,
  so later sightings of a surveyed obstacle keep its identity and add
  blocks. `Segment::new` runs it for every team before tick 0.
  - Tests: Crossroads gates 1, 2 and 3 learn exactly Astra's cells (circle
    8: (5,7), (5,8), (6,8); circle 9: (28,14), (29,14), (29,15); the wall:
    (14,4) to (17,4) and (17,5), the last by tangential sight); gate 1's own
    closed pads, which stand on its sight line to circle 8, would hide
    blocks from an ordinary sensor and hide nothing from the survey; the
    result does not depend on the obstacle or gate arrays, the roster or the
    opponent's gate; a survey can find nothing, and its range is inclusive;
    later sensing extends a surveyed obstacle under the same identity; the
    first controller call on tick 0 already has the blocks; the survey is in
    the state hash.
- **Contact identity** (ruleset v9 §6.1 [Ken]). Already true of the build;
  now a test that quotes the rule: one unit sees an enemy, loses it for three
  ticks, another unit of the team sees it elsewhere and updates the same
  contact, then both see it at once and there is still one.

#### 5549 — the unit life cycle

`life.rs` is the state machine: `Vitals` (life state, IP, reboots left),
`start_of_tick` (step 1, a due reboot) and `apply_hits` (step 6, all of one
tick's hits on one unit together). The segment drives it:

- **Step 1** completes due reboots (one reboot consumed, `max(1, ceil(full
  IP ÷ 2))`, speed zero, heading, position, energy and controller kept, no
  protection), then lapses protection and recharges.
- **Step 2** observes each unit in its life state. `UnitState` already said
  stunned units block sight and disabled ones do not, and neither senses.
- **Step 3** runs only active units' controllers. A friendly report is
  `Active` with current IP, `Stunned { returns_on }`, or
  `Disabled { since }` (ruleset §6.2 [agreed]). A unit's own view carries
  its IP.
- **Step 4** moves active and stunned units together. A stunned unit has
  no command, so it stands still and blocks. Disabled markers are not
  bodies: they block nothing and do not move.
- **Step 6** applies hits against the state at the start of the combat
  phase. On a stun or disable the body is halted (ref-8 §5). Every change
  is recorded as a `LifeEvent` (tick, gate, roster position, change, valid
  hits), in the state hash, for scoring in sprint 003.
- Until weapons exist, hits come from `Segment::script_hits`: `ScriptedHit`
  (tick, gate, roster position, power), kept in canonical order and in the
  state hash. `krobots-run --scripted-hits` plays `demo_hits()`, a fixed
  life-cycle script for Balanced against Scout net.

Tests (`life.rs`, each quoting ruleset §4 or ref-8): a hit removes IP equal
to its power; 0 IP with a reboot stuns; excess hits in the stunning tick
cannot finish; 0 IP with no reboot goes straight to disabled; the grace
table for a stun on tick 100 (160, 249, 250; with R2 136, 189, 190), with
the tick before each boundary; grace hits change nothing and restart no
timer; simultaneous finishing hits are all valid; reboot IP for 1, 6 and 9
IP units; two R1 give three reboots; a protected unit cannot be tagged;
observations do not depend on IP or timers.

Tests (`segment.rs`): a unit stunned on tick 5, hit in grace on 30,
rebooted on 155 and disabled from active on 156, checking speed, position,
heading, energy, IP, reboots, protection, when its controller ran (ticks
0–5, 155, 156, its private count carried across the reboot), its
teammate's reports tick by tick, the enemy's observation and the event
log; a stunned unit stops an enemy driving at it, is finished on tick 65
(the first after grace), and is then driven through; a protected unit
cannot be tagged; the life state and pending scripted hits are in the
hash; a scripted two-team segment gives the same units, events, pictures
and hash in both team orders, under unit permutations every tick, and with
the script listed in reverse.

`krobots-run/tests/replay.rs` plays `demo_hits()` on a whole Crossroads
segment and compares the result with itself, with teams reversed and units
reordered every tick, with the gate and obstacle arrays reversed, and with
the script reversed.

Planted faults, each run against the finished code and seen to fail:

- letting stunned and disabled units' controllers run (sprint 001's
  placeholder): `a_unit_is_stunned_reboots_and_is_disabled_in_a_segment`
  fails;
- making disabled markers bodies again:
  `a_stunned_unit_blocks_and_a_disabled_marker_does_not` fails;
- removing the R8 tie-break (contacts and team labels):
  `coincident_markers_are_numbered_without_engine_order` and
  `coincident_markers_of_new_teams_get_labels_without_hidden_order` fail.

**Coincident markers (R8, ruleset v9 §6.1 [council]).** New contacts are
ordered by position, then observable state, chassis size and team label,
and new team labels by their least observed key with state and size added.
The last resort is `tiebreak(salt, hidden identity)`: a hash keyed by a
per-team salt derived from the segment seed. It is reproducible, local to
the observing team and independent of collection order. The rank is private
to the observing team's picture; controllers receive only the resulting
local identities, and the ordering does not follow the numerical order of
engine identities or the order of the input collections (wording from
Astra's review, A8). Before this, an exact tie fell back to the engine's
unit order.

### Readings taken at checkpoint 1

Not ambiguities as far as I can tell; stated so a reviewer can check them.

- **Disabled units recharge.** Step 1 says "recharge energy" without
  qualification, and §4 says a stunned unit keeps recharging. A disabled
  unit's energy is never reported or used, so this changes nothing
  observable.
- **A stunned unit hides a disabled marker under it.** The sight line to the
  marker's centre passes through the stunned unit's footprint, which blocks
  vision (§4 [council]). Found while writing the R8 test, which uses a
  protected unit instead.
- **The survey's tick.** Discovered blocks carry no tick in this build
  (Astra, Q5: no controller-visible timestamp is needed), so "observation
  tick 0" has nothing further to record.
- **Scripted hits are an engine input,** like a roster: a test and
  demonstration hook, not a rule. They are in the state hash because they
  persist between ticks.

### Questions for the council (checkpoint 1)

- **Q1. `ROUTE_TOLERANCE`.** Check 1 now treats a disc within 1e-9 m of its
  radius as clear, so that tangential contact survives rounding at 13.2 m.
  A numerical convention like `CONTACT_EPSILON` and `SIGHT_EPSILON`, for the
  council to confirm.
- **Q2. The R8 last resort.** The rule asks for "a reproducible,
  observing-team-local tie-break independent of collection order" and that
  "No underlying engine identity is disclosed." Built as a salted hash of
  the hidden identity: it discloses no identity and no order, but it is a
  function of the identity. Confirm that this meets the rule.

### Repaired in passing

- README's status said "Planning ... there is no simulation yet", stale
  since sprint 001 shipped; it now describes the simulator.

### Checkpoint 1 review and fixes

Checkpoint 1 was commit `7f56fab`, handoff korg:5557. The overseer's reply
is korg:5558. Astra's review is
[sprint-002-cp1-astra.md](planning/reference-config/reviews/sprint-002-cp1-astra.md),
and the brief Astra worked from is beside it. The verdict was **fix
first**. The life-cycle design was accepted. Q1, Q2 and all five readings
were accepted.

Each fix below came with a test. For every test, I ran it against the
unfixed code, or against the mutant Astra described, and watched it fail.

- **A1 (blocking): signed zero leaked a stationary unit's heading.**
  - Cause: movement rebuilt velocity as `from_heading(h) × speed`. At zero
    speed, the product keeps the sign of each heading component. A stunned
    enemy's observed velocity therefore went from `(+0,+0)` to, say,
    `(-0,+0)`.
  - Fix: a unit that ends a movement step at rest gets positive-zero speed
    and velocity. This also catches the `-0.0` speed that the energy
    cut-off produces in reverse.
  - Test `a_stationary_units_velocity_carries_no_heading` (segment): six
    headings. It checks the raw bits of every velocity an enemy controller
    saw while the unit was active and standing, just after the stun, deep
    in it, and after the disable. It also checks the unit's own summary.
  - Test `a_unit_at_rest_has_positive_zero_speed_and_velocity` (movement):
    six headings, idle, braking and empty in reverse.
  - Unfixed, both fail. Gate 2's unit faces π, and its first observation
    on tick 1 had x bits `0x8000000000000000`.
- **A3: the reboot energy test was too weak.** The old test asserted only
  `back.energy >= at_stun.energy`.
  - New test `a_stunned_unit_recharges_and_the_reboot_keeps_its_energy`
    uses Astra's depleted-unit fixture and asserts the exact values:
    - 10 at the stun;
    - 10.5 on S+1;
    - 84.5 on S+149;
    - 85 on the reboot;
    - 85 in the first controller call back.
  - The fixture needs P1, and the Trooper carries P2, so the unit is the
    reference Skirmisher.
  - It fails against both mutants. A reset to full on reboot gives 100
    where 85 was expected. No recharge while stunned gives 10 where 10.5
    was expected.
- **A4: simultaneous hits on one unit.**
  - New test `simultaneous_hits_on_one_unit_resolve_together_in_a_segment`
    uses this script:
    - 3, 3 and 1 on tick 5;
    - two grace hits on tick 30;
    - 1, 2 and 1 on tick 65;
    - a second unit stunned on 5, then hit with 2 and 1 on its reboot tick
      155.
  - It checks each event's valid-hit count, and that the reboot is logged
    before the disable on tick 155.
  - It runs with the script in both orders and the units permuted every
    tick.
  - It fails against a one-hit-at-a-time mutant: tick 65's disable shows 1
    valid hit instead of 3.
- **A5: the pad sweep at 13.2 m.** New test
  `check_1_sweeps_the_pads_at_the_margin_radius` uses Astra's fixture: gate
  1's west pads moved to x = 43, and a wall ending at x = 30.
  - At 12 m, `check_routes` is clean.
  - At ref-8, `check_field` reports exactly the four moved pads.
  - It fails against a mutant whose pad sweep uses 12 m.
- **A6: `--scripted-hits` with any rosters.**
  - Fix: the runner refuses any pairing other than Balanced at gate 1 and
    Scout net at gate 2, and says why. The code is
    `krobots_run::demo_hits_for` and `DEMO_ROSTERS`.
    `Segment::script_hits` still takes any script.
  - Test `the_scripted_demonstration_refuses_other_rosters` (replay.rs, run
    through the binary). Unfixed, the binary played the Beam batteries
    pairing and the test failed.
- **A7: life-cycle arithmetic could overflow.**
  - Fix:
    - `stun_grace` takes the percentage product in `u64`.
    - `Rules::check` refuses rules whose grace, or whose return or
      finishing tick after a stun on the segment's last tick, cannot be
      held as a tick. These are reported as `TooLarge("stun grace")` and
      `TooLarge("reboot return tick")`.
    - `Vitals` saturates its deadlines.
  - Test `stun_grace_does_not_overflow_for_long_reboots` covers Astra's
    case: 107,374,183 ticks at 40% gives 42,949,674. Unfixed, it overflows
    and panics.
  - Test `life_cycle_ticks_that_cannot_be_represented_are_refused`.
    Unfixed, the check returns nothing.
- **A8: the real salt derivation.**
  - New test `the_tie_break_salt_is_derived_per_segment_and_per_observer`,
    over 16 seeds. It checks that the salt is:
    - reproducible;
    - the same with the entries reversed, the field's arrays reversed, or
      both;
    - different for each observing team;
    - changed by a new seed or a new gate-to-entrant assignment.
  - Across the seeds, the derived salt ranks the same two hidden identities
    both ways.
  - It fails against a mutant that gives every team salt zero.
  - The overstated comment on `tiebreak` now uses Astra's wording. So does
    the same claim in this record.
- **Q1 ruling.** The council paragraph is now in reference configuration
  §9.1, check 1, word for word, after the "For V0, a field must demonstrate
  this connectivity" paragraph. Nothing else in that file changed.
  `ROUTE_TOLERANCE`'s doc comment now quotes it.

### Checkpoint 2: 5550, beams

The rules this builds:

- ruleset v9 §5.1 and §4;
- ref-8 §4.5 and §4.9;
- the overseer's two additions in korg:5558: A2, and cooldowns across a
  reboot.

- **Firing requests.** `Controller` gains `fire(&View) -> Vec<FireRequest>`.
  - It is called right after `command`, on the same tick and the same view.
    The two calls together are the unit's one command.
  - It has an empty default, so a controller without emitters is
    unchanged.
  - A `FireRequest` is an emitter number and an `Aim`. The aim is either a
    `Heading` (beam) or a `Point` (lob).
  - Requests are the only new thing a controller sends. Nothing new is
    shown to it.
- **Taking requests** (`take_requests`, ref-8 §4.9 [council]). Requests are
  taken in the controller's order.
  - These requests are refused with one controller fault each:
    - a nonexistent emitter;
    - a second request for an emitter already named;
    - the wrong kind of aim;
    - a non-finite aim.
  - The first request that names an existing emitter is the only one
    considered for that emitter, even when it is refused.
  - These refusals carry no fault: the firer is protected (checked after
    movement), the emitter is not ready, or the energy left cannot pay.
  - An accepted beam spends its energy and starts its cooldown
    immediately, so the next request sees what is left.
  - Per emitter, `Unit::ready_on` holds the first tick it is ready: a shot
    on `t` sets `t + C`. It is hashed and is never reset, so cooldowns run
    through a stun and survive a reboot.
  - Lob requests are refused without a fault until 5551 lands.
- **One snapshot** (ruleset §10.1 step 5). The snapshot holds the
  footprints of every unit that is neither disabled nor protected, at its
  position after movement. Every accepted beam is resolved against it. No
  shot sees another shot's effect. The hits are added up in step 6,
  together with that tick's scripted hits.
- **First contact** (`beam::first_contact`, ref-8 §4.5). The beam meets the
  first of:
  - a static obstacle (convex polygon or circle);
  - a closed launch pad (a 12 m disc);
  - the field edge;
  - a footprint.

  Tangents count, and so does a contact exactly at range.
  - Ties: an obstacle or the edge wins over a footprint. Between two
    footprints, the nearer centre wins. If the centres tie too, the result
    is `Tie`: no hit and no foul.
  - The result does not depend on any array's order.
- **Teammate.** No roll. A `Foul` records the teammate and whether it was
  stunned inside its grace (ruleset §5.1 v9: that is when the deduction is
  zero). Scoring is sprint 003.
- **Enemy.** The chance is `p = BeamAccuracy::chance(r, d, range, vt)`:
  - `r` is the target's footprint radius;
  - `d` is the distance to the contact;
  - `vt` is the target's speed across the beam after movement.

  The formula's constants live in the rules data (`Catalogue::beam_accuracy`)
  and are checked by `Rules::check`. The beam hits when `u < p`. Here
  `u = unit_draw(derive_seed(segment seed, [BEAM_ACCURACY_PURPOSE, tick,
  firing unit, emitter]))`, which depends on nothing but the event's
  identity. A miss ends the beam.
- **Records.** Both are hashed and engine-private; `View` reaches neither.
  - `Segment::shots()` is every beam fired. Each entry has the tick, firer,
    emitter, origin, heading and outcome. A hit or miss also records the
    distance, `p` and `u`.
  - `Segment::hits()` is the A2 per-hit record. It covers every weapon hit,
    valid or not and lethal or not. Each entry has the landing and launch
    ticks, the firing team and unit, the emitter, the launch position, the
    target, the power, validity, and the target's life state at the start
    of the combat phase. Scripted hits make no record.
- **The runner.**
  - The test team is now `Wanderer` v2. Each tick it asks every beam
    emitter to fire at the nearest enemy it sees within that beam's range.
  - `--scripted-hits` holds fire (`Match::hold_fire`), so the demonstration
    stays about the life cycle.
  - The result record gains a `beams:` line.
  - The whole-segment replay test now also compares life events, shots and
    hits under every shuffle. It requires both teams to fire and land valid
    hits.

Tests:

- `beam.rs`:
  - ray against circle, polygon and edge, tangents included;
  - contact at range and beyond;
  - obstacle, edge and pad precedence;
  - nearer centre, then tie, in both listing orders;
  - the **half-range table** from the catalogue's radii (63, 94.5, 39.4,
    15.8 and 8.6%), plus the 63% at half range for every beam;
  - the clamp;
  - crossing speed;
  - the draw interval.
- `segment/combat_tests.rs`, each quoting its rule:
  - one roll against the enemy met, with `p` and `u` checked exactly over
    seeds until both a hit and a miss have been seen. A hit takes 2 IP and
    leaves a nonlethal `HitRecord`.
  - a miss ends the beam: the enemy behind is never met.
  - a teammate is a foul without a roll: active, stunned in grace
    (`in_grace`), and after grace.
  - a stunned enemy blocks and is rolled against. A hit in grace is
    recorded invalid with the target `Stunned`. After grace, a hit
    disables it. The disabled marker is then ignored and the beam reaches
    the edge.
  - a protected unit neither fires (refused, no fault, nothing spent) nor
    blocks.
  - a closed pad stops a beam until its unit deploys, after which the unit
    is met 4 m (12 − 8) farther on.
  - each §4.9 request case: three faults on one tick, a NaN fault, not
    ready, too little energy, and `t + C`.
  - **cooldowns across a reboot** (korg:5558): the unit fires on 30 and is
    stunned in that tick's step 6, so the shot stands. It reboots on 40 and
    fires next on 60, not 40.
  - **draws depend only on event identity**: the same shot draws the same
    `u` alone and in a crowded tick with a faulty request before it.
  - **exchanges of fire** between two Trooper pairs give the same result in
    both team orders, with units permuted every tick and the gate array
    reversed. The result covers units, shots, hits, events and hash, and
    includes hits, misses, invalid hits, stuns on both sides, reboots and
    disables.
  - cooldowns and the logs are in the hash.

Planted faults. Each was run against the finished code, seen to fail, and
then restored:

| Planted fault | Tests that fail |
| --- | --- |
| The draw depends on the request's position and the number of earlier shots | draw identity; exchanges of fire |
| A teammate is rolled like an enemy | the foul test |
| A reboot resets cooldowns | the reboot cooldown test |
| Protected units block beams | the protected-unit test |
| A unit already hit this tick loses its shot (engine order) | draw identity; exchanges of fire |

### Readings taken at checkpoint 2

These are not ambiguities as far as I can tell. They are stated so a
reviewer can check them.

- **Fault checks come before protection.** A protected unit's malformed
  request still records a fault. §4.9 lists protection among the ordinary
  refusals, which apply to a well-formed request.
- **Any finite heading is accepted.** It is not wrapped or range-checked;
  §1 defines a heading's direction, not a range.
- **The edge and an obstacle at the same distance.** The outcome is
  reported as `Obstacle`. Either way there is no hit.
- **A protected teammate is no foul.** It is ignored (§4.5), so the beam
  goes on.
- **`in_grace`** is "stunned and the tick is before `S +
  ceil(0.4 D)`". This is the same test that makes a friendly lob's hit
  invalid.

### Questions for the council (checkpoint 2)

- **Q3. Does a controller see its own emitters' readiness?** Ruleset v8
  §6.2 [agreed] lists what an active unit reports: position, heading,
  velocity, IP, energy and the protection flag. Cooldowns are not in it,
  and a refused request is not reported. A controller can infer acceptance
  only from its energy. I built the literal reading: nothing new in
  `View`. A team that wants to fire efficiently has to track `t + C`
  itself and guess at refusals.

### Checkpoint 2 review and fixes

Checkpoint 2 was commit `0a7ea92`, handoff korg:5559. The overseer's reply
is korg:5560. Astra's review is
[sprint-002-cp2-astra.md](planning/reference-config/reviews/sprint-002-cp2-astra.md),
with its brief beside it. The verdict was **fix first**: B1 blocking, B2 to
B7 not. Q3 was ruled, and the five council paragraphs went into ruleset
§6.2 (two bullets after the v8 friendly-report bullet) and reference
configuration §4.5 (one paragraph) and §4.9 (two paragraphs), word for
word. Nothing else in either document changed.

Each fix, with the test that failed before it:

| Fix | Test | Failed before as |
| --- | --- | --- |
| **B1** `BEAM_EPSILON = 1e-9 m`: tangency on both sides of the radius with a zero half-chord; polygon clipping against unit-normalised edges, widened by the tolerance; an entry within it of maximum range is the range; ties grouped against the least contact distance, then the least centre distance; obstacle and edge precedence inside that group | `an_exact_tangent_tie_is_a_tie_in_every_direction_and_order` (Astra's touching pair, four directions, both orders, each alone) | `Unit` instead of `Tie` |
| | `a_contact_at_exactly_maximum_range_off_axis_counts` (`atan2(3, 4)`, M at (220, 202)) | `Nothing` |
| | `a_beam_along_a_polygon_edge_meets_it` (west on the top edge, east on the bottom) | `Nothing` |
| | `a_tangent_tie_is_no_hit_and_no_foul_whoever_the_pair_belong_to` (segment, friend and foe exchanged) | not a `Tie`, run against the checkpoint 2 `beam.rs` |
| | `separations_outside_the_tolerance_are_kept` (1 µm off a tangent; two footprints 1 µm apart) | passes on both: the guard against an over-wide tolerance |
| **B2** `holds_fire` in `WandererUnit::replay_state` | `the_firing_mode_is_declared_controller_state` | equal controller states |
| **B3** (code was right) | `emitters_fire_independently_in_request_order` (Astra's four rows, ready ticks, refused emitters still ready, a second emitter firing while the first cools) | planted: requests sorted by emitter; one shared cooldown |
| | `exchanging_two_emitters_requests_leaves_each_emitters_draw` | passes: guards the draw identity |
| **B4** | `every_piece_of_combat_state_is_in_the_hash` (a real hit; ready tick, fault count, pending result, shot draw, shot outcome, hit validity, launch position, starting life, lob in flight, lob log, each changed and restored) | planted: hit log not hashed; pending results not hashed |
| **B5** | `the_crossing_speed_is_the_targets_after_movement_and_excludes_the_shooters` | planted: shooter velocity subtracted |
| | `firing_follows_this_ticks_movement` (fires on the tick it leaves the gate; stopping inside stays refused; affordable before movement, not after) | planted: energy test relaxed by the movement cost |
| | `opponents_stun_each_other_on_the_same_tick_and_fire_on_return` (two valid records from `Active`, two stuns on tick 2, entries and storage reversed, both fire on reboot tick 152) | passes: guard |
| **B6** `Rules::check` refuses malformed beam and lob rows (`BadEmitter { id, field }`): power, range, energy, reveal radius, blast radius, `min ≤ max`, flight > 0, and a ready or landing tick past `u32::MAX` | `malformed_emitter_rows_are_refused` (NaN and negative energy, among others) | `[]` instead of `[BadEmitter { B1, "energy" }]` |
| **B7** fault counts are `u64` | `fault_counts_are_wide_and_count_every_bad_request` (500 bad requests in one tick) | did not compile |

**Q3, as ruled.** Ready ticks start at the deployment tick.
`FriendStatus::Active` gains `ready: Vec<u32>` (so `FriendStatus` and
`FriendlyReport` are no longer `Copy`). Each request is answered with
`FireResult::Fired` or `FireResult::Refused(Refusal)`, the first reason in
the ruled order; the first four record a fault. Results are held on the
unit, hashed, survive a stun, and are handed to its own controller once, in
`View::results`, on its next call. `FireResult` carries nothing about the
shot. Tests: `ready_ticks_start_at_deployment_and_are_in_the_friendly_report`,
`an_accepted_shot_moves_the_ready_tick_and_the_report_shows_it`,
`request_results_are_private_ordered_and_supplied_once`,
`refusal_reasons_take_the_ruled_precedence`,
`a_stun_keeps_pending_results_until_the_reboot`. Planted faults that fail
them: ready ticks from zero; results dropped across a stun; energy tested
before a lob's range.

### Checkpoint 3: 5551, lobs

`krobots-sim::lob` holds the geometry: the two scatter draws, each with its
own purpose (`LOB_RADIUS_PURPOSE`, `LOB_DIRECTION_PURPOSE`), the impact
formula with the catalogue's `lob_scatter_fraction`, and the blast test (to
unit centres, `≤` the radius). In the segment:

- A lob request is judged like any other, then against the field (its
  boundary included) and the emitter's range from the unit's centre after
  movement.
- An accepted lob spends its energy, starts its cooldown and goes into
  `in_flight` with its impact point already drawn (the draws depend only on
  the event identity, so drawing at launch or on landing is the same).
  `lobs()` logs every launch. Both are in the state hash.
- On its landing tick, in step 5, a lob tags every unit in the shared
  snapshot whose centre is within its blast: friend, foe and the shooter
  itself, whether or not the shooter is still up, with nothing screening
  it. Protected units and disabled markers are not in the snapshot;
  waiting units are not deployed. The records go to step 6 with the beams,
  where a hit in stun grace is invalid as for any other weapon.
- `HitRecord` gains `weapon` (`Beam` or `Lob`). Records are ordered by
  firing gate, roster, emitter, launch tick, target gate and target roster.
- The test team fires a lob at the nearest enemy it saw this tick that is
  at least 5 m inside the emitter's range limits. The runner reports
  launches, lobs in flight and lob hits.

Tests (in `lob.rs` and `segment/lob_tests.rs`, each quoting its rule):
WI 5551's three regression cases, plus an impact at (−15, 100) that stays
unclamped; the 12 m and 18 m scatter discs; the scatter is uniform over the
disc (40 000 draws: inner quarter, quadrants and mean within five standard
errors); distinct purposes; aim limits at 120 m and 400 m exactly, on the
field boundary and just off it; flight, impact and cooldown; one blast
tagging the shooter, an enemy and a stunned enemy in grace (invalid) but
not a protected teammate; a lob landing after its shooter is stunned and
ignoring a disabled marker; record order with two launches landing
together; a dodged lob; lobs in flight replaying identically under entry
and storage reversal; and in `krobots-run`, Mortar battery against Full
mixed replaying identically under every shuffle.

Planted faults, each seen to fail and then restored: blast reach that adds
the unit's radius; the impact clamped to the field; the shooter excluded
from its own blast; the record order without the launch tick; lobs from
stunned shooters dropped; one purpose for both scatter draws.

### Readings taken at checkpoint 3

- **Lob aim tests are exact.** The field is closed (boundary legal), and the
  range is `min ≤ d ≤ max` with no tolerance. The council's `1e-9 m` is for
  beam geometry only.
- **Blast membership is `distance ≤ radius`**, exact. WI 5551's "exactly
  20 m away is hit" fixes the inclusive side.
- **A protected unit in a blast gets no record** (it is not in the
  snapshot, as for beams), not an invalid one.
- **Scatter uses the formula literally**: `aim + ρ (cos φ, sin φ)` in field
  coordinates, not through §1's heading convention. Both are uniform.
- **A lob flight of 0 is refused by `Rules::check`.** A lob launched and
  landing in the same step 5 has no defined order.
- **A disabled unit's pending results are never delivered** and stay in its
  hashed state.

### Questions for the council (checkpoint 3)

- **Q4. Should lob aim tests share the beam tolerance?** A controller that
  computes an aim point exactly 120 m or 400 m away from its own reported
  position can be refused by rounding. I built the exact test. Extending
  `1e-9 m` to the range test (not the field test) would remove it.
- **Q5. A protected unit in a lob blast: no record, or an invalid one?**
  WI 5551 says protected units "take no valid hit"; ref-8 §4.5 says
  protected units are "ignored" by beams. I built "ignored". Sprint 003's
  scoring does not care; a log reader might.

### Checkpoint 3 results

Commit `07b8e9c`. `just check` is green: 252 simulator tests, 7 replay
tests, 4 doc tests; fmt and clippy clean.

Replay hashes, build `07b8e9ceb1ba`, seed 20261219:

| Run | Hash | What happened |
| --- | --- | --- |
| plain; `--shuffle 7`; `--reverse-gates --reverse-obstacles`; `--shuffle 31337 --reverse-gates` | `0xcb07cf9ce9145afe` | 344 beams, 82 beam hits (61 valid), 19 fouls; 23 lobs, 6 lob hits (5 valid); 46 life events; 0 faults |
| `--gate1 "Mortar battery" --gate2 "Full mixed"`, plain and `--shuffle 99 --reverse-gates --reverse-obstacles` | `0x9770b2b2a908f5c6` | 263 beams, 68 beam hits (47 valid), 12 fouls; 50 lobs, 10 lob hits (8 valid); 37 life events; 0 faults |
| `--scripted-hits`, plain and `--shuffle 31337 --reverse-gates` | `0xedc1d98c39b067e1` | fire held; 10 life events |

### Checkpoint 3 review and fixes

The overseer's reply is korg:5562. Astra's review is
[sprint-002-cp3-astra.md](planning/reference-config/reviews/sprint-002-cp3-astra.md),
with its brief beside it. The verdict was **fix first**: C1 and C2
blocking, both in numerical geometry. Q4 was ruled yes. Q5 was ruled as
built: a protected unit gets no record, and a unit in stun grace gets an
invalid one. Two council paragraphs went into reference configuration
§4.6, word for word. The status lines in both rule documents, the roadmap
and this file now describe what `main` will hold after the merge. C7 and
C8 belong to sprint 003 (work items 5552 and 5553) and are not built.

| Fix | Test | Failed before as |
| --- | --- | --- |
| **C1** `ray_polygon` takes the earliest of three candidates. The first is the exact clipping interval (greatest exact entry, least exact exit). The second is any vertex within `BEAM_EPSILON` of the ray, measured as a spatial distance. The third is an origin within the tolerance of the boundary. No candidate depends on which edge comes first. | `a_grazed_polygon_vertex_stops_the_beam_whatever_the_vertex_order` (Astra's fixture, four rotations × two windings, with and without the M) | 155.357 m for some rotations, not 145 |
| | `a_polygon_vertex_missed_by_more_than_the_tolerance_is_missed` | passes on both versions; a guard |
| **C2** `LOB_EPSILON = 1e-9 m`. Each aim coordinate is moved onto the field boundary if it is within the tolerance of it. The launch distance is then set to a range limit if within the tolerance of it, and that canonical distance is carried to the scatter (`LobShot::launch_distance`). The blast test is `≤ radius + ε`. Validity check 3 adds the tolerances to each weapon's reach, so it stays conservative; no Crossroads figure changes. | `a_lob_range_limit_reached_by_rounding_is_the_limit` (10.2 → 130.2, 112.2 → 512.2; 1 µm beyond each is refused) | `AimOutOfRange` |
| | `a_lob_aim_within_the_tolerance_of_the_field_edge_is_on_it` (all four edges; 1 µm outside is refused) | `AimOffField` |
| | the blast boundary case in `the_blast_reaches_unit_centres_wherever_it_lands` (12.2 → 32.2; 1 µm farther misses) | no hit |
| **C3** The mutual-stun test reverses entries and storage independently, in four combinations. It asserts that storage order actually varies. | `opponents_stun_each_other_on_the_same_tick_and_fire_on_return` | the old `reverse` case stored gate 1 first, the same as the plain case |
| **C4** | `a_lob_is_dodged_or_met_by_movement_on_its_landing_tick` (19.95 m driving out, 20.05 m driving in) | planted: blast tested against pre-movement positions. The older dodge test survives this fault. |
| **C5** `beam_hits` renamed to `weapon_hits` | `a_beam_and_a_lob_land_together_on_one_unit` (3 teams; active at 2 IP gives one stun from two valid hits; just out of grace gives one disable; four orders) | planted: lob hits dropped from step 6 |
| **C6** | `a_howitzer_shell_flies_sixty_ticks_and_hits_for_three` | planted: L1's 40-tick flight for every lob |
| | `a_lob_tags_an_unprotected_teammate` | planted: teammates exempt, shooter kept |
| | `a_lob_outlives_its_disabled_firer` | planted: lobs of disabled firers dropped |
| | `a_real_lob_scattering_off_the_field_still_tags_the_field` | planted: impact clamped at launch |
| | `a_lob_due_after_the_last_tick_never_lands` (5959 lands on 5999; 5960 stays in the air) | passes on both versions; a guard |

### Checkpoint 3 fix results

Commit `c184479`. `just check` is green: 263 simulator tests, 7 replay
tests, 4 doc tests; fmt and clippy clean.

Replay set, build `c1844792d161`. Each pairing was run plain and with
`--shuffle 4242 --reverse-gates --reverse-obstacles`; both runs gave the
same hash.

| Pairing | Hash | What happened |
| --- | --- | --- |
| Balanced vs Scout net, seed 20261219 | `0xa4642a53d522e3c0` | 344 beams, 82 beam hits (61 valid), 19 fouls; 23 lobs, 6 lob hits (5 valid); 46 life events |
| Mortar battery vs Full mixed, seed 20261219 | `0xc6da002257e1738c` | 263 beams, 68 beam hits (47 valid); 50 lobs, 10 lob hits (8 valid); 37 life events |
| Mortar battery vs Mortar battery, seed 1 | `0x7aa9dfa0a2208922` | 139 lobs, 1 in flight at the end, 63 lob hits (57 valid); 52 life events |
| `--scripted-hits`, seed 20261219 | `0xedc1d98c39b067e1` | unchanged |

The hashes differ from checkpoint 3 only because `LobShot::launch_distance`
is now part of the hash. Every count in every run is the same as before.

### Confirmation review and last fixes

The overseer's reply is korg:5564. Astra's confirmation review is
[sprint-002-cp4-astra.md](planning/reference-config/reviews/sprint-002-cp4-astra.md),
with its brief beside it. It confirms C1 and C3 to C6, finds one blocker
(D1) and raises three small points.

| Fix | Test | Failed before as |
| --- | --- | --- |
| **D1** `aim_coordinate` checks nearness to each boundary first, from inside or outside, and only then accepts an interior coordinate or refuses an exterior one | `an_aim_just_inside_the_field_edge_is_set_onto_it_before_the_range` (Astra's two L1 examples: from x 119.99999999925 the aim is fired at 120; from x 400.0000000015 it is refused) | `AimOutOfRange` where `Fired` was expected |
| | `a_lob_aim_within_the_tolerance_of_the_field_edge_is_on_it`, extended with an aim 1e-10 m inside each edge | the aim was left unmoved |
| **D2** the beam vertex test requires `along ≥ 0`; a vertex behind the origin is left to the origin's own distance test | `a_vertex_behind_the_origin_is_not_met` (0.9e-9 m behind, 0.9e-9 m beside) | planted: the old `along ≥ −ε` returned a contact at 0 |
| **D3** | `a_lob_range_limit_reached_by_rounding_is_the_limit`, now with an aim 0.5e-9 m past each limit, where the raw and canonical distances give different impacts | planted: scatter fed the raw distance |
| | `every_piece_of_combat_state_is_in_the_hash` changes `launch_distance` alone | planted: `launch_distance` not hashed |
| **D4** | status sentence in the ruleset, the reference configuration and the roadmap replaced with the wording Astra proposed in the review | — |

Astra's focused confirmation of D1 to D4
([sprint-002-cp5-astra.md](planning/reference-config/reviews/sprint-002-cp5-astra.md))
came back clear: "SPRINT 002: CLEAR TO SHIP", with no new defects. The
overseer cleared the ship on proposal 5554.
