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

### Checkpoint 1 review

The overseer and Astra reviewed checkpoint 1 (commit 7212fdb, handoff
korg:5610) and answered PROCEED (handoff korg:5611; Astra's reply and
the brief she was given are kept as
`sprints/planning/ruleset/reviews/s008-cp1-astra.md` and
`s008-cp1-brief.md`). The three readings were confirmed. Six findings,
D1 to D6, and the friendly-involvement tests were folded into
checkpoint 2, along with one council clarification.

#### Awaiting Ken's review

- **Ruleset §3.1, v12 [council]**, added verbatim and marked as such:
  "Diagnostic admission applies to the entire segment. A diagnostic
  segment produces no official score or placement result, regardless of
  the rosters entered. All other entry and field validity requirements
  still apply." It is what the build already did. Ken has not ruled on it.

### Checkpoint 2: everything else

#### What was built

- **Statistics (§9.5).** `Metrics::eliminations` (per gate: tick,
  `Unarmed { units, value }`, `friendly`) is filled in step 7 of the
  elimination tick, and `Metrics::unarmed_at_end` (per gate) when the
  ending is recorded, after the final combat. Both are hashed and are
  `BTreeMap`s keyed by gate. Unarmed value is exact (`Credit`): a waiting
  unit's price, a deployed unit's `Ledger::unawarded`, nothing for a
  disabled one. Friendly involvement is any valid own-team lob hit on the
  tick on an own armed unit disabled on that tick.
- **Runner.** `Match::diagnostic` and `--diagnostic`. Unarmed wall without
  the flag is refused with the reason and the flag's name, and `--help`
  marks it "diagnostic only". `Status` (failed, diagnostic, unscored,
  unfinished, official, in that precedence) labels the report's `score:`
  line and the result log, both taken from the segment (D3). The report
  has one `elimination gate …` line per elimination and an `unarmed at end
  gate …` line per team. The JSON Lines log gains `"result"` and
  `"diagnostic"` in the header, and after the orders one `elimination`
  line per elimination, one `ending` line (reason, ticks, firing closure,
  contenders, the survivor's bonus and standing) and one `team_end` line
  per team, values as exact fractions.
- **Viewer.** `--diagnostic` as the runner. The ending line says
  "(diagnostic: no official result)".
- **Versions (D6).** `RULES_VERSION` `draft-12`, `CONFIG_VERSION` `ref-11`,
  with their tests in `krobots-sim/src/lib.rs` and
  `krobots-run/tests/records.rs`.
- **Docs.** Each of the ruleset and the reference configuration had one
  stale header sentence ("armed contention … is still to be built"). Both
  now say the simulator implements draft v12 and ref-11. CLAUDE.md and the
  roadmap are updated.

#### D1 to D6

| Finding | What was done | Test |
| --- | --- | --- |
| D1 no-new-observation misses the coach | Gate 1's index-23 position, which deploys on tick 46, is armed in one run and unarmed in the other. Every input of gates 2 and 3 is compared through tick 45, with coach calls on 0, 20 and 40 asserted, different elimination states, and firing open in both. | `contention_tests::no_program_observes_an_elimination_or_the_contender_count` |
| D2a eliminated team in a continuing three-team segment | Observable (in gate 3's picture, active, after elimination), obstructs (a driver stops at contact without pushing it), yields ordinary credit on the last tick. Unarmed value at end = value at elimination − exactly the credit earned. | `contention_tests::an_eliminated_teams_unarmed_units_stay_in_play_in_a_continuing_segment` |
| D2b sole survivor loses on points, through closure | Built from lobs and played through closure. The survivor gets `min(B, 2H)` and scores less. | `contention_tests::the_sole_armed_survivor_takes_the_bonus_and_still_loses_on_points` |
| D3 diagnostic labelling | `Status` derived from the segment, with failure first. Unfinished is distinct from official. A diagnostic run is tested with two armed entries and with Unarmed wall, and its records are byte-identical under team, unit, gate and obstacle reordering. | `krobots-run/tests/diagnostic.rs` (4 tests); `scene::tests::a_diagnostic_ending_is_labelled` |
| D4 contention_tests gaps | Restored `last_score_change == None` and `assert_units_reconcile`. Gate 1's emitters are made unready and its energy emptied for the whole segment, so the no-fire test now catches classification by readiness. The credit map must hold both gates before its values are tested. | `two_armed_teams_that_never_fire_contend_to_the_limit`, `diagnostic_zero_and_one_contender_starts` |
| D5 one-tick Armed wall | Competitive, on Crossroads, one tick: Armed wall contends with its weapon still waiting, and no bonus is paid. Position 23 deploys on tick 46, not 45. | `contention_tests::armed_wall_contends_on_a_one_tick_segment_with_its_weapon_still_waiting` |
| D6 versions | `draft-12` / `ref-11`, and both assertions. | `lib.rs` version test, `records.rs` header test |

Friendly involvement:
`contention_tests::friendly_involvement_is_any_armed_unit_finished_by_its_own_team_on_the_tick`.
It has five cases (a sixth was added after the checkpoint 2 review, E2),
each played with the teams listed both ways (same metrics and hash):

1. own finish of one armed unit while the other falls to hostile fire
   (true);
2. hostile only (false);
3. a simultaneous own and hostile finish of the same unit (true);
4. an own finish on an earlier tick (false);
5. an own hit on its unarmed unit on the elimination tick (false).

Exact values are checked as `Credit` in metrics and hash, and as fraction
strings in the log. "Invalid hits do not count" cannot change an outcome:
the only invalid hit is on a stunned unit in grace, which cannot be
disabled that tick. The predicate keeps the check anyway, and a mutation
that drops it survives.

#### Astra's regression cases

From her ken-notes-1 review of proposal B
(`sprints/planning/scout-controller/reviews/ken-notes-1-astra.md`):

| # | Case | Test | Wrong implementation it catches |
| --- | --- | --- | --- |
| 1 | Waiting armed vs waiting unarmed | `a_waiting_armed_unit_keeps_contention_and_a_waiting_unarmed_one_does_not` | "any waiting position counts"; waiting positions not counted (both mutations) |
| 2 | Protected armed counts, protected scout does not | `a_protected_armed_unit_counts_and_a_protected_scout_does_not` | protected excluded (mutation); any active unit counted |
| 3 | Stunned beyond the limit, armed vs unarmed | `an_armed_unit_stunned_beyond_the_limit_counts_and_an_unarmed_one_does_not` | only active units counted (mutation); any stunned unit counted |
| 4 | Two teams lose their last weapons together, scouts alive | `two_teams_lose_their_last_weapons_together_while_their_scouts_live` | unarmed units counted (mutation); order-dependent elimination |
| 5 | Eliminated team's unarmed units in a continuing three-team segment | `an_eliminated_teams_unarmed_units_stay_in_play_in_a_continuing_segment` | units removed, hidden, non-blocking or untargetable after elimination; an award for unarmed units left; value at end from the price (mutation) or before the last combat |
| 6 | Eliminated team's outstanding lob removes the last armed unit | `scoring_tests::an_eliminated_teams_lob_can_deny_the_bonus` (existing) | lobs of an eliminated team dropped; the bonus paid to a team disabled after closure |
| 7 | Sole armed survivor loses on points | `the_sole_armed_survivor_takes_the_bonus_and_still_loses_on_points` | closure waiting for the leader; the bonus withheld from a trailing contender; friendly flag from earlier ticks (mutation) |
| 8 | Diagnostic zero- and one-contender starts | `diagnostic_zero_and_one_contender_starts` | pre-tick termination; missing zero bonus; a bonus with no contender; `FiringClosed` over `TickLimit` on one tick; wrong elimination value |
| 9 | Two armed teams never fire, to the limit | `two_armed_teams_that_never_fire_contend_to_the_limit` | contention by intent, shots fired, readiness or energy |
| 10 | Score, eliminations, records and hash survive shuffle and reversal | `replay::scored_segments_between_the_fighting_teams_ignore_every_order` (now also compares the JSON Lines byte for byte), `contention_does_not_depend_on_unit_order`, `diagnostic.rs` reordering, the friendly test's both-ways play | any dependence on team, unit, gate or obstacle order |

Mutations run at checkpoint 2, one at a time, each restored and checked
with `git diff --stat`:

| Mutation | Result |
| --- | --- |
| friendly flag from a hit on any tick up to the elimination tick | caught (D2b test) |
| friendly flag ignoring whether the unit was disabled | caught (3 tests) |
| deployed unarmed value = price instead of the ledger | caught (D2a test) |
| every coach skipped once any team is out of contention | caught (D1 test) |
| friendly flag ignoring `valid` | survives (see above: cannot change an outcome) |

#### What moved

- **Correction to checkpoint 1's note.** Seed 19 does not reduce Scout net
  to scouts: every unit of Scout net is disabled. The scored replay test
  now uses **seed 12**. There, Scout net loses its last weapon on tick
  3784 with six scouts in play, firing closes, and the segment ends after
  3798 once the lobs in flight have landed. The test asserts that the
  loser's remaining units are all unarmed, that the elimination record
  counts them, and that the report has the elimination line. Seed 19
  stays as the tick-limit test's fixture.
- `program_tests`' `Log` and `recording` are `pub(super)` for D1 and D5.

#### Decide-with-council

None at checkpoint 2.

#### Repaired in passing

- The checkpoint 1 record's claim about seed 19 (above).

Gate: `just check` green, **526 tests** (515 at checkpoint 1, plus 5 in
`contention_tests`, 4 in `krobots-run/tests/diagnostic.rs` and 2 in the
viewer).

### Checkpoint 2 review

Astra answered CLEAR, with four test should-fixes, and the overseer's
gate run on 1a59754 was green. Her reply and brief are kept as
`sprints/planning/ruleset/reviews/s008-cp2-astra.md` and
`s008-cp2-brief.md`. All four are fixed in one commit:

- **E1.** The D1 test discarded gate 1's own log, so a build that skipped
  only the eliminated team's coach would have passed. The checkpoint 2
  mutation table overstated this: the mutation run there skipped every
  coach once any team was out, not just the eliminated one. The test now
  asserts gate 1's coach calls on ticks 0, 20 and 40 in both runs. The
  narrower mutation, skipping only an out-of-contention team's coach, now
  fails it.
- **E2.** The fifth friendly case never disabled the unarmed unit. A sixth
  case does: C is stunned on 5, then on 65 gate 1's own lob disables C
  while hostile fire disables A and B. The test expects `friendly == false`
  and no unarmed units left. A mutation that drops the armed-target
  condition from the friendly predicate fails it.
- **E3.** A new test,
  `contention_tests::the_state_hash_covers_every_elimination_statistic`,
  changes each field of both §9.5 maps one at a time and checks that the
  hash changes. Each field is changed by a half where it is a value.
  Mutations that each remove one piece from `Metrics::hash_into`, the
  `Unarmed` and `Elimination` hashes included, each fail it:
  - the eliminations map;
  - the unarmed-at-end map;
  - the friendly flag;
  - the unarmed value.

  `diagnostic.rs` also gains
  `the_result_log_writes_credit_as_exact_fractions`. It checks that seed
  12's survivor credits are written as `"1579/2"` (before the first
  elimination) and `"159/2"` (on that tick).
- **E4.** The scored replay test's doc comment named seed 19; it now says
  seed 12. The test asserts the elimination record directly: gate 2, tick
  3784, six unarmed units worth 120.

Gate: `just check` green, **528 tests**.
