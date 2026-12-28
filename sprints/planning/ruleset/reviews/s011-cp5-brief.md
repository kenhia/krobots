# Sprint 011: correction records

Astra: branch `011-evaluation-harness` at `ec8463d` (code `d9a7230`), checked out.
`git diff 78042dd..HEAD`. The builder built correction records to your ruling
(`crates/krobots-eval/src/ledger.rs`, `tests/runs.rs`, the `correct` subcommand).

Confirm each agreed rule is enforced and tested, and rule on the builder's unstated
choices:
- bad lines are skipped and counted, but the same run id in two ledgers added together
  is still an error;
- a correction cannot turn an ordinary run into a held-out one;
- import lines carry no seeds, so an import counts as exposed by its original purpose or
  by repeating an exposed run, and an imported reproduction must name a parent;
- work reported by a run after it was corrected: the correction stands, totals flag it;
- runs with corrected figures move to the hand-entered rows, out of the load estimate.
Stated limit: an import whose exposed parent is in a different ledger is not known to be
exposed when corrected there; combined totals still list it if both ledgers are given.

The builder also used the new command once for real (a mistyped matrix labelled as a
reproduction, corrected to development; see `docs/eval/totals.md`). Is that entry right?

Reply CLEAR / CLEAR WITH FIXES / REVISE, findings with file and line. Short.
