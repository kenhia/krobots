## Verdict

One blocking finding remains in J1. A failed team factory can be invoked again during simultaneous deployment. The ordinary ref-10 deployment interval conceals it.

The coach, orders, random streams and Hunter implementation otherwise look sound.

## Checkpoint 2 fixes

| Finding | Verdict | Verification |
|---|---|---|
| J1 | **Partly** | Identification and replay declarations are guarded and cached. Inspection no longer calls team code. The requested panic tests pass. One factory re-entry remains, K1. |
| J2 | **Fixed** | Every draw contributes its number, tick, kind and word to the stream digest. Streams are hashed in entrant and role order. Equal-counter tests distinguish both timing and kind. |
| J3 | **Fixed with residue** | JSON Lines contains individual draws and replacements, refusal diagnostics and exact floating-point bits. One malformed integer representation needs attention, K2. |
| J4 | **Fixed** | Diagnostic equality compares coordinate bits, including retained orders, NaN payloads and signed zeros. Gameplay equality is unchanged. |
| J5 | **Fixed** | Failure selection is phase-local and deterministic. Deployment-tick failure and simultaneous reordered failures are tested. |
| J6 | **Fixed** | Disablement clears pending notices. Subsequent refusals remain recorded and counted without creating another notice. |
| J7 | **Substantially fixed** | All requested scenarios have been added. The scored fairness fixture now exercises real coached combat. Two assertions could still be strengthened, K3. |
| J8 | **Fixed** | The API documents the combined implementation version and separately recorded fixed parameters. The existing entry parameters are accounted for. |

I also compared the eight authorized rule additions against the saved checkpoint 2 review and korg:5591. All eight match word for word after joining wrapped lines. The ruleset gained 28 lines and the reference configuration gained 16. Neither document lost a line or had another passage changed.

## Findings

### K1 — Blocking — A failed team factory can be re-entered

`crates/krobots-sim/src/segment.rs:1119–1135`  
`crates/krobots-sim/src/deployment.rs:78–79`  
`crates/krobots-sim/src/unit.rs:251–254`

The controller construction loop handles a factory panic by recording the failure and executing `continue`. That advances to the next deployment slot of the same team.

The configuration accepts a deployment interval of zero. Several existing simulator tests use it. Under that configuration, two or more controllers can be due from the same factory on one tick.

Suppose position 0's construction panics. Position 1's construction then calls `controller()` on the same `TeamProgram` object which just failed.

This violates the explicit J1 requirement never to re-enter a failed program. `catch_unwind` does not guarantee that the factory's internal state remains usable.

**Fix.** After a `BuildController` panic, stop invoking that team's factory for the remainder of the phase. Continue collecting failures from independent team factories. Deployment slots are already in roster order, so the first failed construction for that team is its lowest failing position.

A failed declaration on a newly constructed controller is a different case. The controller and its factory are separate objects.

Add a test with interval zero, at least two units per team and a factory that records every construction attempt and marks itself failed on the first. Assert that the failed factory is called exactly once, the other factory still receives its due calls, no deployment is committed, and reversing team storage preserves the failure and hash.

**Ruleset §8, clarify J5**

> Finish collecting outcomes from independent programs in the failing phase. Once a program instance has failed, do not invoke it again, including for another construction operation in that phase.

The ordinary two-tick reference interval is unaffected. I would still fix this before merging because the failure contract is an explicit acceptance criterion and the repair is small.

### K2 — Non-blocking — One refused target can lose integer precision in JSON readers

`crates/krobots-run/src/records.rs:16–22, 68–75`  
`crates/krobots-api/src/orders.rs:86–92`

The serializer carefully protects 64-bit draw words, entrant identities and draw numbers. `Target::Friend(k)` is an exception. Its `usize` is emitted as an ordinary JSON number.

A legal friendly roster position is small. A refused submission can contain any `usize`, including `9007199254740993` on this build. A conventional double-based JSON reader converts that to `9007199254740992`. I verified that conversion independently.

The textual JSON retains the original digits, so the underlying simulator record remains intact. The format nevertheless breaks its own promise that 64-bit quantities survive common JSON readers exactly.

**Fix.** Encode the friendly target index as a decimal string consistently, including in attempted and retained orders. Add a refused-target test using a value above `2^53` on 64-bit builds.

I would do this alongside K1, before anyone writes a reader for the new format.

### K3 — Non-blocking — Two test claims remain stronger than their assertions

`crates/krobots-sim/src/segment/coach_tests.rs:858–876`  
`crates/krobots-run/tests/records.rs:143–179`  
`crates/krobots-run/tests/replay.rs:38–83`

**Reboot results.** The strengthened test now checks both controller portions. However, the pre-stun request and every subsequent request produce the same `NoSuchEmitter` refusal. A stale result supplied again instead of the latest one would satisfy those assertions.

Use distinguishable submissions on the stun and reboot ticks, then issue no request on the following tick. Require the corresponding three distinct result lists in both portions. The older firing tests already give some independent protection here.

**JSON completeness.** The records test matches every draw thoroughly. For orders, the final loop checks tick, gate, position and acceptance, with individual payload checks on selected records. It does not reconstruct and compare every submitted and retained order. Nor does it compare the serialized output byte for byte under reorderings.

Add enemy, friendly and point targets, `GoTo`, a refused `GoTo`, and a reordered run. Compare every field and require equal JSON Lines output for equivalent executions.

The fairness test itself now covers the gameplay and replay outcomes I wanted. Its description should be precise about commands, as discussed below.

### K4 — Non-blocking — Correct the manager instructions on firing results and scout inputs

`crates/krobots-teams/README.md:68–74, 103–106, 151–165, 187–202`

Four small adjustments would make this a more reliable reference.

**Firing results.** “Last tick's firing results” is wrong after a stun. Replace it with:

> The controller receives the firing-request results from its previous execution, in request order. A stun preserves undelivered results until reboot. These results describe acceptance or refusal only. They do not reveal whether a shot hit anything.

**Fixed scout.** “The scout acts on its scout order alone” can be read as denying its observations. Replace the final sentence of the scout paragraph with:

> From sprint 007 the simulator supplies the fixed scout controller. It uses its permitted observations and its scout order, makes no random decisions, and receives no other team-program input.

**Boundary tests.** The dependency checks moved to `crates/krobots-run/tests/boundary.rs` under H3. The teams crate's `src/boundary.rs` holds the negative compilation examples. Name both locations.

**Replay guarantee.** Change “the final state hash proves it” to:

> The final state hash is a deterministic comparison of the recorded simulation state, including the private state each program declares.

An incomplete declaration remains possible in native pre-league code. The manager's duty to declare state is important enough to avoid implying that a matching hash proves compliance.

### K5 — Non-blocking — Hunter's README misstates two targeting behaviours

`crates/krobots-teams/src/internal/hunter/README.md:60, 85–103`  
`crates/krobots-teams/src/internal/hunter/controller.rs:263–288, 305–336`

Disabled teammates cannot still be in the way. A disabled marker blocks nothing. A stunned teammate can block a beam.

The controller also prioritizes the designated contact among suitable targets. Visibility alone does not guarantee that it fires at that contact. Beam clearance, range and lob lead-point range all affect selection.

**Replace the relevant descriptions with:**

> The order's enemy target has priority among visible targets suitable for the emitter.

> Hunter checks active teammates' reported positions before requesting a beam. It can still foul a stunned teammate, whose current position is absent from the friendly report. Disabled markers block nothing. Hunter does not check a lob's landing point for teammates.

There is a related omission in Wanderer's README at lines 51–53. Even a controller reading `view.results` would learn only whether its request was accepted. Hit information comes through the ordinary shared observations and hit reports.

None of these requires a tactical change.

### K6 — Non-blocking — The sprint account overstates three properties

`sprints/006-coach-and-orders.md:445–448, 568–570, 591–599, 611–613, 678–682`

- Identification iterates `teams` in entry storage order at `segment.rs:858`. The failure selection uses the lowest gate. The call order itself is not gate order.
- `assert_same` compares resulting unit state, pictures, firing records, orders, declarations, metrics, scores and hashes. It does not compare a history of raw movement commands. Describe the comparison accordingly.
- The scripted demonstration fields Wanderer on both sides through `krobots-run/src/lib.rs:142–151`. Hunter's declarations cannot explain that fixture's changed hash. Wanderer's version change is sufficient to change the hash.

Also qualify “Unchanged in play” for Wanderer. Its steering now uses the defined coincident-point behaviour and normalized headings. The version bump is right, and its own README already acknowledges possible numerical differences.

### K7 — Non-blocking — The rule-document status headers are stale

`sprints/planning/ruleset/ruleset.md:3–12`  
`sprints/planning/reference-config/reference-config.md:3–11`

Both headers still say Ken has not ruled on the coach additions. The ruleset additionally says the simulator implements v10.

These sentences predate the reviewed changes. The builder correctly respected the instruction to make only the eight authorized additions.

Update the status headers in the next authorized documentation pass. I would use the following shared status sentence:

> Ken's rulings on the coach and orders text are recorded in `ken-on-coach-orders-text.md`. Sprint 006 implements draft v11 and ref-10, with the fixed XS spec scout controller deferred to sprint 007.

Preserve the individual decision markers.

## Hunter version 2

**Accepted as a reference team.**

I traced its persistent state and found no missing declaration.

| Program | Persistent state | Replay coverage |
|---|---|---|
| Factory | None | Stateless |
| Coach | Opening choice, pack membership, reserve membership | Declared |
| Coach | Spotter and scout membership | Determined by the immutable roster |
| Controller | Stuck counter, escape counter, escape direction | Declared |
| Random streams | Engine-owned draw positions and histories | Simulator hash and records |

The group helper satisfies Ken's request. Its membership is private coach state, its iteration follows roster order, and it fills ordinary individual replacement slots. It introduces no additional communication channel.

Hunter uses permitted observations, orders, mechanics and private draws. It retains no shared mutable state and has no dependency on the simulator, field definitions, opponent identity, host randomness or execution timing.

The opening choice uses one draw on tick 0. The escape choice uses a controller's own stream. Both are appropriate demonstrations of the interface.

The remaining tactical limitations are reasonable for a test team. In particular, prioritizing active targets, making an imperfect friendly-fire check and ignoring cooldowns are team policies. They do not warrant rule changes.

The optional feedback step and the instructions concerning other managers' source code faithfully reflect Ken's rulings.

## Fairness, versions and fixtures

The coached fighting fixture now carries the substantive weight of J7.

It requires actual coach calls, accepted replacements, coach and controller draws, Hunter firing, hostile credit for both sides, full pictures, private declarations, complete order and draw records, scoring histories and equal final hashes under reorderings.

Seed 7 exercises early termination. Seed 3 exercises the tick limit. Both remain meaningful.

Neither moved assertion was weakened.

- The 5500-tick override still requires identical actual duration, different configured limits, different broadcast counts and different hashes.
- The viewer test still requires a visible hit flash, a distant launch position and target-only framing. Changing the seed preserves its purpose.

The version constants and team versions are correct.

### Independent verification

I ran the existing checkpoint binaries read-only. All 420 non-documentation tests passed. I did not rebuild, rerun formatting or lint, or independently run the 24 documentation tests.

I reproduced all four recorded hashes using shuffle 3247 with both gate and obstacle arrays reversed.

| Fixture | Reproduced hash |
|---|---|
| Seed 7 | `0x825aa1eb3e0fd183` |
| Seed 20261219 | `0x8f18be8a0cca5fc1` |
| Seed 7, Mortar battery v Unarmed wall | `0x3f2cffe327bb834f` |
| Seed 20261219, scripted hits | `0x6d164b5bece2e18e` |

The runner identified build `0f93b1b7bd94`, draft-11 and ref-10.

I verified the JSON serializer through source inspection and its in-memory records tests. I did not create an output file. The working tree remains clean.

## Council lines

**9 — Agree**, subject to K2. JSON Lines and an explicit `--records FILE` option are appropriate. The ordinary report identifies the detailed log and explains how to obtain it. I would keep file creation opt-in.

**10 — Agree**, with the ordering correction in K6. Identification belongs at setup, and an identification panic should produce an already-failed segment with no competitive result. Treating name and version together as one identification operation is reasonable. No additional rule text is necessary.

K1 is the only merge blocker. Its repair should need a focused confirmation round, without reopening the rest of sprint 006.

SPRINT 006: FIX FIRST