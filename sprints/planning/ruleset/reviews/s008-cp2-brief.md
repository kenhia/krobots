# Sprint 008 final review before clearance (armed contention)

Astra: working tree is branch `008-armed-contention` at `1a59754`; you reviewed `7212fdb`.
`git diff 7212fdb..HEAD`. Read-only. The builder's wrap-up is
`.scratch/s008-cp2-handoff.md` (korg was unreachable, so it is a file for now) and the
checkpoint 2 section of `sprints/008-armed-contention.md`. Builder reports `just check`
green at 526 tests; the overseer is re-running it.

## Please check

1. **D1 to D6 closed as you asked?** In particular D1 (the no-new-observation test now
   spans coach calls on ticks 0, 20, 40 with the differing design at roster index 23) and
   D3 (`Status`: failed, diagnostic, unscored, unfinished, official, in that precedence;
   `crates/krobots-run/tests/diagnostic.rs`).
2. **The statistics and records** (`crates/krobots-sim/src/metrics.rs`,
   `crates/krobots-run/src/records.rs`, the report in `crates/krobots-run/src/lib.rs`)
   against ruleset v12 section 9.5 and 10.3: elimination tick, unarmed units left (count
   and exact value), friendly involvement, unarmed value at end taken after the final
   combat; exact fractions in the log; hashed; keyed by gate; order-independent.
3. **Friendly involvement**: five cases in
   `friendly_involvement_is_any_armed_unit_finished_by_its_own_team_on_the_tick`. The
   builder says "invalid hits do not count" cannot change an outcome (the only invalid hit
   is on a unit in grace, which cannot be disabled that tick), so a mutation dropping that
   check survives. Is that right, and is leaving the check untested acceptable?
4. **Your ten regression cases**: the table in the handoff maps each to a test and says
   what wrong implementation it catches. Spot-check that the tests really would fail.
5. **Fixtures**: the scored replay test moved to seed 12 (Scout net loses its last weapon
   on tick 3784 with six scouts in play; segment ends after 3798 once lobs land); seed 19
   stays the tick-limit fixture. The builder corrected its own checkpoint 1 claim about
   seed 19.
6. **Runner and viewer**: `--diagnostic`, refusal of Unarmed wall without it, help text,
   the viewer's ending label. Version strings now `draft-12` / `ref-11`.
7. **Scout controller untouched?** `crates/krobots-scout` must not have changed.
8. Anything that should stop this from merging.

## Reply format

First line: `SPRINT 008: CLEAR` or `SPRINT 008: REVISE`. Numbered findings (E1, ...) with
file, line, severity (blocking / should-fix / note) and fix. Short.
