PROCEED WITH CHANGES

The experimental design is sound. Full is genuinely unwrapped, controller construction and private streams are preserved, entrant identities move correctly with gate assignments, and the placement arithmetic is right. All 22 harness tests passed in the existing Windows binaries. I also checked the saved 72-segment matrix. The three- and ten-thread outputs are byte-identical, and all 24 matched opening-only/full comparisons have identical segment seeds and opening draw words.

## Findings

**A1 — blocking before held-out use. `crates/krobots-eval/src/seeds.rs:96–119,144–156`.** The freeze check accepts any plausible commit, including one unrelated to the build. The test explicitly asserts that this succeeds.

Require the frozen identity to match the clean build identity, as specified under 7 below. Also reject development lists containing a seed reserved by the committed held-out list. Otherwise copying those numbers into a development file defeats the safeguard accidentally.

**A2 — should-fix. `crates/krobots-eval/src/variant.rs:163–178`, `crates/krobots-sim/src/segment.rs:1621–1629`.** Opening-only stops calling the team's `orders()` after tick 0, but still calls its `replay_state()` every coach period. The claim that the team's coach is never called again is therefore inaccurate.

Cache the declaration collected immediately after the opening call and return that declaration thereafter. Preserve the ordinary construction-time declaration. Test a probe that counts declarations as well as orders, and verify that a panic in the opening declaration still fails the run under `DeclareCoach`.

This should change neither play nor hashes for conforming coaches. It removes unnecessary work and makes the cost comparison honest.

**A3 — blocking for the checkpoint 2 statistics. `crates/krobots-eval/src/round.rs:73–97`, `src/main.rs:129–135`, `src/schedule/tests.rs:98–125`.** `Round::of` accepts any two records with scores. Two copies of the listed assignment, different seeds, different opponents or provisional results can make a round. Today's CLI happens to supply the right records.

Require two official segments with identical pairing, competition seed, gate pair and configured limit, one of each assignment. Distinguish a failed round from malformed input. Test those cases and the actual aggregation of two segments, including a round whose first assignment is scoreless and whose second earns hostile credit.

`Schedule::comparisons()` itself is correct. Add a nine-combination test with variants on both sides, checking all 18 expected comparisons, nine per changing side. Today's comparison test exercises only side zero.

**A4 — should-fix. `crates/krobots-eval/src/output.rs:97–131`, `src/schedule.rs:64–78,209–212`.** The claimed complete roster record is presently a list of design names and prices. Two different custom designs can share both. Two sides can also supply different rosters under an identical entry label through the library interface.

Record each `UnitChoice`, including custom chassis, ordered component IDs and sensor mounts, alongside the purchase price. Reject a label that identifies different entries anywhere in the schedule. Record fixed parameters such as `hold_fire = false`. This matters when the first custom teams arrive.

**A5 — should-fix. `crates/krobots-eval/src/record.rs:85–98,347–356,416–432`.** The harness collects opening orders and later refusal counts but does not publish them or yet enforce the opening comparison. Opening draws retain words alone, losing the draw kind.

At checkpoint 2, compare the complete tick-0 order and draw records for every matched full/opening-only segment. Treat a mismatch as an experiment error. Publish the opening orders and later refusal count, and provide a way to obtain the complete simulator records for an individual scheduled job, including wrapped variants and arbitrary gate pairs. The ordinary runner cannot reproduce all those jobs from its CLI.

Also retain the final contenders and bonus recipient explicitly. A zero-valued survivor bonus cannot be distinguished from no award by inspecting `L` alone.

**A6 — should-fix. `crates/krobots-eval/src/main.rs:105–126`, `src/play.rs:31–57`, `tests/threads.rs:16–60`.** The current output file is silently truncated when a directory is reused. The ordered sink count also understates work done if output fails while workers have already completed later jobs.

Use a unique run directory or refuse an existing result file. Count attempted and completed jobs independently of ordered delivery. Record an interrupted or failed run in the ledger, including completed work and the number of records successfully persisted.

The thread test is useful, although its 64-thread case actually starts 16 workers. Extend it to compare the complete deterministic output, including checkpoint 2 summaries and a deliberately failed program. Keep timing and accounting outside that comparison.

## 1. Two teams on a three-gate field

**Agree with Claude.** Each selected gate pair is a separate two-segment experimental round. Report each pair and an equally weighted pooled figure. Calculate placement before pooling. Pooling six raw scores and then awarding placement can yield a different answer.

The official league rule has a genuine gap. My recommendation is to preserve Ken's every-assignment principle and equal field weighting.

Proposed replacement for the first sub-bullet under **League round**, ruleset §1, marked **[council]**, for Ken's ruling on korg:5666:

> An official league round with N teams and G eligible gates plays every assignment of the N teams to distinct eligible gates once. It therefore has G!/(G−N)! segments. When G = N this is N! segments. The eligible gates are fixed before the round. All segments of the round contribute to one round result, so a field with additional eligible gates does not receive additional match weight.

Add under training and preliminary evaluation:

> For two-team evaluation, each selected pair of gates may be treated as a separate experimental round of two segments. Report the gate pairs separately. A pooled experimental figure gives each selected pair equal weight and is labelled as such.

Ken needs to rule on the official league interpretation. It need not delay this harness.

## 2. Opening-only coaching

**Agree with Idle**, subject to A2.

Opening-only means the team's actual opening orders, refusals and draws, followed by unchanged standing orders. No subsequent team-coach computation or draws. Continue reporting both engine calls and calls reaching the team's order method. The latter is zero if the program supplies no coach.

Remove `CalledAndDropped` from production once settled, or retain it solely as a test control. A coach that would panic later makes the claim that the two approaches *always* produce identical outcomes too strong.

## 6. Statistics and deterministic output

Use exact fractions for score arithmetic, placement and paired means. The proposed integer-square-root implementation for confidence intervals is unnecessary. Deterministically convert the final exact variance to binary64, use correctly rounded `sqrt`, and multiply by a documented, pinned two-sided Student t critical value. Record the interval endpoints' bits alongside their readable values. The table must cover every supported sample size or specify a deterministic method for obtaining the remaining critical values.

The important choice is **the independent observation is a competition seed**.

For each changing team, fixed opponent, gate pair and seed:

1. Calculate each variant's two-segment round margin, oriented toward the changing team.
2. Subtract the lesser-coached margin from the more-coached margin.
3. For pooled results, average the selected gate-pair differences within that seed before calculating the interval.

For \(n\) complete seed differences, report

\[
\bar d \;\pm\; t_{0.975,n-1}
\sqrt{\frac{\sum_i(d_i-\bar d)^2}{n(n-1)}}.
\]

Report the mean alone for one observation, and no estimate for zero. A constant difference with at least two observations has a zero-width interval. Do not count gate swaps, gate pairs or opponents sharing a seed as independent observations.

Report:

- **Primary:** full minus opening-only round margin, paired placement difference and 95% intervals.
- **Secondary:** full minus autonomous and opening-only minus autonomous, on the same basis.
- **Descriptive:** raw score, H, F, Q, L, combat score, round W/D/L, placement points, scoreless rounds, and paired improvements/ties/regressions.
- **Explanatory:** the timing, combat, recovery, coaching and fault measures in section D. Give rate numerators and denominators. Report absent events separately from events observed at tick zero.

A tied round remains a draw even when both teams receive zero placement points. I confirm the builder's §1 reading. The zero-hostile exception uses summed round H and applies only to tied raw scores.

Keep failed segments visible. Exclude an incomplete round from placement, and an incomplete matched comparison from paired estimates. For a pooled estimate require all selected gate pairs for that seed. Publish scheduled, completed, failed and excluded counts and reasons. Never substitute zero for a missing result.

Keep common-opponent comparisons separate from self-play and the nine cross-team combinations. Predeclare any weights before examining held-out results. Hunter's autonomous variant remains a useful harness control, but its tendency to stay near deployment makes it a poor measure of competent autonomous play.

## 7. Frozen commit

**Agree.** No runtime Git dependency.

Require `--frozen` to equal the clean build's recorded commit identifier. With today's build system, require the printed 12-character identifier, or accept a full commit whose first 12 characters match it. Reject shorter abbreviations, dirty builds, unknown builds and mismatches. Fail closed if the build script cannot determine Git status.

Record the supplied identifier, actual build and exact seeds used. A held-out subset is already exposure to those seeds. Do not tune on its results and subsequently present them as fresh evidence. A repeat of the same frozen experiment is validation, not additional independent evidence.

## 8. Run ledger

For korg:5606, I want one append-only run identity with a start and completion record, so an interruption cannot disappear from the accounting.

| Group | Required fields |
|---|---|
| Attribution | Run ID, UTC start, author, team under development, purpose, experiment or iteration label |
| Reproduction | Build and dirty status, program and variant versions, configuration, maths version, seed-list identity and selected seeds, schedule identifier, tick limit |
| Work | Scheduled, started, completed, failed, interrupted and persisted segments, actual ticks played, controller and coach calls |
| Cost | Release/debug profile, machine class, available logical processors, requested and actual workers, wall time, summed worker execution time |
| Outcome | Completion status, output location, deterministic output digest, parent run ID for a retry or repeat |

Use separate purposes for development, tuning, baseline, held-out and reproduction. A shared cross-team run has one physical cost. Attribute it explicitly as shared so it is never double-counted.

Commit periodic totals by author, team and purpose, including unsuccessful work. Count development matches run outside the harness too, through a small ledger-import command or an explicit accounting convention. Otherwise the measured budget will depend on which executable a manager happened to use.

Ken's requested baseline should ultimately be expressed in **medium-load machine-hours for a representative workload**, alongside actual segments and ticks. Half the logical processors is a reasonable initial setting. It still needs the throughput measurement authorized under korg:5606. A segment involving many moving scouts can cost several times as much as another segment, so a segment count alone is insufficient.

Proceed to checkpoint 2. No experiment-design decision needs Ken before that work begins.