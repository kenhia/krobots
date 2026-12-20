# 003 — Combat: reveals, hit reports, scoring and segment end

korg proposal 5555. Work items 5552 and 5553. Branch
`003-combat-reveals-hit-reports-scoring-segment-end`. Overseen sprint:
Claude oversees with Astra as second reviewer (opening brief, handoff
korg:5567); Opus implements as a background subagent on cleo, unattended.

Spec: [ruleset draft v10](planning/ruleset/ruleset.md) and
[reference configuration ref-9](planning/reference-config/reference-config.md),
whose "v10 [council]" and "ref-9 [council]" passages are this sprint's text,
and Astra's pre-build review S1 to S22
([sprint-003-pre-astra.md](planning/reference-config/reviews/sprint-003-pre-astra.md)).
Where a work-item body disagrees with those, the rule documents win: 5552's
body says a reveal refreshes a contact, and it does not (comment 5761,
ruleset v9 §5.3).

## Goal

Teams learn from combat: a shot gives the shooter away to nearby enemies,
and a team learns where the shot that hit one of its units came from
(5552). Then points, fouls, the last-team-standing bonus, arena broadcasts,
segment end, a second fighting test team and a scored result (5553).

## Premise check (start of sprint)

- 5552, reveals and hit reports: premise holds. `Picture` held only ordinary
  knowledge (contacts, obstacles, gates, pads); nothing in the engine
  recorded or delivered a reveal or a report. `BeamSpec` and `LobSpec`
  already carried `reveal_radius` (200, 250, 300, 500, 700 m), and
  `HitRecord::valid` and `launch_pos` were there to derive reports from.
- 5553, scoring and segment end: premise holds as far as checked.
  `Segment::finished()` tests only elapsed ticks, there is no score, no
  broadcast and no `FiringClosed` refusal. Checked in full at checkpoint 2.

## Log

### Checkpoint 1: 5552, firing reveals and hit reports

Built against ruleset v10 §5.3, §6.1, §6.2, §10.1 step 7 and §10.3, ref-9
§4.9's tolerance, and S1 to S4 with the observation parts of S21.

- **Records** (S2, S3). `sensing::FiringReveal` holds exactly the firing
  tick and the firing unit's centre at launch. `sensing::HitReport` holds
  exactly the hit unit's roster position, the impact tick, the launch tick
  and the firing unit's centre at launch. Neither carries a delivery tick:
  it is always the event tick plus one, so the records stay "exactly" what
  the text lists and the order below is unchanged by leaving it out.
- **Who gets a reveal** (S1). In step 5, before any shot is resolved, the
  engine lists the receivers: active, unprotected units, at their positions
  after movement. For each accepted shot, beam or lob, every team other
  than the firing one with a receiver whose centre is within the emitter's
  reveal radius of the firing unit's centre (inclusive, within
  `REVEAL_TOLERANCE`, 1e-9 m) gets one reveal. The set of teams is a
  `BTreeSet`, so a team with several receivers gets one, and nothing about
  which receiver saw it survives. Separate shots (two emitters on one
  unit included) give separate reveals. Outcome plays no part: edge,
  obstacle, foul, miss, hit and a lob that scatters off the field all
  reveal; a refused request launches nothing and reveals nothing; a lob
  reveals at launch only.
- **Who gets a report** (S3). In step 7, every `HitRecord` with `valid`
  set gives the target's team one report, friendly lob hits and self-hits
  included. Grace-invalid hits, fouls, misses and scripted hits give none
  (scripted hits make no record at all, S12).
- **Delivery and retention** (S4). Each team's `TeamPicture` keeps pending
  and delivered lists of each kind. Step 7 records the tick's events into
  pending, in canonical order whatever order they arrive in; step 2 of the
  next tick moves everything pending to delivered before sensing and before
  any controller runs. Delivery is per team, so it happens whether or not
  any receiving unit is still active or any controller of the team runs.
  Events of the final tick stay pending (recorded for replay, no extra
  observation step).
- **Order** (S4, S21). Reveals by firing tick, then x, then y; reports by
  impact tick, launch tick, x, y, then roster position. Since everything
  delivered on a tick was recorded on the tick before, appending each
  delivery keeps a history ordered by delivery tick first, as v10 §6.1
  says. Identical records are kept as separate entries. The engine's
  `HitRecord` order (firing gate and roster first) never reaches a team.
- **The picture a controller sees.** `Picture` gains `reveals` and
  `hit_reports`. The view is no longer rebuilt from scratch every tick:
  `TeamPicture::refresh_view` rebuilds the ordinary parts and appends only
  the new tail of each history, so a long segment does not copy its whole
  combat history every tick (S4's request).
- **Room for checkpoint 2.** Team labels already live in one place,
  `TeamPicture::labels`; broadcast-driven label assignment (S15) will be a
  second way into that same map, not a second identity system. Broadcasts
  are built and delivered within step 2 of their own tick, so they need no
  pending list: they will be a third history in `Picture`, kept the same
  way.
- **Hash** (S21). `TeamPicture::hash_into` covers pending and delivered
  reveals and reports, with lengths.
- **The result record.** `TeamSummary` and the runner's per-team line count
  the reveals and hit reports each team received. The rest of the result
  record is 5553's.

Tests (`segment/reveal_tests.rs`), each quoting its rule:

- a Trooper's B2 shooter beyond the receiver's sensors is revealed at
  190 m, exactly 250 m and 250 m + 5e-10, and not at 250 m + 2e-9 or 251 m;
  delivered on the next tick and seen by the controller then; the firing
  team gets none (5552's done-when);
- two observers of a twin-beam runner's two shots: two reveals; a team
  outside the radius and the firing team's teammate get none (S21);
- edge, foul (no report for the teammate), hit and miss (report only for
  the hit), an off-field lob (one reveal, nothing at landing) and two
  refused requests (nothing);
- a protected receiver gets nothing until its protection ends;
- a receiver stunned in step 6 keeps its reveal, which arrives while no
  controller of its team runs; a stunned receiver gets nothing; one active
  at launch and disabled from active in step 6 keeps it (S21);
- three lobs on a knot of units: one report per valid hit, identical
  reports kept twice (S21), the self-hit reported to the firing team,
  nothing for the unit hit inside grace, canonical order, the same under
  reversed entries and unit storage;
- a B3 hitting an L chassis 310 m away: a report and no reveal (S1);
- a reveal leaves ordinary contacts alone: the receiver's contact list is
  identical on every tick with the shooter firing or not (S21);
- three teams, beams and lobs: every controller's reveals, reports and
  contacts on every tick, and the final hash, are the same with entries
  reversed, unit storage shuffled every tick and the gate array reversed
  (S21's "check intermediate observations");
- a pending reveal, a pending report, a delivered reveal and a delivered
  report each change the hash alone (S21).

Mutation check: dropping the firing-team exclusion, setting the tolerance
to zero, letting stunned or protected units receive, and reporting invalid
hits each fail at least one of these tests (seen).

`krobots-run`'s whole-segment replay test now also requires both teams to
have received reveals and reports.

### Readings taken at checkpoint 1

`cargo run -p krobots-run -- --seed 20261219`, Balanced (gate 1) against
Scout net (gate 2): gate 1 received 188 reveals and 45 hit reports, gate 2
129 and 21. 344 beams fired, 61 valid beam hits; 23 lobs, 5 valid lob hits:
66 valid hits, 66 reports. Final state hash `0x8b0ad76f0c1bed98`, the same
with `--shuffle 24301`, `--reverse-gates` and `--reverse-obstacles`.
`--scripted-hits` (fire held): no reveals, no reports, hash
`0xab8dddccb7600a5e`. Hashes compare within one build only.

### For the council (checkpoint 1)

Nothing in 5552 had to be guessed. Two choices of form, not of rule, for
the reviewers to see:

- The records carry no delivery tick (above).
- `RULES_VERSION` and `CONFIG_VERSION` still say `draft-9` and `ref-8`:
  the simulator does not yet follow all of v10 and ref-9 (scoring,
  broadcasts, segment end and `FiringClosed` are checkpoint 2). They move
  when it does.

### Checkpoint 1 review (handoff korg:5569)

Astra's review (`sprint-003-cp1-astra.md`, with its brief) found nothing
blocking. Its test strengthenings landed first, in their own commit:

- **E2**: a contact established, the receiver backed out of sensor range
  but kept inside the B2 radius, a shot fired: the contact's position,
  velocity, state and tick are unchanged, and an unknown shooter's reveal
  leaves `teams_seen` alone.
- **E3**: a receiver 250.5 m from the shooter before movement and 249.5 m
  after gets a reveal, the reverse gets none, a moving shooter's launch
  position is its centre after movement, with a wall between them in one
  fixture.
- **E4**: an explicit ordering fixture with the complete expected lists
  (gate 1 firing from the larger x, gate 3 from the smaller on the same
  tick, an equal-x different-y shot, simultaneous lob reports with the
  earlier launch at the larger x), and the same combat histories on every
  tick when the hidden firing teams are exchanged. Ordinary contacts are
  left out of that comparison on purpose: which team the receiver sees
  ordinarily does change when the teams swap roles.
- **E5**: synthetic lob records name emitters their units really have (a
  twin mortar, light mortars).

E1 rode with 5553 (below).

### Checkpoint 2: 5553, scoring, broadcasts, segment end

Built against ruleset v10 §9.2, §9.3, §9.5, §9.6 and §10.3, ref-9 §2, §4.9,
§7 and §9.6, S5 to S20, the rest of S21 and S22, with handoff 5569's step-2
order.

- **Exact scores** (S8). `scoring::Credit` is `num_rational::BigRational`:
  reduced fractions of arbitrary-precision integers, so nothing rounds,
  nothing overflows and equal amounts compare equal however they were
  assembled. Display rounds to three places (`scoring::show`) and nothing
  else does. New dependencies: `num-rational`, `num-bigint`, `num-traits`,
  `num-integer` (all from the `num` project, MIT/Apache).
- **The ledger** (S5, S6). Each deployed unit carries a `scoring::Ledger`:
  unawarded value `R` (from its purchase price, so a Trooper starts at 137),
  the current life's `R₀` and `I₀`, and effective IP removed by source, for
  the life and for the segment. A source is the shot: firing gate, roster
  position, emitter, launch tick and weapon. `Ledger::resolve` takes one
  tick's valid weapon hits with the IP and life state from before combat:
  `q = p × min(I, P) / P`, `0.4 × R₀ × q / I₀` a hit, the stun's `0.1 × R₀`
  by the life's removals, and on disable `D/2` by the tick's removals (from
  active) or equally by distinct finishing team (from stun, split equally
  among a team's hits for statistics only) and `D/2` by every life's
  removals. Reboot starts a new life from what is left. Every share is
  unsigned and attributed to a source.
- **Signs and totals** (S9). After every target on the tick is resolved,
  shares are combined at once: a share to the target's own team adds to
  `F`, any other to `H` by kind (hit, stun, finish, cumulative). Each team
  keeps `H`, `F`, `Q` and `L`; raw score `H − F − Q + L`, never floored.
- **Beam fouls** (S7). Each foul takes a copy of the teammate's vitals and
  ledger from before combat, applies one hypothetical friendly lob of the
  beam's power and nothing else, and deducts 1.5 times what that pays the
  firing team. A target hit only by fouls is no longer skipped (the trap
  Astra named).
- **Closure and end** (S10, S11). `Refusal::FiringClosed` sits after the
  four malformed-request checks and before `Protected`; it is not a fault.
  In step 7, once every result for the tick is in, all teams' contention is
  decided together (an active, stunned or waiting unit counts; stunned units
  always have a reboot scheduled). At most one contender closes firing for
  good. The segment ends after the tick limit or once firing is closed and
  no lob is in flight; then exactly one contender gets `min(B, 2 × H)` with
  `B` the configured team budget. `Segment::ending()` records the reason,
  last tick, contenders and bonus; `tick()` is the number of ticks played.
  Lobs due after the limit stay in `in_flight`, unresolved.
- **Scripted hits** (S12). `Segment::scored()` is false once any scripted
  hit is added; scripted hits never enter a ledger. The runner prints
  `score: unscored` for the demonstration.
- **Broadcasts** (S13, S14, S15). `MatchParams::broadcasts_on` implements
  ref-9's schedule (7 early and 15 late for 6000 ticks; tested for an odd
  length too). In step 2, after combat delivery and ordinary sensing, the
  engine lists each team with an active unit (protected included) and the
  distinct cells of their centres (`BroadcastCell::of`, row-major), and
  every team receives it (`TeamPicture::receive_broadcast`): teams it has
  not labelled get labels in the lexicographic order of their cell lists,
  ties by the observer-local tie-break, into the same `labels` map ordinary
  sensing uses. `Picture::broadcasts` is the history, entries in label
  order. No contact is allocated.
- **Metrics** (S16 to S19, `metrics::Metrics`, collected not presented):
  first contact by unit, team and segment (`sense_with` keeps testing for
  units that have not yet made contact themselves, so the result does not
  depend on which teammate was tested first); first and last hostile tags
  inflicted and received; the last tick a net score changed through
  combat; scoreless and all-zero (in the runner); per team: requests,
  refusals by reason, beams by every ref-9 §9.6 outcome, lobs launched,
  landed, with a valid hit, valid and invalid lob hits, hostile and
  friendly hits, hits received, effective IP removed, credit by weapon; per
  unit: first contact, credit, hits; every stun with chassis, R1 count, R2,
  cause and friendly involvement, and its end, with both reboot rates; each
  team's elimination tick and the credit at the first elimination (before
  and on the tick); every accepted lob's aim class (current contact, stale
  only, none) against the step-2 picture with the blast tolerance, and the
  blind-fire tallies.
- **Hash** (S21). Every unit's ledger, every team score, the scripted flag,
  closure, ending, metrics, and each picture's broadcast history are in the
  state hash; rationals are hashed by their reduced numerator and
  denominator.
- **S22.** No conduct machinery. Nothing infers collusion or penalises
  anything; the replay record is what it was.
- **Hunter**, the second fighting program in `krobots-run` (S20: a
  genuinely different policy): it hunts as a pack toward its best evidence
  (current contact, a reveal under 120 ticks old, the latest broadcast cell
  of another team, a known gate), stops to fight inside 70% of its reach,
  holds a beam whose line passes within 12 m of a teammate, shoots active
  targets before stunned ones, leads lobs by observed velocity and lobs at
  fresh reveals it cannot see. `--program1` and `--program2` choose
  programs (`wanderer` at gate 1 and `hunter` at gate 2 by default);
  `--ticks N` plays a shorter segment.
- **The result record** (S20). The runner prints whether the score is
  official, each team's designs and prices, spend, unused budget and
  standard-unit spend, the ending (reason, last tick, ticks played, closure
  tick, contenders, bonus), each team's raw score with `H` by kind, `F`,
  `Q` and `L`, the tallies and metrics above, the reboot rates, and the
  survivor's credit at the first elimination and whether it lost or tied
  on points.
- **Versions.** `RULES_VERSION` is `draft-10` and `CONFIG_VERSION` `ref-9`;
  the `ref8()` constructors are now `ref9()`, and `MatchParams` gains the
  ref-9 §2 shares, foul multiplier, bonus multiplier and broadcast periods.

Existing tests that played on after an elimination (S12, E1) now keep
another team in contention or test the early end itself:

- `a_receiver_counts_as_it_was_at_launch` has a third team 860 m away (E1);
- `a_stationary_units_velocity_carries_no_heading` has a bystander gate 3
  700 m away (`duel_and_bystander`);
- `a_stunned_enemy_blocks_and_rolls_and_a_disabled_marker_is_ignored` gives
  gate 2 a second unit off the beam's line;
- `the_life_cycle_replays_identically_under_every_shuffle` now plays to the
  lawful end and requires it to be the early end after tick 160 (161 ticks).

New tests (`scoring.rs`, `config.rs`, `segment/scoring_tests.rs`,
`segment/reveal_tests.rs`, `krobots-run/tests/replay.rs`), each quoting its
rule:

- ruleset §9.2's worked example; S5's and S6's regressions; a stunned
  finish shared by distinct team; S7's whole table (12, 15, 0, 37.5, 52.5);
  equal amounts from different orders; the bonus cap; display rounding;
- the broadcast schedule (7 + 15, and an odd segment length);
- three teams and the target's own team on one overkill, the same under
  reversed entries and unit storage (S21);
- S6 in a segment: a disabled unit pays exactly its price;
- two beam fouls and a real hit on one target, and fouls alone, in either
  storage order (S21, S7);
- S11's table: the last opponent disabled (early end, bonus, credit at the
  first elimination), firing closed with a lob in flight and
  `FiringClosed` results, a lob due after the limit, simultaneous
  elimination with and without a lob in flight, an eliminated team's lob
  denying the bonus, a stunned survivor qualifying, two contenders at the
  limit;
- broadcasts: cells, labels by cell list against gate order, omission of a
  team with no active unit, delivery before the controllers run and to a
  team with no active unit;
- S15's identical-cells test over three layouts;
- first contact recorded for every observer, in either storage order;
- each of nine hash mutations alone (ledger, `F`, `Q`, closure, ending,
  metrics, scripted flag, a broadcast);
- scripted hits leave a segment unscored and earn nothing; C5's scored
  counterpart with real prior contributions;
- lob aim classes: current, none and stale only;
- E1's final-tick fixture: a reveal and a report from the last tick stay
  pending, are never delivered or counted, and no controller runs after it;
- in `krobots-run`: Wanderer against Hunter scored to an early end (seed 7)
  and to the tick limit (seed 20261219), each the same under every shuffle,
  with scores, ending, closure and metrics now compared too; the
  demonstration labelled unscored.

Mutation check (each fails at least one test, seen): skipping a target
hit only by fouls; ending while a lob is still in flight; dropping
friendly deductions; closing firing only at zero contenders; labelling
broadcast-discovered teams by gate number.

### Readings taken at checkpoint 2

Wanderer (Balanced, gate 1) against Hunter (Scout net, gate 2), all hashes
the same with `--shuffle 24301`, `--reverse-gates` and
`--reverse-obstacles`:

- `cargo run -p krobots-run -- --seed 20261219`: tick limit, 6000 ticks,
  both in contention, no bonus. Gate 1 raw 629.3 (H 830, F 63, Q 137.7),
  gate 2 574.4. Hash `0x7498d1accee6ca78`.
- `cargo run -p krobots-run -- --seed 7`: Scout net's last unit disabled on
  tick 2418, firing closed and the segment ended (2419 ticks). Gate 1 raw
  1888.867 (H 989, bonus 1000), gate 2 177.658. Hash `0xfb4b52815a1a40dc`.
- `cargo run -p krobots-run -- --seed 7 --gate1 "Mortar battery" --gate2
  "Unarmed wall"`: firing closed on 2780, lobs still in flight until 2814,
  2815 ticks. Gate 1 raw 1759 (H 912, F 153, bonus 1000). Hash
  `0x70d25a92f11ac497`.
- `cargo run -p krobots-run -- --seed 20261219 --scripted-hits`: unscored,
  to the limit. Hash `0x9c8d52116ebef64d`.

Hashes compare within one build only.

### For the council (checkpoint 2)

Readings taken where the text left a narrow choice; none changes a score:

- A protected unit inside a lob blast generates no hit record and contributes nothing to the hit tally. An invalid lob hit is a hit on a stunned unit inside grace.
- A share whose weights are all zero (possible only after scripted hits,
  which never enter a ledger) is not paid; the value is still used up.
  Such a segment is unscored anyway.
- "Last score change" compares each team's `H − F − Q` before and after the
  tick, so awards and deductions that cancel within a tick are no change.
- Whether a sole survivor lost or tied on points is computed by the runner
  from the final scores, not stored by the engine (it is a pure function of
  them).
- The optional targeting annotation (ref-9 §9.6) and the tournament-level
  measures (results by gate assignment, the 0/2/5/10-scout series) are not
  built: they need the tournament interface.

### Checkpoint 2 review (handoff korg:5571)

Astra's review (`sprint-003-cp2-astra.md`, with its brief) judged the
scoring arithmetic and segment end correct and found three blocking
record-keeping faults and seven smaller ones. All ten are done in one
round, with three council passages and one ruling of Ken's applied word for
word.

| Finding | What was done |
|---|---|
| F1 (blocking) | `scoring::ScoringRecord`: every valid hit's effective IP removed and its exact amount under each share kind, keyed by source and target, and every offending beam's deduction, zero included. `Segment::scoring_record()`, hashed. `ScoringRecord::totals` reproduces each team's `H`, `F` and `Q` exactly, asserted in the scoring tests and on both scored runner segments; `L` stays team-only. Also `unpaid`: a nonzero award meeting a zero total weight, asserted zero in competitive segments (Astra's suggested invariant). |
| F2 (blocking) | `UnitTally` holds requests, refusals by reason, beams by outcome (fouls included), lobs launched, valid and grace-invalid lob hits, valid, hostile and friendly hits, hits received, effective IP removed, credit and both tag spans. One line for every roster position from setup. Hashed. Fixture: one unit refused for a missing emitter, one for a duplicate request, a third idle; a helper checks every team's unit lines add up to its tallies, used across the scoring tests and the runner. |
| F3 (blocking) | `Rules::check` refuses a zero `segment_ticks`. `Ending::tick_limit` and `Segment::tick_limit()` record the configured limit apart from `tick()`; the limit is in the state hash and the replay comparison. The result prints `segment tick limit: N (ref-9)` or `(override of ref-9's 6000)`. **Runner decision:** `--ticks` accepts 1 to 6000 only; the override is for shorter fixtures (`check_ticks`). |
| F4 | Sprint-record bullet replaced with Astra's sentence (above); the `lob_invalid_hits` comment fixed; the protected-plus-grace fixture now requires exactly one invalid lob hit and no record for the protected unit. |
| F5 | `metrics::AimRecord { current, stale }`, both flags independent; `class()` gives the three-way class. Blind tallies unchanged, plus `with_stale`. The aim test gained the fourth case (current and stale together). |
| F6 | The hash fixture names the light mortar `(1, 1, 0)` with distinct launch ticks, and `reveal_tests::land` now refuses an emitter that is not a lob and takes the emitter's real power and blast. |
| F7 | New segment test: the stun from attributed lob hits, `Q` checked immediately before and after each interception (active +137/10, in grace unchanged, after grace +411/8), the real target's ledger unchanged by each foul, and the record holding all three deductions, the zero one included. |
| F8 | Genuinely unarmed teams for "two contenders at the limit"; elimination on the final tick with a lob due on tick `N`; `FiringClosed` leaves energy and readiness equal to a twin that asked for nothing; Crossroads grid lines `(350, 225)` and `(700, 450)` and positions a hair short; the identical-cell fixture with the unit counts exchanged; hash mutations of one life-map entry and one total-map entry alone (and of the record, a unit line and the tick limit); C5 with a real beam and a landing lob, a "mixed" stun and credit split by weapon. |
| F9 | `Segment::pending_observations(gate)`: the final tick's undelivered reveals and reports, read-only, apart from `Picture` and `View`. In the E1 fixture and the replay comparison. |
| F10 | `Rules::check` refuses zero broadcast periods and hit plus stun percentages above 100 (summed in `u64`); `broadcasts_on` no longer reads a zero period as one tick. |
| Ken: stunned units in broadcasts | Ruleset §9.3 text applied as given. Occupancy now counts every deployed unit that is not disabled: active (protected included) and stunned, in grace or not. Tests: a team with only a stunned unit appears; a stunned unit in grace and one out of grace appear; an active and a stunned unit in one cell give one entry; a disabled unit gives none, while its team still receives. `Broadcast` docs updated. Nothing else assumed active only (Hunter reads cells, not states). |

Council text applied word for word: ruleset §10.3 (tick limit), §9.5
(survivor ties, now `krobots_run::survivor_standing`, which never reports
both a loss and a tie) and ref-9 §9.6 (independent stale flag); and Ken's
§9.3 passage with its marked replacement paragraph.

Mutation check (each fails at least one test, seen): broadcasting active
units only; dropping contributions from the record; dropping zero-cost
fouls from it; no per-unit refusals; a stale flag masked by a current
contact; leaving the tick limit out of the hash.

### Readings after the checkpoint 2 review

Every hash changes, because the state hash now covers the tick limit, the
scoring record and the larger unit lines. Play itself changes only where
Ken's broadcast ruling reaches it: with occupancy restricted to active
units again (a temporary edit, reverted), seed 20261219 and Mortar battery
against Unarmed wall give the checkpoint 2 scores and endings exactly.
Seed 7 and the scripted demonstration play as before.

All hashes the same with `--shuffle 24301`, `--reverse-gates`,
`--reverse-obstacles` and `--shuffle 88 --reverse-gates
--reverse-obstacles`:

- `cargo run -p krobots-run -- --seed 20261219`: tick limit, both in
  contention. Gate 1 raw 708.8 (H 909.5, F 63, Q 137.7), gate 2 816. 89
  contributions, 9 beam fouls (3 at no cost), nothing unpaid. Hash
  `0x987ea08d31815b85`.
- `cargo run -p krobots-run -- --seed 7`: early end after tick 2418, gate 1
  raw 1888.867 with the 1000 bonus, gate 2 177.658 (unchanged). Hash
  `0xe74e334496dfd69b`.
- `cargo run -p krobots-run -- --seed 7 --gate1 "Mortar battery" --gate2
  "Unarmed wall"`: firing closed and ended after 2801. Gate 1 raw 1730.8
  (H 912, F 181.2, bonus 1000). Hash `0xbaf19b177d0fc692`.
- `cargo run -p krobots-run -- --seed 20261219 --scripted-hits`: unscored.
  Hash `0xe221d742068a0b83`.
- `cargo run -p krobots-run -- --seed 7 --ticks 3000`: the same play and
  scores as the full limit, recorded as an override; hash
  `0x0b7a52f905d74b0c`. `--ticks 0` and `--ticks 6001` are refused.

### Checkpoint 3 review (clear to ship)

Astra confirmed F1 to F10 and Ken's broadcast ruling (`sprint-003-cp3-astra.md`,
with its brief) and raised three small test points, done in a test-only
commit: G1, the final-tick fixture runs with and without the lob due on the
limit and requires `TickLimit` both times; G2, the grid-line comment now
says below or to the right (y grows downward); G3, every unit line is
checked at its defaults before the first step. Astra's termination-reason
passage is in ruleset §9.6 word for word, as the code already behaves. No
production code changed and the five replay hashes are unchanged.

### Repaired in passing

Nothing.
