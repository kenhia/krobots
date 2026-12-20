# 008 — Armed contention (ruleset v12, ref-11)

korg proposal 5609, work item 5600. Branch `008-armed-contention`.
Overseen sprint: Opus implements as a background subagent, unattended; the
overseer and Astra review at each of two checkpoints, and the ship waits
for the overseer's clearance.

## Goal

Build Ken's rulings of 2026-12-20 as the council wrote them (ruleset v12
§3.1, §9.5, §9.6, §10.3; ref-11 §2.1, §9.5):

- a unit is **armed** if its built design has an emitter, whatever its
  energy, readiness or intent;
- a team is **in contention** only while it has an armed unit that is
  active (protected included), stunned with a scheduled reboot, or waiting
  to deploy; unarmed units never count;
- firing **closes** when at most one team is in contention, whatever the
  scores; the sole contender gets the existing `min(B, 2 × H)` and can
  still lose on points; nothing is paid for unarmed units left;
- a **competitive entry** needs one armed unit, enforced at admission; an
  explicit **diagnostic path** keeps entirely unarmed rosters playable and
  never produces an official result;
- **Armed wall** joins the reference opponents and Unarmed wall becomes
  diagnostic;
- the §9.5 elimination **statistics**, order-independent, in the result,
  metrics, JSON Lines and replay comparison;
- **no new observation**: no program learns of an elimination or the
  contender count through a new field;
- versions `draft-12` / `ref-11`.

Two checkpoints: (1) design and contract, with the armed predicate,
`contenders()` and admission built; (2) everything else.

**Not in this sprint:** the scout controller's behaviour (`scout-1` is
unchanged), the bench (§11.1 is text only), work items 5606 and 5574.

## Premise check (start of sprint)

- 5600: premise holds. `Segment::contenders()` counted a team with any
  roster position not yet deployed (`deployed < roster.len()`) or any
  deployed unit not disabled, so a team reduced to scouts stayed in
  contention; `Segment::new` admitted any legal roster, Unarmed wall
  included; `reference::rosters()` had no Armed wall; the versions were
  `draft-11` / `ref-11-scout`.

## Log

### Checkpoint 1: design and contract

#### Where contention, elimination, closure, the bonus and admission live

Every place each is computed or recorded, and what changes there.

| # | Where | What it does today | Change | When |
| --- | --- | --- | --- | --- |
| 1 | `krobots-sim/src/contention.rs` (new) | — | `armed(spec)` = `!spec.emitters.is_empty()`; `has_armed_unit(units)`; `Admission { Competitive, Diagnostic }` | cp1, done |
| 2 | `Segment::contenders()` (`segment.rs`) | any waiting position or undisabled unit | per roster position: armed, and waiting (read from the built spec) or deployed and not disabled | cp1, done |
| 3 | `Segment::build` (`segment.rs`) | builds and checks rosters | competitive admission after every roster is built: `SetupError::NoArmedUnit { gates }`, every unarmed entry's gate in gate order | cp1, done |
| 4 | `Segment::diagnostic`, `is_diagnostic`, `scored`, `state_hash` | — | the diagnostic path: same rules, field and roster checks, no armed-unit check; `scored()` false whatever the rosters; the flag is hashed | cp1, done |
| 5 | step 7 (`Segment::step`): `TeamTally::eliminated_on`, `Metrics::first_elimination`, `credit_at_first_elimination` | first tick a team is not in `contenders()` | unchanged code, now armed contention; the §9.5 elimination record is added at the same point | cp2 |
| 6 | step 7: `firing_closed` and `Refusal::FiringClosed` in the firing checks | closes when `contenders().len() <= 1` | unchanged code | — |
| 7 | step 7: `Ending` and `scoring::survivor_bonus` | bonus `min(B, 2 × H)` when exactly one contender; `Some((g, 0))` for zero credit | unchanged (v12 keeps the formula and the recorded zero bonus) | — |
| 8 | `Metrics` (`metrics.rs`) | team and unit tallies, `first_elimination`, `credit_at_first_elimination` | add `eliminations` (per gate) and `unarmed_at_end` (per gate), hashed, so the replay comparison (`assert_same` compares `metrics()`) covers them | cp2 |
| 9 | `krobots-run` `report_with` (`lib.rs`) | `score:`, `ending:`, per-team `eliminated`, `first elimination`, `survivor gate …` lines | `score: diagnostic (…)`; one line per elimination; unarmed value at end per team | cp2 |
| 10 | `krobots-run` `setup`, `Match`, `main.rs` | always `Segment::new`; Unarmed wall now refused there | `Match::diagnostic` and `--diagnostic` choose `Segment::diagnostic`; refusing Unarmed wall without it names the flag; `--help` marks Unarmed wall "diagnostic only" | cp2 |
| 11 | `krobots-run` `records.rs` (JSON Lines) | header, draws, orders | header gains `"diagnostic"` and the result status; one `elimination` line per elimination and one `team_end` line per team | cp2 |
| 12 | `krobots-shell` (`main.rs`, `options.rs`, `scene.rs`) | `setup()`, roster names, `ending_line` "(unscored)" | `--diagnostic` as the runner; "(diagnostic)" in the ending line | cp2 |
| 13 | `reference.rs` | eight rosters, Unarmed wall last | Armed wall (23 Minimum units then 1 Minimum armed, 927) after Full mixed, then Unarmed wall; `is_diagnostic(name)` | cp1, done |
| 14 | `RULES_VERSION`, `CONFIG_VERSION` (`krobots-api`) and their test | `draft-11`, `ref-11-scout` | `draft-12`, `ref-11` once the whole of v12 is in (Astra, ken-notes-2 review: the complete pairing is reserved for the build with both changes) | cp2 |

`Segment::new_unvalidated` (tests only) admits competitively like `new`;
`Segment::diagnostic_unvalidated` is its diagnostic twin.

#### The diagnostic path

A run is diagnostic because the caller chose `Segment::diagnostic` (the
runner's and viewer's `--diagnostic`), not because of what its rosters
hold: explicit, as Astra's scope asks. Its rosters may be entirely
unarmed; every other check stands (rules data, field validity, roster
legality, gate fit). It plays the ordinary tick sequence, so a zero- or
one-contender start closes firing in step 7 of tick 0 and ends after it.
It may not output an official result: `Segment::scored()` is false, the
report's `score:` line will say `diagnostic (non-competitive: no official
result)`, and the JSON Lines header will carry `"diagnostic":true`. Its
statistics are still recorded. The flag is in the state hash.

#### The statistics, as read

From ruleset v12 §9.5 ([agreed] for the elimination tick, [council] for
the rest). All are taken in step 7, after the tick's combat has been
combined, for every team together, keyed by gate.

- **Elimination tick:** the first tick whose step 7 finds the team out of
  contention. Elimination is permanent (nothing a team still has can become
  armed, and a disabled unit never returns), so each team has at most one.
- **Unarmed units at elimination:** the team's roster positions whose
  design is unarmed and which are waiting, or deployed and active
  (protected included) or stunned; disabled ones excluded. Their count,
  and the sum of their exact remaining unawarded values: a deployed unit's
  ledger (`Ledger::unawarded`), a waiting unit's full purchase price.
- **Friendly involvement:** true when a valid lob hit on the elimination
  tick, fired by the eliminated team, struck one of its own armed units
  that was disabled on that tick. Hostile hits on the same unit on the same
  tick do not change it ("Include simultaneous hostile and friendly
  finishes"). Beam fouls and invalid hits never count. A team that started
  with no armed unit (only possible in a diagnostic run) has none.
- **At segment end,** for every team: the same unarmed count and value,
  measured when the ending is recorded, after the final combat resolution
  and before anything is discarded. Recorded apart from the score.
- **Sole survivor:** unchanged from v10: its gross hostile credit through
  the tick before the first elimination and on that tick
  (`credit_at_first_elimination`; zero before a tick-0 elimination), and
  whether it loses on points (another team's final raw score strictly
  greater) or ties for the highest (`survivor_standing`).

None depends on the order of teams, units or hits: each is a function of
one team's roster positions and the tick's canonically sorted hit and life
records.

#### No new observation

No field is added to `View`, `CoachView`, `UnitSetup` or `CoachSetup`. The
cp2 test will hold it: three teams, where gate 1's second roster position
(waiting, invisible to opponents behind its closed pad) is a Minimum armed
in one run and a Minimum unit in the other, so gate 1 is eliminated on
tick 0 in one run only; every input gates 2 and 3 receive (the `Debug` of
every setup and view, as `program_tests` does) must be identical until
that unit deploys.

#### Decide-with-council

None found. The full read turned up no passage that has to be guessed and
no two that conflict once v12 governs. Readings stated above for the
overseer to check: a run, not an entry, is diagnostic; Armed wall deploys
in its table order (the armed unit last); friendly involvement is the
eliminated team's own valid lob hit on its own armed unit disabled that
tick.

#### Built at checkpoint 1, and what each test catches

`crates/krobots-sim/src/segment/contention_tests.rs` and
`crates/krobots-sim/src/contention.rs`. Five mutations of `contenders()`
and admission were applied one at a time (unarmed units counted, waiting
positions not counted, stunned units not counted, protected units not
counted, admission switched off) and each made the tests marked "mutation
failed it" fail; the other entries are what the assertions are written to
catch, not mutation-run:

| Test | Wrong implementation it catches (mutation run) |
| --- | --- |
| `armed_is_having_an_emitter` | a predicate on state or kind rather than the emitter list (the Trooper armed, the scout and Minimum unit not, lob-only armed) |
| `only_unarmed_wall_fails_the_competitive_entry_requirement` | Armed wall or another reference roster refused, Unarmed wall admitted |
| `a_waiting_armed_unit_keeps_contention_and_a_waiting_unarmed_one_does_not` | the v10 "any waiting position counts"; waiting positions not counted at all (both mutations failed it) |
| `a_protected_armed_unit_counts_and_a_protected_scout_does_not` | protected units excluded (mutation failed it); any active unit counted |
| `an_armed_unit_stunned_beyond_the_limit_counts_and_an_unarmed_one_does_not` | only active units counted (mutation failed it); any stunned unit counted |
| `two_teams_lose_their_last_weapons_together_while_their_scouts_live` | unarmed units counted (mutation failed it); order-dependent elimination (teams listed both ways, same ending and hash) |
| `two_armed_teams_that_never_fire_contend_to_the_limit` | contention by intent, readiness or shots fired |
| `diagnostic_zero_and_one_contender_starts` | a pre-tick termination; no recorded zero bonus; a bonus with no contender; `FiringClosed` overriding `TickLimit` on a one-tick segment; waiting positions not counted (mutation failed it) |
| `competitive_admission_needs_an_armed_unit_and_diagnostic_runs_are_never_official` | admission switched off (mutation failed it); enforcement at roster build; a refusal naming the first-listed entry; a diagnostic path that skips field or roster checks; a diagnostic run passing as official or hashing like a competitive one |
| `contention_does_not_depend_on_unit_order` | a `contenders()` sensitive to the engine's unit order (units permuted before every tick, contenders and hash compared) |

The v10 test "two unarmed teams play to the limit" is gone: v12 reverses
it, and `two_armed_teams_that_never_fire_contend_to_the_limit` stands in
its place.

#### What moved

- **Replay fixture.** Seed 11 (Wanderer, Balanced, against Hunter, Scout
  net) now ends after tick 4015 instead of 4156: Scout net is out of
  contention once its armed units are gone, with scouts still active. The
  tick-limit test needs an early ending after tick 4125, so both tests now
  use seed 19 (ends after tick 4378, Scout net reduced to scouts). Of seeds
  1 to 24, 3, 10, 11, 12, 13, 18, 19, 20 and 22 end early. Seed 1 still
  plays to the limit.
- `program_tests`' disclosure test used Unarmed wall as "another opposing
  roster"; it now uses Armed wall (the point is a different opponent, and
  Unarmed wall is no longer a competitive entry).
- `every_unit_keeps_its_own_requests_and_refusals`' idle opponent is a
  Minimum armed instead of a Minimum unit, so the entry is admitted.

Gate: `just check` green, 515 tests (506 at the end of sprint 007, plus
10, less the reversed v10 test).
