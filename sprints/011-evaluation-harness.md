# 011 — the evaluation harness

korg proposal 5667, work item 5666. Branch `011-evaluation-harness`.
Overseen sprint: Opus implements as a background subagent, unattended, with
two checkpoints (design and skeleton; wrap-up). Astra reviews both read-only,
the overseer compares a matrix run on Linux, and the ship waits for the
overseer's clearance.

## Goal

Ken (2026-12-20): "What *I* would like to see from the council written teams
is the effect of a coach." Build the tool that measures it, to Astra's design
([reviews/ken-1220b-astra.md](planning/ruleset/reviews/ken-1220b-astra.md),
section D), before the two council teams are built and tuned. It also counts
every run, for the training-budget baseline (work item 5606).

**Not in this sprint:** the council teams, any rule change, new measurements
inside the engine.

## Premise check (start of sprint)

- `krobots-run` builds entrants 1 and 2 at gates 1 and 2 whatever is named
  there: still true (`main.rs`). Its `Match` also names programs from the
  registry only, so it could not field a wrapped one.
- The api can express all three variants: yes, with a wrapper that is itself
  a `TeamProgram`. Nothing in the api or the simulator had to change.

## Log

### Checkpoint 1: design and skeleton

**A crate of its own, `krobots-eval`** (library and binary), above
`krobots-run`, `krobots-sim` and `krobots-teams`. It is outside the api
boundary and nothing depends on it. One change below it: `krobots-run`'s
`setup` is split so that `setup_entries` takes entries already built; the
runner and the harness set segments up through the same code.

**Variants** (`variant.rs`) wrap any `TeamProgram`:

| Variant | What the simulator is given | Recorded as |
| --- | --- | --- |
| Full | the team itself, no wrapper | `hunter` |
| Opening only | the team's coach on tick 0, then every slot left `None` | `hunter:opening-only` |
| Autonomous | no coach | `hunter:autonomous` |

- Full is not wrapped, so it plays and hashes as `krobots-run` plays it.
- Controllers are built by the team's own program from the same setups. A
  test program that writes down everything it is given shows that nothing
  differs between variants.
- A coach's random stream comes from the segment seed, the entrant and the
  role, not the program's name. So opening only and full take the same
  opening draw, and tests hold it, for Hunter and for a test coach that
  draws and replaces every order on every call.
- The engine counts a coach call each time it asks, and it asks an
  opening-only team every coach period. The records give both numbers:
  `calls`, and `calls_reaching_team_coach`, which is 1.

**Schedule** (`schedule.rs`). A run is a list of first teams against a list
of second teams. The first is always entrant 1 and the second entrant 2, so
an identity moves with its team when the gates swap, and replacing a team by
another variant of itself changes no segment seed. Tests check both against
`segment_seed`. Two pairings are compared only if they differ in one team's
coaching, on the same side of the same opponent.

Why sides and not one identity per team: a team also plays its own variants,
and the two need different identities.

**Placement points** (`round.rs`) follow ruleset §1 word for word, on exact
fractions, held in half points. A round with a failed segment has no result.

**Threads** (`play.rs`). Standard threads take the next segment from a
counter; results are put back in the schedule's order before anything is
written. Test: 1, 2, 5 and 64 threads write the same lines. `--jobs`
defaults to half the logical processors.

**Output.** `segments.jsonl`: a header (build, versions, seeds, gate pairs,
pairings), one line per entry with its complete roster, one line per segment.
It holds no clock, thread count or machine name, so it can be compared byte
for byte between machines. Amounts are exact fractions with a rounded reading
beside them.

**What is committed:** seed lists (`eval/seeds/`) and summaries
(`docs/eval/`, checkpoint 2). Raw output (`eval/out/`) and the ledger
(`eval/ledger.jsonl`) are git-ignored. A tracked ledger would change with
every run and make the next build `-dirty`.

**Seed lists** say what they are (`kind: development` or `kind: held-out`).
`dev-32` is 1101 to 1132. `heldout-100` was drawn at random and has not been
run. A held-out list is refused without `--frozen COMMIT`, and on a build
that is not a clean commit.

**The small matrix:** Hunter's three variants against Wanderer and full
Hunter, all with Balanced, two seeds, three gate pairs: 72 segments, 9.4 s on
10 threads and 23.6 s on 3, identical output. Two seeds say nothing about
coaching; the figures come at checkpoint 2.

**For the council** (two questions, both answered in the checkpoint 1 review
below): what a two-team round is on a three-gate field, and whether an
opening-only team's own coach still runs after tick 0.

### Checkpoint 1 review

Proceed with changes
([Astra's review](planning/ruleset/reviews/s011-cp1-astra.md),
[brief](planning/ruleset/reviews/s011-cp1-brief.md)). The 72-segment matrix
gave the same bytes on Linux x86-64. Claude and Astra agree on all of it.

**Rulings**

- *A round:* each gate pair is its own two-segment experimental round,
  reported apart and pooled with equal weight, with placement worked out
  before pooling. What an official league round is on a field with more
  gates than teams was a gap in ruleset §1; Astra's two paragraphs are in,
  marked [council] and **not yet ruled on by Ken**.
- *Opening only:* the team's coach is not called again after the opening.
- *Statistics:* the independent observation is a competition seed. The plan
  for a whole-number square root was dropped.

### Checkpoint 2: findings fixed, report, ledger, baselines

**Findings**

- **A1.** `--frozen` must name the running build itself: its 12 characters or
  the full hash. Short names, other commits, dirty and unknown builds are
  refused. The committed held-out list is compiled in, and its seeds are
  refused in a development list. `krobots-run`'s build script now records
  `unknown` when `git status` cannot answer; it used to pass that off as
  clean.
- **A2.** Opening only keeps the declaration taken after the opening call and
  gives that one for the rest of the segment. A probe counts declarations;
  a panic in the opening one still fails the run in `DeclareCoach`. All 72
  final state hashes of the checkpoint 1 matrix are unchanged.
- **A3.** `Round::of` takes only the two official assignments of one round,
  and tells a failed round from a malformed one. Nine cells give the 18
  comparisons expected.
- **A4.** Entries are written unit by unit: chassis, ordered components,
  sensor mounts, price; and `hold_fire`. One label for two different entries
  is refused.
- **A5.** Every matched full and opening-only segment must agree on the tick-0
  orders and draws, or the run stops with an experiment error (384 of 384 in
  the baselines). Opening orders, later refusals, final contenders and the
  bonus's recipient are written. `krobots-eval records` writes one scheduled
  segment's complete records; a replay of a baseline segment gave the same
  final state hash. (That replay was not in the ledger; see B2 below.)
- **A6.** Existing output is refused, never replaced. Work is counted as it is
  played, not as it is written. The thread test now has 64 segments, so 64
  threads do start; it compares all four output files and includes a program
  that fails some of its runs.

**Statistics** (`stats.rs`, `student.rs`). Means and variances are exact
fractions. The variance becomes the nearest `f64`, then one `sqrt` and one
pinned critical value of Student's t. The table covers 2 to 200 seeds; a
larger sample uses the last value, which errs wide by at most 0.7%. An
interval's ends are recorded as bits.

**Report** (`report.rs`, `markdown.rs`). `summary.jsonl` and `summary.md`.
Common-opponent, cross-team and self-play comparisons are kept apart. An
incomplete round has no result, and a pooled figure needs every gate pair for
its seed; what is left out is listed with the reason.

**Ledger** (`ledger.rs`, `run.rs`). A `start` line before the first segment
and an `end` line whatever happens. Added to the review's design: a
`progress` line every half minute, so that a killed run still counts up to
its last one. `import` enters runs made with other tools; `totals` adds
everything up. All attribution is required on the command line.

**Baselines** ([docs/eval/](../docs/eval/README.md)). Hunter's three variants
and Wanderer against Wanderer and full Hunter, all Balanced, 32 development
seeds, three gate pairs: 1536 segments, 7,017,349 ticks, no failures, 202.8 s
with 10 jobs of 20 logical processors, build `6e4d816dd0bd`. Primary figure,
pooled round margin, full minus opening-only: +237.9 [-11.9, 487.6] against
Wanderer and +766.9 [374.8, 1159.1] against full Hunter.

### Checkpoint 2 review

Revise ([Astra's review](planning/ruleset/reviews/s011-cp2-astra.md),
[brief](planning/ruleset/reviews/s011-cp2-brief.md)). The experiment, the
scoring and the statistics are sound: Astra recomputed all 152 baseline
estimates and all 199 critical values, and the 96-segment matrix gave the same
bytes on Linux. The ledger and the admission of seeds were not.

- **B1.** `totals --out` could replace a ledger with Markdown. It now writes
  only `.md` files, and replaces only a file that `totals` made, by its first
  line.
- **B2.** `records` played without entering the ledger. It is now a run like
  any other, and checks its destination before it plays. A reproduction must
  name the run it repeats. The unrecorded replay of a baseline segment is
  imported, its cost unknown.
- **B3.** `run` and `replay` check the seeds they are about to play
  themselves, before they create anything; the library used to trust its
  caller. The build script watches the held-out list and every crate's
  `Cargo.toml`.
- **B4.** Progress lines come from a clock, not from delivery in order. A test
  stalls the first segments and finds the others in the ledger.
- **B5.** An import names its batch, and the same name is refused twice, in
  one ledger or several. Costs may be `unknown`. The checkpoint 1 import was
  wrong twice: one of its three runs used 3 threads, not 10, and two of them
  were build `4c99ebd`, not `620d9e9`. It is now three entries, with the
  measured wall times and unknown worker times. The one mistaken line was
  taken out of the ledger by hand. Rows entered by hand are marked in the
  totals and must not inform the medium-load estimate.
- **B6.** Comparison rows name the changing entrant and both pairings.
- **B7.** A writer locks the ledger from before its write until it is on disk.

The baselines were played again on the fixed build, for the new layout of the
summary. The figures are the same.

### Re-review

B1 to B7 are confirmed fixed
([Astra's review](planning/ruleset/reviews/s011-cp3-astra.md),
[brief](planning/ruleset/reviews/s011-cp3-brief.md)), with one more fault in
the admission of seeds.

- **C1.** `replay` checked the schedule's seeds and then played whatever job it
  was given. It now refuses a job that is not one of the schedule's before it
  creates anything, and its ledger entry names the segment: pairing, gates,
  seed and assignment.
- **C2.** `play`, `play_job` and `Schedule::set_up` stay public for tests and
  diagnostics, and say that they do no admission or accounting.

**Rulings** (Claude and Astra)

- Entering an import batch again under another name is a conduct matter. No
  further machinery.
- The ledger line removed by hand is accepted this once. From the start of team
  development, a correction is a record that names the superseded entry and
  the reason; the ledger is never edited.

### Correction records

C1 and C2 are confirmed fixed, and the council had correction records built in
this sprint, before team development
([Astra's review](planning/ruleset/reviews/s011-cp4-astra.md),
[brief](planning/ruleset/reviews/s011-cp4-brief.md)).

- `krobots-eval correct` appends a record with its own id, naming what it
  supersedes, the reason, the author and the time. It carries a whole
  replacement entry, or none for a run that never happened.
- It must supersede the end of its chain. A branch, a cycle or an unknown id is
  refused under the ledger's lock, before anything is written.
- `totals` counts the last form of each run, lists every superseded form, and
  counts corrections by author. Runs whose figures were corrected move to the
  "hand" rows, so they do not inform the load estimate.
- Held-out exposure is read from a run's original line and listed. Such a run
  can be corrected in machine, processors, workers and times only. An import
  names no seeds, so it counts by its purpose or by the run it repeats.
- A line that cannot be used is skipped and listed with a count. The same run
  in two ledgers is still an error: that is a double count, not a bad line.

Three rules the ruling did not spell out: a correction cannot turn an ordinary
run into a held-out one (that work is imported as itself); an imported
reproduction must name its parent, or its exposure could not be seen; and work
reported by a run after it was corrected is flagged in the totals.

The first real correction is already in the ledger. The builder mistyped the
arguments of the matrix that checks this change, which played another schedule
of 192 segments under the label of a reproduction. It is corrected to
development work with no parent; its cost still counts.

### Review of the correction records

Two blocking faults and one lesser one, all fixed
([Astra's review](planning/ruleset/reviews/s011-cp5-astra.md),
[brief](planning/ruleset/reviews/s011-cp5-brief.md)). The choices above were
agreed.

- **D1.** Whether a correction stood could depend on the order the ledgers were
  read in. `totals` now settles exposure across all of them before it judges
  any correction. A run that repeats one nobody has is held to its cost, and
  the totals name it as not known.
- **D2.** A cost correction made while a held-out run was going froze its work.
  Now only the costs it changed are applied, over the work the run last
  reported. If it changed a time and the run went on, the totals say so.
- **D3.** The reader, not only `import`, refuses a reproduction without a
  parent.
- A correction of attribution alone leaves the measured cost, and its place in
  the load estimate, as they were. That held already; it now has a test.

## Follow-up

- **korg:5670:** what the engine may record, without it entering the live
  team picture, to measure scout-supplied lob credit and concentrated fire.
- **korg:5666, for Ken:** the league-round wording in ruleset §1.

## Repaired in passing

- `krobots-run`'s build script treated a failed `git status` as a clean tree
  (with A1).
- The build script also watches the workspace `Cargo.toml` and
  `rust-toolchain.toml`, so a change to either cannot leave a stale build
  name.
- The root README said the coach was still to come. It shipped in sprint 006.

## State

With correction records: `just check` on Windows, 607 passed, 0 failed, 1 ignored
(the scout benchmark). The held-out list has not been run. Astra's last pass was
clear with no findings
([review](planning/ruleset/reviews/s011-cp6-astra.md),
[brief](planning/ruleset/reviews/s011-cp6-brief.md)), the overseer's checks
passed on Windows and Linux, and the sprint was cleared to ship.
