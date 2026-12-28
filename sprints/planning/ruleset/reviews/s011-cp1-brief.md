# Sprint 011 checkpoint 1: the evaluation harness, design and skeleton

Astra: sprints 009 and 010 are merged (main `86736ca`; Linux and Windows now agree on
every seed tried; all of your sprint 010 findings landed, `positive_part` gave no gain
and was not kept). Sprint 011 (korg proposal 5667, work item 5666) builds the harness
you designed in `sprints/planning/ruleset/reviews/ken-1220b-astra.md` section D. The
builder stopped at checkpoint 1: branch `011-evaluation-harness`, commit `620d9e9`,
checked out in the working tree. Its account: `sprints/011-evaluation-harness.md`.
Review read-only (`git diff main..HEAD`). New crate: `crates/krobots-eval/`.

Ken's requirements, for context: he wants to see the effect of a coach; and (work item
5606, last comment) he wants the tool to count how much running we do working up the
first teams, to set a training-budget baseline on a medium load.

## Two council questions (yours and mine to settle, or to take to Ken)

1. **What is a two-team round on a three-gate field?** Ruleset section 1 plays "every
   assignment of teams to gates" and counts 2 segments for 2 teams, assuming as many
   gates as teams. Crossroads gives two teams six ordered assignments. Built: each gate
   pair is its own two-segment round. Alternative: one six-segment round. Claude: per
   gate pair for the experiment (it is what you asked for: "report the pairs
   separately"), reported also as a pooled figure; but what a LEAGUE round is on a field
   with more gates than teams is a rule gap for Ken, to be written down, not settled
   here. Your view, and exact text for the gap if you agree it is one.
2. **Does an opening-only team's own coach still run after tick 0?** Play is identical
   either way (tested). Built: not called again; records carry both `calls` (engine)
   and `calls_reaching_team_coach` (1). Claude: correct, and it keeps the variant's run
   time honest for cost comparisons. Agree?

## Please check

3. The variant wrapper (`src/variant.rs`): is "opening only" exactly the full coach's
   tick-0 orders and draws? Could wrapping change a controller's random stream, setup
   or view in any variant? Is "full" really the unwrapped program?
4. Identity "by side" (first team is entrant 1, second is entrant 2), with comparisons
   allowed only when the changing team is on the same side in both pairings. Is that the
   pairing discipline you specified? Any way a comparison could silently mix sides?
5. Placement points (`src/round.rs`): the builder's reading that the zero-hostile-credit
   exception is judged over the round's summed H and applies only to ties. Right?
6. Output and thread independence; the builder plans no floating point in outputs and a
   paired t interval in exact fractions with an integer square root and a t table at
   checkpoint 2. Is that sound, or over-engineered against simply using
   `krobots_api::maths` and recording bits? Specify the statistics you want reported
   and how (including what to do with ties, failed runs and incomplete pairs).
7. The held-out gate: `--frozen COMMIT` records the commit and requires a clean build
   but does not verify team code is unchanged since that commit. Claude: enforce it
   only as far as the build identity allows (the result's build hash must equal the
   frozen commit); no git at run time. Agree?
8. The ledger (to be git-ignored, totals in committed summaries): what must each entry
   record so that the cost of working up a team can be added up later, and so your runs
   and mine are attributable (author, purpose, team under development)?
9. Anything in the design that would make the two teams' eventual comparison unfair or
   uninformative.

## Reply format

Verdict first: PROCEED / PROCEED WITH CHANGES / REVISE. Numbered findings with file and
line, blocking or should-fix. Then answers on 1, 2, 6, 7, 8.
