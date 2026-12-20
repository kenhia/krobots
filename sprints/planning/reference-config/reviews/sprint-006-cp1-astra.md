The **runtime boundary is closed** for the reviewed interface. I found no route through the public types, constructors, methods, trait signatures or `Debug` output to a simulator handle, undiscovered field geometry, gate number, entrant identity, seed or hidden unit identity.

I do have one blocking finding. The newly exposed catalogue makes an otherwise irrelevant storage order observable to team programs.

## H1 — Blocking — Catalogue row order can affect play

`crates/krobots-sim/src/segment.rs:735–739`  
`crates/krobots-api/src/catalogue.rs:268–273, 575–589`

`Mechanics` receives a straight clone of the engine catalogue. Its chassis and component tables are public vectors, and `beams()` and `lobs()` iterate in table order.

Reverse the component rows of a legal catalogue without changing any component. A controller choosing the first beam returned by `beams()` now gets B3 instead of B1. Even the `Debug` representation of its inputs changes.

The simulator previously took care to remove catalogue-order dependence, including in K5 and K10. Publishing the raw vectors reintroduces it through the program interface.

**Fix:** Canonicalize the published catalogue once at segment construction. Sort chassis by `Chassis` and components by `ComponentId`. Preserve declared order where it has meaning, particularly fitted emitters and roster positions.

Add a test reversing both catalogue tables and comparing construction inputs, controller inputs and the result of a controller deliberately using the first matching catalogue entry.

**Ruleset §6.2, add to T10 as a clarification**

> Publish catalogue chassis in chassis-identity order and catalogue components in component-identity order, independently of their storage order. Preserve roster deployment order and the declared order of fitted components where that order has a rules meaning.

## H2 — Non-blocking — The manager-facing source contains actual Crossroads information

`crates/krobots-api/src/geom.rs:508, 515–519`  
`crates/krobots-sim/src/field.rs:204, 216`

The whole-file move brought two field-specific details into the API crate's test source:

- The comment identifies gate 3's inward heading.
- The polygon winding test uses the exact three vertices of Crossroads obstacle 10.

Neither is accessible through the compiled public interface. Both are visible to a manager reading the API source. That is an avoidable inconsistency with T10 and §14.1.

**Fix:** Remove the gate reference and substitute an invented scalene triangle in the winding test. Keep field-specific fixtures in the simulator crate.

Cheap enough to do now.

## H3 — Non-blocking — The dependency tests inspect TOML spelling

`crates/krobots-api/src/lib.rs:44–64`  
`crates/krobots-teams/src/boundary.rs:70–101`

I independently checked `cargo metadata --offline --locked --no-deps`. The actual dependency graph is correct.

| Crate | Dependencies |
|---|---|
| `krobots-api` | None |
| `krobots-teams` | The local `krobots-api` package, ordinary dependency only |

The tests themselves are weaker than their names suggest. Splitting the manifest at `[dependencies]` and checking literal table names can overlook valid alternative TOML declarations, including dependency subtables preceding the main table. They can also reject unrelated manifest sections added after it.

The nine negative compilation tests and positive control are useful. Rustdoc accepting any compilation error means they establish that those particular examples fail, with no guarantee about why.

**Fix:** Make Cargo's parsed metadata the authoritative dependency check, covering ordinary, optional, renamed, development, build and target-specific dependencies. Verify the actual package and local path. Keep the negative compilation tests as independent regression checks.

Do this without adding a dependency to either protected crate. A workspace-level check is sufficient.

## H4 — Non-blocking — Heading wrap can return the excluded endpoint or turn the wrong way

`crates/krobots-api/src/movement.rs:29–32`  
`crates/krobots-api/src/helpers.rs:21–33, 69–79`

The new helpers use the existing `wrap_heading`. Its arithmetic has a rounding problem at the half-turn seam.

I reproduced these cases with binary64 arithmetic, taking `e = 2⁻⁵¹`.

| Call | Current result | Required result |
|---|---:|---:|
| `signed_turn(0, π − e)` | `−π` | `π − e` |
| `signed_turn(e, −π)` | `+π` | `π − e` |

The second result violates the promised half-open interval. The first can reverse a controller's steering decision.

**Fix:** Preserve headings already in `[−π, π)` exactly. Reduce other headings modulo `2π` before applying the boundary adjustment, with exact `+π` mapping to `−π`. Add tests immediately to either side of both endpoints.

The coincident-point check is correct, including signed zero and adjacent representable coordinates.

The wrap implementation is shared with simulation movement, so verify the replay consequences of changing it. I would settle this before the checkpoint 3 team migration.

## H5 — Non-blocking — Cell bounds and membership disagree on fractional field dimensions

`crates/krobots-api/src/sensing.rs:187–225`  
`crates/krobots-api/src/helpers.rs:81–122`

The helpers work on Crossroads and correctly distinguish closed rectangle geometry from cell membership.

There is a reproducible rounding case for another legal field width. With `W = 1400.1`, column 3's calculated minimum x coordinate is `1050.0749999999998`. Passing that coordinate back through `BroadcastCell::of` evaluates `4x/W` as `2.9999999999999996`, assigning column 2.

The existing tests use dimensions whose quarter divisions are exact.

**Fix:** Use the same calculated internal boundaries for both operations. Determine membership by comparing against those boundaries, with equality assigned to the right or lower cell. Test fractional dimensions and the immediately adjacent representable coordinates.

**Ref §2, add after T11**

> For floating-point evaluation, calculate each internal division once as the corresponding cell boundary. A coordinate equal to that calculated boundary belongs to the cell on its right or below it. Use the same boundaries for cell membership and cell bounds, without a geometric tolerance.

## H6 — Non-blocking — The input tests leave some of their claims untested

`crates/krobots-sim/src/segment/program_tests.rs:159–190, 215–244`

The structured test verifies the first team's designs and schedule well. Three improvements would make it substantially harder for an incorrect implementation to pass.

- Compare every roster pad directly against the corresponding independently selected field gate's ordered pads. At present the roster and friendly reports could agree on the same incorrect pad.
- Assert nonempty construction and execution records for the second team before using `.all()`. Assert its own roster and gate information too.
- Change an undiscovered obstacle and an opposing roster while keeping permitted observations identical. The current disclosure test changes identities and the seed while leaving the actual field geometry and rosters unchanged. An accidentally published obstacle list or opposing design list would survive that comparison.

Retain the existing `Debug` comparison. It is useful for detecting newly introduced hidden fields.

When the random service lands, compare the observation and construction inputs separately from permitted random draws.

## H7 — Non-blocking — The build identification watcher misses the new crate

`crates/krobots-run/build.rs:28–36`

Sprint 005 added `krobots-teams/src` to the paths that trigger recalculation of the recorded build identifier. The new API crate needs the same treatment.

An uncommitted API-only change can otherwise rebuild game behaviour while leaving the runner's previous clean build identifier in place.

**Fix:** Add `../krobots-api/src` to the watched paths. Include its manifest as well. Cheap enough to do now.

## H8 — Non-blocking — Construction inputs deserve one explicit sentence

`crates/krobots-api/src/program.rs:67–84`  
`reference-config.md:657–659`

I accept the builder's reading. `UnitSetup` supplies the team's own complete built roster, its permitted arena information and the public mechanics. These are all static inputs the controller will receive anyway.

T3 currently says construction is deterministic from the program, its parameters and permitted roster information. Read literally, that list omits the arena and mechanics.

**Ref §6, replace the final paragraph of T3**

> Program and controller construction must be deterministic from the fixed team program, its parameters, the team's permitted roster and deployment information, the starting field information specified in ruleset §2 and the public mechanics specified in ruleset §6.2. Construction supplies no dynamic observation, private random draw or additional communication channel.

## Checkpoint 2 implications

The extraction is otherwise a good foundation. I would preserve these distinctions in the next build.

- **Coach view.** Construct a separate `CoachView` from the existing shared inputs. It should have no `OwnUnit`, private firing results or per-controller refusal notices. Do not manufacture a dummy unit to reuse `View`.
- **Standing orders.** Store them by roster position in `TeamRun`, alongside `entries`. The deployed `Unit` collection cannot represent waiting units.
- **Random service.** Keep the implementation in the simulator. Expose a narrow borrowed draw interface in the API, separate from the `Copy + Debug` observation structure. Do not expose stream state through formatting or cloning.
- **Draw records.** Since Ken now requires every draw to be logged, canonicalize the records independently of callback execution order. Record whether the returned value was an integer or a unit-interval draw so its exact interpretation survives replay.
- **Coach period.** `crates/krobots-sim/src/unit.rs:219–230` still validates the segment and broadcast periods without checking `coach_period`. Reject zero when implementing the scheduler, as required by T1.
- **Spec units.** Preserve the temporary scout exception documented in the sprint record. When implementing the permanent distinction, remember that the Trooper runs team-written code and is eligible for a private stream. `UnitKind::is_standard()` is too broad for deciding that.

The shared `Mechanics` object, immutable roster entries and separation between `Picture` and the engine's `TeamPicture` are sound. I found no reason to change the crate architecture or the agreed observation permissions.

This was a read-only source review with an independent Cargo metadata check and numerical checks. I did not rerun the build gate.

Fix H1 before proceeding. The remaining findings can be carried into the sprint's subsequent checkpoints.

CHECKPOINT 1: FIX FIRST