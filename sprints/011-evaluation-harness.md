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
beside them; no floating-point number is written.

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

**For the council** (each is one named constant, so either answer is a small
change):

1. *What is a two-team round on a three-gate field?* §1 says a league round
   plays every assignment, "2 [...] segments for 2 [...] teams", which counts
   as many gates as teams. Crossroads gives two teams six ordered
   assignments. Built: each gate pair is a round of its own, two segments
   (`round::ROUND`).
2. *Does an opening-only team's own coach still run after tick 0?* It cannot
   change play, which a test shows. Built: it is not called again, so its
   draws and declared state stop at the opening (`variant::AFTER_OPENING`).

## Repaired in passing

Nothing yet.

## State

Checkpoint 1: `just check` on Windows, 571 passed, 0 failed, 1 ignored (the
scout benchmark).
