# 006 — Coach and orders: the manager-facing interface

korg proposal 5587, work items 5586 (the interface) and 5582 (the feedback
note in the managers' instructions). Branch `006-coach-and-orders`.
Overseen sprint: Opus implements as a background subagent, unattended; the
overseer and Astra review at each of three checkpoints, and the ship waits
for the overseer's clearance.

## Goal

Roadmap step 3, built to ruleset draft v11 and reference configuration
ref-10, after Ken's rulings of 2026-12-19
(`planning/ruleset/notes/ken-on-coach-orders-text.md`). The rule text is
the specification: every passage marked `v11` or `ref-10`, with Astra's
reasoning and required tests in
`planning/reference-config/reviews/coach-orders-pre-astra.md` (T1 to T20),
`coach-orders-t7-notify-astra.md` and `coach-orders-t13-random-astra.md`.

Three checkpoints (proposal notes):

1. `krobots-api` extracted, `krobots-teams` depending on it alone, negative
   compile tests, what programs receive (5586 parts 1, 2, 7). Behaviour
   unchanged.
2. Coach, orders, refusal notices, random streams, records, hash, faults
   (parts 3 to 6, 8, 9).
3. Teams, managers' instructions, feedback step (parts 10 to 12 and 5582),
   versions bumped, hashes re-pinned.

**Not in this sprint:** the XS spec scout's fixed controller (T17, T18).
Scout order types and their validation will exist after this sprint, but
scouts stay driven by their team's controllers until sprint 007 writes the
scout's reviewed specification and controller. That is a known departure
from ruleset 3.2 for one sprint.

## Premise check (start of sprint)

- 5586: premise holds. No `krobots-api` crate; `krobots-teams` depended on
  `krobots-sim`; `TeamProgram` had no coach; `View` carried the unit's own
  design, the friendly reports, the picture, the arena and its firing
  results, but not the roster's designs and deployment ticks or the public
  mechanics.
- 5582: premise holds. The teams README had no feedback step.

Pinned hashes before any change (`cargo run -p krobots-run -- …`):

| Arguments | Final state hash |
| --- | --- |
| `--seed 7` | `0xe74e334496dfd69b` |
| `--seed 20261219` | `0x987ea08d31815b85` |
| `--seed 7 --gate1 "Mortar battery" --gate2 "Unarmed wall"` | `0xbaf19b177d0fc692` |
| `--seed 20261219 --scripted-hits` | `0xe221d742068a0b83` |

## Log

### Checkpoint 1: the api crate and what programs receive

**The crate (T9).** `crates/krobots-api`, with no dependencies at all, so
nothing reachable from it can be a simulator type: the compiler holds the
boundary by construction, and a test (`the_api_crate_has_no_dependencies`)
fails if a dependency or a dev-, build- or target-dependency table is added.

```text
crates/krobots-api/src/
  lib.rs        module map, RULES_VERSION, CONFIG_VERSION
  program.rs    TeamProgram, Controller, UnitSetup, RosterEntry, Mechanics,
                View, OwnUnit, FriendlyReport, FriendStatus, Arena, Aim,
                FireRequest, Refusal, FireResult
  sensing.rs    Picture and its records: Observation, ContactId, TeamLabel,
                UnitState, KnownGate, KnownPad, KnownObstacle, ObstacleId,
                Cell, BlockShape, ArcPiece, FiringReveal, HitReport,
                Broadcast, BroadcastCell
  unit.rs       UnitSpec, UnitKind, FittedSensor, Emitter
  catalogue.rs  the component catalogue (moved whole from the simulator)
  config.rs     MatchParams, MovementParams, CONFIG_VERSION (moved whole)
  geom.rs       Vec2, Rect, Circle and plain geometry (moved whole)
  movement.rs   MoveCommand, wrap_heading
  helpers.rs    heading_to, signed_turn
```

`krobots-sim` depends on the api and re-exports every moved type at its
old path (`krobots_sim::segment::View`, `krobots_sim::geom::Vec2` and so
on), so the simulator, the runner and the window name them as before. The
engine-only methods those types used to carry (replay hashing, the
canonical orders of reveals and reports, a state's hash word, a block's
tie-break numbers, a firing result's hash word) became simulator-private
functions and a private `PublicHash` trait in `sensing.rs`; their bodies
did not change.

**The public type graph.** Everything in the api is listed above. None of
it names a field, gate number, entrant, seed, segment index, engine
identity or opposing program: the api cannot hold a simulator handle
because it cannot name the simulator, and the types it does hold are plain
data. `Debug` on them prints only their own fields. The catalogue and the
match parameters are moved whole because ruleset v11 §6.2 (T10) makes them
public mechanics; the reference fields and the reference opponents' rosters
stay in `krobots-sim` (`field.rs`, `reference.rs`).

**The teams crate depends on the api alone.** `Cargo.toml` names
`krobots-api` and nothing else. `src/boundary.rs` holds the checks: a test
that the manifest's only dependency is `krobots-api` and that it has no
dev-, build- or target-dependency table (a dev-dependency on the simulator
would make its doc tests reach the simulator and turn the negative tests
into passes for the wrong reason), and doc tests that must fail to compile:
`use krobots_sim::segment::Segment`, `…::field::Field`, `…::unit::Rules`,
`…::reference`, `extern crate krobots_sim`, `extern crate krobots_run`,
and `use krobots_api::segment::Segment`, `…::sensing::TeamPicture`,
`…::sensing::UnitUid`; plus a positive doc test that the same harness
reaches the api. Two things learned writing them: stable rustdoc accepts
any compile error for `compile_fail`, whatever error code is written
(checked by writing a wrong one; it still passed), so each negative test is
a single line beside a positive control; and `extern crate krobots_sim`
from the teams crate itself fails to resolve even though a workspace build
leaves the simulator's library in the same target directory (checked by
building it), so naming the crate directly is no way round.

**What programs receive (T2, T10).** `TeamProgram::controller` now takes a
`UnitSetup`: the roster place and design, the whole roster, the arena and
the public mechanics ("These restrictions apply to coaches and to program
construction as well as to controllers"). `View` gains `roster` (each
unit's design, pad and deployment tick, in deployment order: T2's "the
team's complete roster in deployment order, each roster unit's built
design, pad and scheduled deployment tick") and `mechanics` (catalogue,
match parameters with any override applied, movement constants: T10's
"public rules and numerical mechanics … at its effective value"). The
coach's inputs, the standing order, the refusal notice and the random
stream come at checkpoint 2.

**Helpers (T11).** `helpers::heading_to` (no heading for exactly
coincident points; signed zeros are coincident), `helpers::signed_turn`,
and `BroadcastCell::bounds` and `BroadcastCell::centre`, documented as the
inverse of `BroadcastCell::of` with the warning that `Rect::contains`
includes all four edges, so cell membership is `of`. The forward vector is
the existing `Vec2::from_heading`. The test teams are not switched to the
helpers yet: a beam heading of exactly π would become −π and a cell centre
could move by an ulp, either of which could move a pinned hash at a
checkpoint whose acceptance is "behaviour unchanged". They move at
checkpoint 3 with the version bumps and the re-pinned hashes.

**Tests against the review's tables.**

| Test | Rule | Where |
| --- | --- | --- |
| The api crate has no dependencies | T9 | `krobots-api/src/lib.rs` |
| The teams crate depends on the api alone | T9; acceptance "Information boundary" | `krobots-teams/src/boundary.rs` |
| Team code cannot import simulator types (9 negative doc tests, 1 positive) | T9; acceptance "Information boundary" | `krobots-teams/src/boundary.rs` |
| Programs receive the roster designs, pads, deployment ticks and mechanics, construction included, overrides at their effective values, identical across teams | T2, T10 | `segment/program_tests.rs` |
| Program inputs disclose no field name, gate number, entrant or seed: the same geometry under another name, other gate numbers, other entrants and another seed gives byte-identical inputs (the `Debug` of every setup and view) for 40 ticks | T10 | `segment/program_tests.rs` |
| Heading to, coincident points, signed turn, cell bounds inverting membership | T11 | `krobots-api/src/helpers.rs` |

**Hashes unchanged.** All four pinned results above reproduce exactly
after the extraction.

### Checkpoint 1 review and fixes (H1 to H8)

The overseer's review (korg handoff 5589) and Astra's
(`planning/reference-config/reviews/sprint-006-cp1-astra.md`, with the
brief beside it): the runtime boundary is closed; fix first on H1; all
eight fixed in one round before checkpoint 2.

- **H1 (blocking): the published catalogue's row order was observable.**
  `Mechanics` cloned the engine's tables, so a controller taking the first
  beam `beams()` lists would choose differently if the rows were stored in
  another order. Now `published_mechanics` sorts chassis by `Chassis` and
  components by `ComponentId` once, at segment construction; the Trooper's
  parts keep their declared (emitter) order. Test
  `the_published_catalogue_does_not_depend_on_its_storage_order` reverses
  both tables and compares construction inputs, controller inputs and the
  choice of a first-beam controller; it fails with the sort removed
  (checked). Rule text added, as authorised: ruleset §6.2, "v11 [council]
  (sprint 006 checkpoint 1, H1)".
- **H2: Crossroads details in the api's test source.** Gate 3's inward
  heading in a comment and obstacle 10's vertices in the winding test; now
  an invented triangle and no field reference.
- **H3: the dependency tests read TOML text.** Replaced by
  `crates/krobots-run/tests/boundary.rs`, which reads `cargo metadata`:
  `krobots-api` has no dependency of any kind; `krobots-teams` has exactly
  the workspace's `krobots-api`, ordinary, for every target, not optional,
  not renamed, by path. Checked by adding a target-specific dev-dependency
  on the simulator to the teams manifest: the test failed; reverted. The
  check lives in the runner (with `serde_json` as its dev-dependency) so
  neither protected crate gains a dependency. The negative doc tests stay.
- **H4: `wrap_heading` at the seam.** `(h + π) mod 2π − π` rounded:
  `signed_turn(0, π − e)` gave `−π`, and `signed_turn(e, −π)` gave `+π`,
  outside the range. Now a heading already in `[−π, π)` is returned
  exactly, others are reduced modulo 2π and moved down a turn at or above
  π. Tests either side of both endpoints and Astra's two cases.
  **This changed every pinned hash**, and the cause is shown: the old
  formula also perturbed in-range headings (0.1 came back as
  0.10000000000000009, 1e-5 as 1.0000000000065512e-05, 1e-17 as 0), and
  movement wraps every unit's heading every tick, so headings now differ
  by ulps from the old build. With the old formula restored behind a
  temporary switch, seed 7's whole result record is identical line for
  line except the hash (the ulps never changed an outcome there); seed
  20261219 diverges (a one-ulp heading difference grows, and the segment
  now ends with firing closed on tick 2245 instead of at the tick limit;
  the last tick played is 2255, so 2256 ticks are played, as Astra's cp2
  review corrected).
  The replay test that needs a tick-limit fixture now uses seed 3.
- **H5: cell membership and bounds disagreed on fractional fields.**
  `of` used `floor(4x/W)` and `bounds` used `c × W/4`; with `W = 1400.1`
  column 3's minimum fell in column 2. Both now use one calculated
  boundary, `BroadcastCell::boundary(i, extent) = i × extent / 4`, and
  membership counts the internal boundaries at or below the coordinate.
  Tests on three fractional fields, including the double just below each
  boundary. No hash changed (Crossroads' quarters are exact). Rule text
  added: reference configuration §2, "ref-10 [council] (sprint 006
  checkpoint 1, H5)".
- **H6: input tests.** Roster pads are now compared with the field's own
  gate pads; the second team's records are asserted non-empty and its
  roster, gate area and inward heading checked; the disclosure test also
  removes the obstacle farthest from the team's gate (more than twice the
  survey radius away) and swaps the opposing roster, and the inputs stay
  byte-identical.
- **H7:** `krobots-run/build.rs` now watches `krobots-api/src` and its
  manifest for the recorded build identifier.
- **H8:** the last paragraph of ref-10 §6 T3 replaced with Astra's text,
  "ref-10 [council] (T3, as amended at sprint 006 checkpoint 1, H8)":
  construction may use the roster and deployment information, the §2
  starting field information and the public mechanics, and supplies no
  dynamic observation, private random draw or channel. `TeamProgram`'s
  documentation quotes it.

Hashes after the fix round:

| Arguments | Before (checkpoint 1) | After H4 | After H5 |
| --- | --- | --- | --- |
| `--seed 7` | `0xe74e334496dfd69b` | `0x5c3e00aca358adf5` | `0x5c3e00aca358adf5` |
| `--seed 20261219` | `0x987ea08d31815b85` | `0xed71eb6427929cbf` | `0xed71eb6427929cbf` |
| `--seed 7 --gate1 "Mortar battery" --gate2 "Unarmed wall"` | `0xbaf19b177d0fc692` | `0xb97250c72c1c19cc` | `0xb97250c72c1c19cc` |
| `--seed 20261219 --scripted-hits` | `0xe221d742068a0b83` | `0x268198231619383a` | `0x268198231619383a` |

H1, H2, H3, H6, H7 and H8 change no simulation state. The viewer
screenshots in `docs/viewer/` were made from seed 20261219 and no longer
match its play; they are remade at checkpoint 3, when the teams change
anyway.

### Checkpoint 2: coach, orders, notices, random streams, records

Built to Astra's "Checkpoint 2 implications" (cp1 review) as direction.

**The api (what team code sees).**

- `krobots_api::orders`: `Order` is `Unit(UnitOrder)` or
  `Scout(ScoutOrder)`; `UnitOrder { mode, waypoint, target, data: [u32; 4] }`
  with `Target::{Enemy(ContactId), Friend(usize), Point(Vec2)}`;
  `ScoutOrder::{GoTo(Vec2), Recall}`; the named modes in `orders::mode`.
- `krobots_api::random::Draws`: a borrowed trait with `next_u64` and
  `unit_f64` and nothing else. It is passed as `&mut dyn Draws` to each
  call, separate from the `Copy + Debug` views, so it cannot be kept,
  printed, cloned, seeded or reset (compile-fail tests).
- `Coach::orders(&mut self, &CoachView, slots: &mut [Option<Order>], &mut dyn Draws)`:
  one slot per roster position, each `None` at the start of the call, so
  the coach cannot return too many or too few. `TeamProgram::coach` builds
  it (default: none). `CoachView` is its own struct: the tick, the team's
  reports, picture, arena, roster, mechanics and every standing order. It
  has no own unit, no firing results and no notices, and no dummy unit.
- `Controller::command` and `fire` gain `draws: &mut dyn Draws`. `View`
  gains `order` (its own standing order) and `refused` (a pending notice's
  tick). `FireRequest` gains `target: Option<ContactId>` (T20) and the
  `FireRequest::beam` and `FireRequest::lob` constructors.

**The simulator.**

- `orders.rs`: `check` validates a replacement and returns the first
  reason in the ruled order with every invalid field (`OrderField`).
  `default_order` gives the T6 defaults. `OrderRecord` records the
  complete order (as accepted, or as attempted with non-finite values kept
  bit for bit), the outcome, the reason, the invalid fields and the
  retained order. `hash_order` covers the kind, mode, coordinates, target
  presence, kind and value, and all four data words.
- `random.rs`: the streams (below).
- `TeamRun` holds, by roster position, the standing orders, pending
  notices and controller streams, alongside `entries`. It also holds the
  coach, its stream, and the coach calls, accepted replacements and faults
  by reason. Waiting units have all of these too.
- The tick: coaches are built at the start of tick 0. Step 1 builds every
  deploying unit's controller before placing any unit. In step 3 every due
  coach is called (`t % coach_period == 0`) before any order is applied;
  then the orders are applied slot by slot. Then the controllers run: each
  active unit's notice is taken (delivered once) and its stream lent, and
  `command` then `fire` are called on the same view, order, notice and
  stream.
- `Rules::check` refuses a zero `coach_period`.
- Failed runs (T15): every program operation is run under `catch_unwind`.
  A panic records a `Failure` (tick, gate, program, operation, roster
  position, message) and ends the run. The phase it failed in is
  finished, its outputs are not applied and no later phase begins; earlier
  phases of the tick (deployment, for one) stay in the diagnostic state,
  and the tick is not counted as played. `scored()` is then false, and
  the runner prints `FAILED RUN` and exits with an error. (Corrected after
  the cp2 review, J5: this said nothing of the failed tick moved, fired or
  deployed.)
- The state hash adds:
  - the coach period, whether the coach has been built, and the coach's
    declared state;
  - the coach stream, calls, accepted replacements and faults by reason;
  - every standing order and pending notice, by roster position;
  - every controller stream's identity and position;
  - each unit's controller calls, every order record and the failure.
  (At checkpoint 2 the draw log was not hashed, on the claim that the
  positions determine it. They do not: J2 below.)
- Records for the result and replay: `order_records`, `standing_orders`,
  `pending_notices`, `draws` (canonical: tick, entrant, coach then roster
  position, draw number), `stream_positions` and `coach_states`.
  `TeamSummary` has `coached`, `coach_calls`, `orders_accepted` and
  `coach_faults`. `UnitSummary` has `controller_calls`.
- T20: an accepted lob's annotation is recorded in
  `Metrics::annotations` as `Omitted`, `Unknown(id)` or
  `Known { contact, current, still }`, looked up in the step-2 picture.
  The record changes nothing else.
- The runner adds lines for the random-service version, each team's coach
  (or `coach: none`), the orders, the random draws and the controller
  calls, plus a `FAILED RUN` line when the run fails.

**Random streams (what was chosen).** Random service
`krobots-team-random-v1`, HMAC-SHA-256 from the RustCrypto `hmac` 0.12 and
`sha2` 0.10 crates, as dependencies of `krobots-sim` only.

- **Stream key:** `HMAC(segment seed as 8 bytes BE, "krobots
  team-randomness v1" ‖ 0x00 ‖ entrant as 8 bytes BE ‖ role)`. The role is
  `0x01` for the coach, or `0x02` followed by the roster position as 8
  bytes BE for a controller.
- **Draw `n`:** the first 8 bytes, big-endian, of
  `HMAC(key, "draw" ‖ n as 8 bytes BE)`.
- **`unit_f64`:** the top 53 bits divided by 2^53.
- **Counters:** a counter that would wrap panics, which fails the run.
- **Tests:** RFC 4231 cases 1, 2 and 6 check the library. Six streams
  pinned at draws 0, 1, 2 and 1000 were computed independently with
  Python's `hmac` module.
- **Draw log:** every draw is logged per stream with its tick, entrant,
  role, number, kind (`Word` or `Unit`) and the 64-bit word, so the log
  does not depend on call order. Ken's ruling lists entrant, program,
  tick, draw number and value; the kind is added so a unit draw's exact
  value can be recomputed.
- **Who gets a stream:** `runs_team_code(kind)` decides, never
  `UnitKind::is_standard`. It returns true for every kind while scouts run
  team code. It gives each roster position a stream from the start, so
  waiting units have one too.

**Tests against the T items** (new files `segment/coach_tests.rs`,
`orders.rs`, `random.rs`, plus additions to `program_tests.rs`,
`scoring_tests.rs`, `lob_tests.rs`, `unit.rs` and the boundary doc
tests).

Pre-build acceptance table:

| Row | Test |
| --- | --- |
| Tick 0 | `the_tick_0_coach_sees_the_survey_and_first_deployment_and_its_order_is_used` |
| Coach period | `the_coach_runs_on_tick_0_and_every_period_and_a_zero_period_is_refused` (20, 7, 1; zero refused) |
| Waiting unit | `a_waiting_unit_starts_with_the_latest_replacement_and_its_first_draw` |
| Stun and reboot | `orders_notices_results_state_and_streams_carry_through_stun_and_reboot` |
| Fault isolation | `one_malformed_replacement_leaves_the_others_effective` (with the T14 counts) |
| Information boundary | boundary doc tests: `CoachView` has no `results`, `me` or `refused`; `View` has no `orders` |
| Hidden geometry | `program_inputs_disclose_…_obstacle_or_opponent` now records a coach's construction and every coach view too |
| Fixed scout | not in this sprint (T17, T18: sprint 007) |
| Replay coverage | `coach_memory_a_waiting_units_order_and_one_data_word_are_in_the_hash` |
| Fairness | `a_coached_segment_ignores_team_unit_and_field_array_order` (full mixed against scout net, both coached, 200 ticks, four reorderings) |
| Reset | `a_reused_program_starts_every_segment_fresh` |
| Firing closure | `coaches_and_controllers_run_until_the_last_lob_lands` (scoring_tests) |

T7 notify tests:

| Row | Test |
| --- | --- |
| Refusal on 20 in both portions, gone on 21 | `a_refusal_notice_reaches_both_portions_once` |
| Refusal on 0, deploys on 46 | `a_waiting_units_notice_survives_unchanged_slots` |
| Accepted replacement clears, even identical | `an_accepted_replacement_clears_a_notice_even_when_identical` |
| Refusal during stun with pending results | the stun-and-reboot test |
| Notice-only hash difference | `the_hash_covers_pending_notices` |
| XS scout ignores notices | not in this sprint (fixed scout) |

T13 random tests:

| Row | Test |
| --- | --- |
| Known answers | `hmac_sha256_matches_rfc_4231`, `streams_give_their_pinned_words`, `the_unit_interval_includes_zero_and_excludes_one` |
| Opening variation | `a_coach_can_open_differently_by_seed_and_replays_its_choice` |
| Independent programs, controller phases | `every_program_has_its_own_stream_and_both_portions_share_one` |
| Extra draws | `extra_draws_move_only_their_own_stream` |
| Call order, gate storage | the fairness test (entrants 9000 and 17 at gates 1 and 3), plus `draws_match_their_streams` on every run: each draw recomputed from the segment seed, entrant and role |
| Waiting and stun | the waiting-unit and stun tests |
| Replay inspection | `inspecting_a_segment_draws_nothing` |
| Reset | `a_reused_program_starts_every_segment_fresh` |
| Interface isolation | boundary doc tests: no `Debug`, `clone`, `seed` or `reset`, and `Stream` is not nameable |
| Fixed scout | not in this sprint |

Also tested:

- T5 and T7 field by field: `legal_orders_are_accepted`,
  `refusals_take_the_first_reason_and_list_every_field`,
  `negative_zero_is_made_positive` and
  `the_hash_sees_every_field_of_an_order`.
- T15: `a_panicking_program_fails_the_run_and_its_phase_is_not_played`
  (renamed after the cp2 review, J5) covers coach construction, a coach
  call, a controller and controller construction.
- T20: `a_lobs_targeting_annotation_is_recorded_and_changes_nothing`.

Every compile-fail doc test was also compiled as an ordinary test once, to
confirm it fails for its intended reason, because rustdoc does not check
the error code.

**Hashes at checkpoint 2.** Play is unchanged: the seed 7 result record
is identical line for line to the fix round's, apart from the new lines.
The hashes change because the hash now covers the new state.

| Arguments | After the fix round | Checkpoint 2 |
| --- | --- | --- |
| `--seed 7` | `0x5c3e00aca358adf5` | `0x371615f30cbfc7a6` |
| `--seed 20261219` | `0xed71eb6427929cbf` | `0xc6330dc7347ad632` |
| `--seed 7 --gate1 "Mortar battery" --gate2 "Unarmed wall"` | `0xb97250c72c1c19cc` | `0x4384cc1fdb048db6` |
| `--seed 20261219 --scripted-hits` | `0x268198231619383a` | `0xf1e04bdf7ff5910b` |

`just check`: 426 tests pass.

| Suite | Tests |
| --- | --- |
| api | 29 |
| sim | 325 + 4 doc |
| run boundary | 2 |
| run replay | 11 |
| shell | 35 |
| teams | 1 + 19 doc |

**Left for checkpoint 3:**

- the teams (they compile against the new signatures but use no coach or
  draws yet);
- the managers' README, whose replay contract still says "No randomness
  of its own";
- versions bumped to `draft-11` and `ref-10`, and the hashes re-pinned.

### Checkpoint 2 review and fixes (J1 to J8)

The review is korg handoff 5591 and Astra's
`sprints/planning/reference-config/reviews/sprint-006-cp2-astra.md`
(committed with its brief). Verdict FIX FIRST: J1 to J3 blocking, J4 to J8
not. All eight are fixed, each with the tests Astra named.

- **J1 (blocking): identification and replay declarations ran outside the
  failure contract, and a failed program was re-entered.** `fail()` called
  `program.name()`, results called `name()` and `version()`, and the state
  hash called both kinds of `replay_state`, unguarded, whenever anyone
  asked, including after the program had panicked. Now:
  - identification is a program operation, run once under `guarded` when
    the segment is set up, in the order the entries are stored (the
    failure recorded is still the lowest gate's: K6 corrected "by gate"
    here). It is cached in `TeamRun::identity`.
    A panic there leaves a segment that has already failed
    (`Operation::Identify`, tick 0, program `None`).
  - replay declarations are collected under `guarded` straight after each
    construction and after each successful call, before any of that
    call's outputs are applied: the coach's into `TeamRun::coach_declared`,
    a controller's into `Unit::declared`. A panic is
    `Operation::DeclareCoach` or `Operation::DeclareController`, in the
    same phase as the call it follows.
  - the state hash, `coach_states`, `controller_states`, `teams` and the
    failure report read the caches and never call team code.
    `Failure::program`, `TeamSummary::program` and `version` are now
    `Option<String>`.
  - Tests: `a_panicking_identification_fails_the_run_at_setup`,
    `a_panicking_replay_declaration_fails_the_run_where_it_is_collected`
    (the coach after construction and after a call, a controller after
    construction, on its deployment tick and after an execution), and
    `a_failed_program_is_never_re_entered`. The test programs now panic if
    anything, a replay declaration included, calls them after their
    failure, and every accessor is called after each failure.
- **J2 (blocking): the draw log was not in the hash.** Each stream now
  keeps a running digest of its history (number, tick, kind and word of
  every draw), and the state hash covers every stream's identity,
  position and digest, sorted by entrant and then program rather than
  visited per gate. Test: `the_hash_covers_when_and_how_each_draw_was_made`
  (a coach discarding one draw on tick 0, on tick 1, or as a unit value:
  same counters, same play, three different hashes).
- **J3 (blocking): the runner kept only counts.** New module
  `krobots_run::records` and `krobots-run --records FILE`: a JSON Lines
  result log with a header (build, versions, random service, segment
  seed, ticks played, final hash), then every draw in canonical order,
  then every order replacement with its outcome, reason, invalid fields
  and retained order. 64-bit words are hex strings, and every coordinate
  is given as its IEEE bits (exact, NaN payloads and signed zero
  included) and as a readable decimal. The report's new `records:` line
  gives the counts and the file, or says how to write one. Tests in
  `crates/krobots-run/tests/records.rs`: every line parses, each draw and
  order matches the simulator's record, a NaN payload and a `-0.0` survive
  exactly, and the report points at the log.
- **J4: diagnostic records compared by float equality.** `OrderRecord`
  and `OrderOutcome` now compare bit for bit (`orders::same_bits`); `Order`
  itself keeps float equality for play. Test:
  `order_records_compare_bit_for_bit` (same NaN payload equal, different
  payloads unequal, signed zeros unequal, in the submission, a point
  target, the retained order and a scout destination).
- **J5: the failed-tick description overstated the rollback.** The record
  above, the comments and the test name are corrected. New tests:
  `a_controller_failing_on_its_deployment_tick_leaves_its_deployment_on_record`
  and `simultaneous_failures_record_the_lowest_gate_and_position_in_any_order`
  (every unit of both teams panics on one tick; gate 1, position 0 is
  recorded whatever the entry order and unit storage).
- **J6: a disabled unit could keep an undeliverable notice.** Disablement
  in step 6 now clears the unit's pending notice; the refusal's record
  stays. Test: `disablement_clears_an_undelivered_notice` (refused during
  stun, finished after grace, refused again after).
- **J7: acceptance rows strengthened.**

  | Row | Now |
  | --- | --- |
  | Extra draws | `extra_team_draws_change_no_lob` (lob_tests): two light mortars land accepted lobs among the enemy; one draws 1,000 more numbers per call; lobs (scatter, flight, impact), hits, units, scores and the scoring record are identical |
  | Gate storage | `entrants_keep_their_streams_whatever_gate_they_play_from`: entrants 9000 and 17 swap gates; each program's received values match its own entrant's stream, from a segment seed computed independently |
  | Independent programs | `received_as_recorded`: the test programs now tap their stream, logging what they actually received; that is checked against the records and against the stream recomputed from the entrant the test assigned. Used in the independent-programs, fairness and gate-storage tests |
  | Replay coverage | `the_hash_covers_standing_orders_and_order_records_separately` |
  | Stun and reboot | the stun test now checks the firing portion's results on the reboot tick, and both portions' results on the next two ticks |
  | Refusal notice | `two_refusals_before_delivery_deliver_the_newer`, and the J6 test |
  | Fairness | left for checkpoint 3's fighting coached team, as the handoff allows |
  | Interface isolation | a compile-fail doc test keeping the borrowed `Draws` in the controller (checked: a lifetime error) |
  | T20 | `annotations_on_beams_and_refused_launches_are_ignored` (the whole state hash is unchanged) and `an_annotation_naming_a_stale_moving_contact_records_it_so` |

- **J8: the version contract.** `TeamProgram`'s documentation now states
  that every method is a program operation and when each is called, and
  the version contract: a version names the coach and every controller
  together, and a parameter the version does not determine (the
  reference teams' `hold_fire`, which the runner records as `fire held`)
  is recorded beside it.

**Rule text added**, word for word from Astra's file as handoff 5591
authorised, each marked `[council] (sprint 006 checkpoint 2, …)`: ruleset
§8 after T15 (J1 and J5); ruleset §10.3 after T16 (J8) and after Ken's
draw-record paragraph (J2); reference configuration §6 after T6 (line 1),
after the refusal-notice paragraph (J6) and after T14 (line 4); and §9.6
after T20 (line 7).

**Hashes after the fixes.** Play is unchanged; the hash now covers the
programs' identities, the draw histories and the cached declarations, in
a new stream order.

| Arguments | Checkpoint 2 | After J1 to J8 |
| --- | --- | --- |
| `--seed 7` | `0x371615f30cbfc7a6` | `0xc1eb0a8e03f87fb0` |
| `--seed 20261219` | `0xc6330dc7347ad632` | `0x8421093bee6fcd02` |
| `--seed 7 --gate1 "Mortar battery" --gate2 "Unarmed wall"` | `0x4384cc1fdb048db6` | `0x3cc91caa8fd2bac0` |
| `--seed 20261219 --scripted-hits` | `0xf1e04bdf7ff5910b` | `0x154394b06da17659` |

### Checkpoint 3: the teams, the managers' instructions, the feedback step

Work item 5586 parts 10 to 12 and work item 5582, as handoff 5591
described.

**Scouts are still team-driven.** Until sprint 007 builds the XS spec
scout's fixed controller, every scout in this build runs its own team's
controller and draws from a team stream (council line 3). Hunter's coach
sends its scouts `GoTo` orders, and Hunter's controller reads them; that
is test behaviour, said so in Hunter's README, and goes when the fixed
controller arrives.

- **Hunter version 2: the reference coached team**
  (`crates/krobots-teams/src/internal/hunter/`). A coach (`coach.rs`)
  that, on tick 0, draws once from its stream to pick one of three
  openings; sorts the roster into groups (pack, spotters, scouts, and a
  reserve for hurt pack units); every call picks one focus enemy and one
  waypoint from the team picture, and sends `ATTACK`, `SCOUT`, `GoTo` and
  `RETREAT` orders by group, only where a standing order would change. It
  declares the opening and the groups. Ken's group helper is
  `group.rs`: create a group, add and remove units, send one order to the
  group's members (`send`, or `send_changed` to skip unchanged ones),
  with a unit test. It is plain team code, not part of the interface,
  because the rules have no group order ("There is no separate group or
  broadcast order", ref-10 §6). The controller reads its standing order each tick
  (`Plan::of`), shoots the coach's focus first, names the target contact
  on its led lobs (T20's annotation), and draws a coin from its own
  stream for which way to back out of a jam, declared for replay.
- **Wanderer version 3: the no-coach fixture.** Its tactics are
  unchanged, but not necessarily its play bit for bit: its steering now
  uses the api's defined coincident-point behaviour and normalized
  headings, hence the version bump (K6). It keeps the default `coach`
  (none) on purpose, so the replay tests play an uncoached team, against
  itself or against the coached Hunter.
- **Both test teams use the api helpers**: steering and beam aim through
  `helpers::heading_to` and `helpers::signed_turn`, and beams through
  `FireRequest::beam`.
- **The managers' README rewritten** (`crates/krobots-teams/README.md`):
  whose code a manager may read (ruleset §9.4: not another manager's; the
  reference teams and spec units are open); the team program, coach,
  orders, controller, random draws and helpers; the replay contract with
  Astra's random-stream paragraph replacing "No randomness of its own";
  and this sprint's scout departure.
- **The feedback step (5582).** Step 6 of "Adding a team": optional, the
  last step each time a team is created or edited, answering "what
  features or changes would you like to the ruleset, the code, or anything
  else?" as a dated entry in the team folder's `FEEDBACK.md`. The council
  reads and answers it there; a rule change still goes through the
  council. The council's teams follow the same step: Hunter's
  `FEEDBACK.md` carries Ken's seed request, orders that carry alternate
  routes, and two notes of its own (the size of the order record under
  group orders; that a coach cannot draw at construction, which the rules
  state but a manager may not expect). Wanderer's says it has none.
- **Versions:** `RULES_VERSION` `draft-11`, `CONFIG_VERSION` `ref-10`.
- **J7 fairness row.** `scored_segments_between_the_fighting_teams_ignore_every_order`
  (krobots-run replay tests) now plays the coached Hunter against
  Wanderer and checks that Hunter's coach is called, its orders accepted
  without faults, its coach and controllers draw, Wanderer never draws,
  and Hunter shoots; and every replay comparison (`assert_same`) now also
  compares the coach states, the order records, both teams' standing
  orders, every draw and the failure record, alongside the resulting unit
  state, the pictures, the firing records, the controllers' declared
  states, the metrics, the scores and the hash, under every shuffle and
  array reversal. It compares no history of raw movement commands, only
  their results (K6 corrected "commands" here).
- **Tests that moved with Hunter's new play:** the tick-limit test's
  override went from 3000 to 5500 ticks (seed 7 now ends after tick 4958,
  where it ended after tick 2418), and the viewer's fight-framing test
  from seed 20261219 to seed 7 (the first valid hit there is now a short
  beam, not a long lob). Both assert what they did before.
- **Viewer screenshots** remade (`just shots`; the two mid-match shots now
  at tick 1591, where a beam exchange and a lob in flight meet) and read:
  each shows what `docs/viewer/README.md` says, and the end frame's
  scores (793.7 and 631.8) match `krobots-run --seed 20261219`.
- **Docs:** `CLAUDE.md` status and the roadmap made current.

**Hashes at checkpoint 3.** Play changes (Hunter has a coach), so every
hash but the scripted demonstration's moves for that reason. The scripted
demonstration fields Wanderer on both sides, so Hunter cannot explain its
change: Wanderer's version string is in the hash, and its version changed
(K6 corrected an earlier explanation that named Hunter's declarations).

| Arguments | After J1 to J8 | Checkpoint 3 |
| --- | --- | --- |
| `--seed 7` | `0xc1eb0a8e03f87fb0` | `0x825aa1eb3e0fd183` |
| `--seed 20261219` | `0x8421093bee6fcd02` | `0x8f18be8a0cca5fc1` |
| `--seed 7 --gate1 "Mortar battery" --gate2 "Unarmed wall"` | `0x3cc91caa8fd2bac0` | `0x3f2cffe327bb834f` |
| `--seed 20261219 --scripted-hits` | `0x154394b06da17659` | `0x6d164b5bece2e18e` |

### Final review and fixes (K1 to K7)

Handoff 5593 and Astra's `sprint-006-cp3-astra.md`: J2, J4, J5, J6 and J8
fixed, J1 partly, Hunter version 2 accepted as a reference team. One
blocker.

- **K1 (blocking): a failed factory was re-entered.** With a deployment
  interval of zero, several of one team's units are due on one tick; after
  the factory panicked building one, the loop went on to call the same
  factory for the next. Now a `BuildController` failure stops that team's
  construction for the phase, while other teams' factories still run (a
  failed declaration on a new controller is a different object and does
  not stop it). Test:
  `a_failed_factory_is_not_re_entered_for_a_simultaneous_deployment`
  (interval zero, two units a side; the failed factory is called exactly
  once, the other twice, nothing deploys, and reversed team storage gives
  the same failure and hash). Confirmed failing without the fix.
- **K2:** a friendly target's roster position is a decimal string in the
  records log, in attempted and retained orders alike; tested with
  2^53 + 1.
- **K3:** the stun-and-reboot test submits one request on the stun tick,
  two on the reboot tick and none the tick after, and requires those
  three distinct result lists in both portions. The records test rebuilds
  every order and retained order from its JSON alone and compares them
  bit for bit, with every refusal reason and invalid field; it covers
  enemy, friendly and point targets, an accepted and a refused `GoTo`, and
  a friendly target past 2^53. A new test,
  `the_result_log_is_the_same_bytes_under_reordering`, requires
  byte-equal JSON Lines under team reversal and unit permutation.
- **K4:** the managers' README, with Astra's text: firing results come
  from the previous execution and survive a stun; the fixed scout uses its
  observations and its order; both boundary test locations named; the
  hash described as a deterministic comparison, not a proof.
- **K5:** Hunter's README on target priority and its teammate check
  (stunned teammates can be fouled; disabled markers block nothing);
  Wanderer's on what firing results say.
- **K6:** three overstated claims corrected above (identification order,
  what `assert_same` compares, why the scripted hash moved) and
  Wanderer's "unchanged in play" qualified.
- **K7:** the status headers of the ruleset and the reference
  configuration now carry Astra's shared status sentence in place of
  "Ken has not ruled" and "The simulator implements v10". Every decision
  marker is kept.

**Rule text added**, word for word from Astra's file as handoff 5593
authorised: ruleset §8, after the J5 passage, marked `v11 [council]
(sprint 006 final review, K1)`.

**Hashes.** None moved: K1 changes only a failure path that none of the
four fixtures takes, and K2 to K7 change tests, the records log and
documents.

## Council and decide-with-Ken lines

None at checkpoint 1. At checkpoint 2, readings the text does not quite
settle, each taken conservatively and named in the code (council lines,
none needing Ken):

1. **Orders for a disabled roster position.** "An order for a disabled
   roster position has no effect on play" and "A disabled unit receives no
   further notices". Such a replacement is still checked and recorded: if
   accepted it becomes the standing order, with no effect on play; if
   refused it counts as a coach fault but sets no notice.
2. **Negative zero.** "Zero coordinates are represented as positive zero"
   is read as canonicalization: an accepted `-0.0` coordinate is stored as
   `+0.0`, not refused.
3. **Scouts get a random stream this sprint.** They run team code until
   sprint 007, so they are "team-written controllers" for now. "The current
   XS spec scout controller uses no random stream" takes effect with the
   fixed controller: one line in `runs_team_code`.
4. **What counts as a controller call (T14).** One execution, `command`
   and `fire` together, counts as one call.
5. **Several programs failing on one tick (T15).** Every program in the
   failing phase is still called, and the failure recorded is the lowest
   gate, then the lowest roster position. The text asks only to "record
   the failure". (At checkpoint 2 this line said every program due that
   tick; J5 corrected it to the phase.)
6. **A panic in `replay_state` is not a recorded failure.** Astra's T15
   reasoning includes replay-state operations, but `state_hash` and the
   result accessors take `&self` and are called by tools as well as by
   play. A panic there propagates to the caller, which aborts the run with
   no result: the same outcome, but without a `Failure` record. Open for
   the council: whether the recorded failure must cover this case.
7. **The T20 annotation on a beam request** is ignored. T20 speaks of
   lob requests only.
8. **When coaches are built.** At the start of tick 0, before step 1,
   rather than at segment setup, so that a panic there is a failed run
   like any other. T3 says only "Each segment starts with fresh coach
   state".

**Astra's rulings at the cp2 review** (handoff 5591): 1 agree (with J6;
rule text added), 2 agree (accepted coordinates canonical, refused ones
keep their submitted bits), 3 agree for this transitional build only
(sprint 007 removes the scout's stream with the fixed controller), 4
agree (rule text added), 5 agree with the phase ordering (description
fixed, J5), 6 **disagree**: T15 covers it, fixed by J1 (rule text added),
7 agree (rule text added), 8 agree. Lines 1 to 8 are settled at the
council level; none needs Ken.

New at the cp2 fixes:

9. **The result log's format and flag (J3).** JSON Lines, from
   `krobots-run --records FILE`, written by hand rather than with serde
   (the runner gains no dependency). Words as `0x` hex strings and
   coordinates as bits plus a decimal string, so no JSON reader's double
   rounds them. Without the flag nothing is written and the report says
   how to get it; writing a file by default was judged surprising for a
   console runner. Astra left the format and flag to the builder.
10. **Identification at setup.** "Identification" is read as `name` and
    `version` together, called once each at `Segment::new`, in the order
    the entries are stored (the failure recorded is the lowest gate's). A
    panic there returns a segment that has already failed, rather than a
    `SetupError`, so it is a failed run like any other program failure
    (T15), with the program recorded as unidentified.

At the final review Astra agreed lines 9 (subject to K2, now fixed) and
10 (with K6's ordering correction).

New at checkpoint 3: none. Hunter's reading of the modes (what `ATTACK`,
`SCOUT`, `RETREAT` and `HOLD` mean to its units) is team code, which the
rules leave to the team ("Team-written controllers determine how to carry
it out", ref-10 §6), so it needed no
council line.

## Repaired in passing

- `crates/krobots-teams/src/boundary.rs`: three negative tests documented
  error `E0432` for `use krobots_sim::…`, but the compiler gives `E0433`.
  Corrected (the code is documentation only; found while confirming each
  negative test's reason).
