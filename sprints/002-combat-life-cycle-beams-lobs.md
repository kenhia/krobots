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
- 5550, 5551: not checked yet; they come after checkpoint 1.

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
the observing team, independent of collection order, and orders the hidden
identities pseudo-randomly, so it reveals no roster position or gate
number. Before this, an exact tie fell back to the engine's unit order.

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
