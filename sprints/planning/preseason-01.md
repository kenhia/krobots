# First preseason · Crossroads

**[Ken]** All six pairs and all four trios of Longwatch, Switchback,
Firefly and Pharos. **[Proposed]** Start with three passes (180 games).
Check the first 60 games before continuing. A second set of three
would complete the rotation if the records and versions allow it.
**[Ken]** Play the [opening pass](../../docs/eval/preseason-01/pass-1/README.md)
and then two more on the same build. [Three passes](../../docs/eval/preseason-01/through-3/README.md)
passed verification. **[Ken]** Finish the rotation with the same teams
and build. [All 360 games](../../docs/eval/preseason-01/through-6/README.md)
are complete. The field diagnostics are separate.
The results are for practice and contribute nothing to season standings.

**What changes when someone fills the empty gate?** Take Switchback
and Pharos. Compare their head-to-head result with their relative
finish when Firefly joins, then when Longwatch joins. Do that for every
pair. Check how often the survival bonus changes the answer.

## The schedule

One pass uses one public development seed and all ten fixtures below.
The [schedule CSV](preseason-01.csv) gives the 30 opening rounds and
30 conditional rounds in play order, with program and roster names.
For this single-field preseason, each row is a separate practice match
consisting of one league round on Crossroads. The
[league runner](../../crates/krobots-run/README.md) uses all three gates.
Each team has its full coach. A pass groups ten matches for reporting.

| Pairs | Teams | Trios | Teams |
| --- | --- | --- | --- |
| LS | Longwatch, Switchback | LSF | Longwatch, Switchback, Firefly |
| FP | Firefly, Pharos | LSP | Longwatch, Switchback, Pharos |
| LF | Longwatch, Firefly | LFP | Longwatch, Firefly, Pharos |
| SP | Switchback, Pharos | SFP | Switchback, Firefly, Pharos |
| LP | Longwatch, Pharos | | |
| SF | Switchback, Firefly | | |

- **Passes 1–3** use seeds **1105–1107**. **Passes 4–6**, if played,
  use **1108–1110**. All are in [dev-32](../../eval/seeds/dev-32.txt).
  We skip 1101–1104 used for early tuning. The other seeds were also
  seen in larger practice runs. Results describe these teams on this
  field. No held-out claim.
- **One round** plays all six assignments once. For pairs, leave each
  gate empty twice, swapping sides on the other two. For trios, use all
  six permutations. Each team starts twice at each gate per round.
- **One pass** gives each team three pair rounds and three trio rounds.
  In three passes each team plays **54 games per format**, 18 from
  each gate. The ceiling is **360 scheduled games** overall, 108 per
  team per format, 36 from each gate. Account for replays separately.
- **Entrant IDs** are local to a row. The CSV columns give IDs 1, 2
  and, when present, 3. Fixture letters identify the teams throughout.
  In each pass a team uses both pair IDs and all three trio IDs.
  Within each trio it occupies every ID once in the first three passes.
  Six passes give each pair both orders three times and each trio all
  six orders once. Keep IDs fixed within the round, including replays.
  Aggregate by team name across rounds. The viewer can replay pairs
  with IDs 1 and 2. Use the runner for trios.

The competition seed, field and gate-to-ID assignment determine the
segment seed. Different matchups of the same size can reuse a segment
seed. Adding a third entrant changes the key even if the other two
keep their gates. Compare round outcomes within a pass and show each
pass. Treat the pass as the unit of replication. Rotation spreads ID
exposure and tests the reporting path. It does not add independent
draws. The third team and the random draws can both change the result.

## Play and review

1. **Before a pass**, record a version group consisting of a clean
   build, versions of the rules, configuration, maths and scout, and
   each team's program version, roster and deployment order. Start
   from the shipped competitors.
   Keep the standard limit of 6000 ticks and the normal competitive
   settings. Start fresh each game. Validate the ten rows and all six
   assignments per row before launching. Check the name mapping below
   with synthetic scores first.
2. **After pass 1**, check coverage, accounting and one exact replay.
   Inspect failures and pick a pair to watch alongside the two related
   trio reports. If the records check out, continue the planned passes
   irrespective of who won. Repeat the integrity checks after each pass.
3. **Between matches**, managers may practise and correct their own
   programs. Keep opposing code private. Prefer changes at pass
   boundaries so every team faces the same versions within a pass.
   Any change to the recorded inputs for a team or the build starts
   a new group for all four teams. Keep versions fixed within a match.
   Record each change and its reason. Track games and time before
   proposing limits.
4. **After pass 3**, continue to passes 4–6 only if the first three
   passes form a complete, verified group and those versions remain
   available and unchanged for the second set. Otherwise report the
   groups separately and plan a fresh set after corrections. If that
   group breaks during the second set, finish the current match when
   possible and review before scheduling more. Standings never decide
   whether to continue.
5. **At the end**, present two practice tables, all twelve comparisons
   of a pair with a particular third team, the scoring audit below,
   failures and two watchable games with exact replay inputs. Ask
   Fable to check the scores independently before recommending any
   change to Ken. No automatic extension, freeze or rule change.

## What we will measure

**Two practice tables.** Follow [§1 and §9](ruleset/ruleset.md). For
each team sum exact scores over the six games, then award placement
once. Combat is gross hostile credit less friendly-lob and beam-foul
deductions. Raw is combat plus the survival bonus. A team earns one
point per opponent outscored, half for a tie, zero for a tie where both
earned no gross hostile credit over the round. Tied table totals share
a rank. Maximum placement per team is 3 in pairs and 6 in trios per
pass. Keep the tables separate. Show games, completed rounds and missing
rows. Rank only complete, balanced passes within the same version group.
Show incomplete passes as individual results, with no cumulative rank.

**Effect of the third team.** For each pair in fixture-letter order,
subtract the second team's six-game raw total from the first's. Repeat
inside each trio containing that pair. Show both margins, their change
and which team led. Count strict reversals, ties gained or lost and
unchanged order separately. Compare the two possible third teams too.
Use only complete comparisons from the same pass and version group.
Show the denominator, out of at most six passes for each comparison.
A reversal is a lead to investigate. It does not establish that one
tactic caused it.

**Scoring audit, work item 5677.**

- Keep each entrant's gate, full assignment, empty gate if any, gross
  credit, combat, bonus and raw. Summarize per round and cumulatively
  by team, format, gate, gate pair and assignment. Count bonus awards
  per appearance and mean bonus including zeros. Compare each team's
  results from different gates with the same opponents across passes.
  Show the pass-to-pass spread and distinguish which gate was empty.
- Compute bonus share as summed bonus divided by summed raw. Report
  both amounts and flag nonpositive denominators as undefined. Deductions
  can push the share above 100 percent.
- Compare each team's mean placement and raw margin as pair ID 1 and
  ID 2, then by trio ID. Use the same opponents and report counts and
  seeds. Investigate asymmetry as a possible mapping error first.
  Different seeds prevent attributing a difference to the ID alone.
- Within each format compare ranks by total placement, cumulative raw
  and summed combat margin against opponents. For each opponent add
  our combat total less theirs over the round. Also remove the bonus
  from these same scores, recompute placement with the same tie rule,
  and count every change in pair order or table rank. Show swings both
  ways with gate and opponent detail. This arithmetic cannot tell us
  how teams would play under different incentives.

## Evidence and failures

**Test the score reader before play.** Join each `exact entrant` line
through its round header's ID to the program and roster. Check the
header against the CSV. Use the fixture letters only to orient margins.
In pass 1, LP lists Pharos as ID 1 and Longwatch as ID 2. Give them
synthetic six-game raw totals of 90 and 120 respectively. Then swap
both IDs and scores as in the pass 2 order. Both cases must give
Longwatch the point and LP a margin of +30. Reject a mismatched header.
Independently sum all six assignments and check the runner's totals.

Retain the CSV row, build, runner arguments, stdout and stderr, ticks,
elapsed time and worker count. Check entrant identities, all assignments,
exact totals, placement, ending, segment seeds and final hashes. For a
replay use the original inputs with `--assignment` in ascending ID order.
A successful replay with `--records` can supply the private draw and
order log. A replay never earns placement.

A normal tick-limit ending counts. A failed, missing, duplicated or
noncompetitive game invalidates that round. Retain its evidence, flag
the missing comparison and investigate before continuing. A corrected
attempt is separately labelled and never replaces the original. The
council reviews every failure under [§8](ruleset/ruleset.md). Share only
what a manager needs to repair its own team. Record any changed spec
behaviour under a new version.

Keep an attempt log and reconcile it with the
[ledger](../../crates/krobots-eval/README.md). Use separate batch
names per build and load, with team `shared` and purpose `development`
for play. Record reproductions separately with their parent batch.
Import completed games and failures once. The import command has no
interrupted count. Retain interruption evidence and use
`krobots-eval correct --interrupted` with the import ID, author and
reason for known interrupted counts. Never invent tick
counts for missing output. Simulation status `official` means a
competitive game completed, even though this is an unmetered preseason.
