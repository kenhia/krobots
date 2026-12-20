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

## Council and decide-with-Ken lines

None at checkpoint 1: nothing in this checkpoint needed a reading of the
rules that the text does not settle.

## Repaired in passing

Nothing yet.
