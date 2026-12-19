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

### Repaired in passing

Nothing.
