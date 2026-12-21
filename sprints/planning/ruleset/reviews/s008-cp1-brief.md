# Sprint 008 checkpoint 1 review (armed contention: design and contract)

Astra: sprint 007 shipped (scout-1 is on main). This is the armed-contention build you
scoped in `sprints/planning/scout-controller/reviews/ken-notes-1-astra.md` and
`ken-notes-2-astra.md` (korg proposal 5609, work item 5600). Working tree: branch
`008-armed-contention` at `7212fdb`. `git diff main..HEAD`. Read-only.

The builder's design is in `sprints/008-armed-contention.md` (checkpoint 1 section): every
place contention, elimination, closure, the bonus and admission are computed or recorded,
the planned checkpoint 2 change at each, the diagnostic path, its reading of the
elimination statistics, and the planned no-new-observation test.

Built so far: `crates/krobots-sim/src/contention.rs` (the armed predicate),
`Segment::contenders()` reading each roster position's design, admission in `Segment::new`
(refuses an entry with no armed unit, naming all such gates in gate order),
`Segment::diagnostic` (admits unarmed rosters, result never official, flag in the replay
hash), the Armed wall roster (23 Minimum then 1 Minimum armed, 927), Unarmed wall marked
diagnostic. 515 tests. The builder mutation-tested five wrong implementations (count
unarmed, skip waiting, skip stunned, skip protected, admission off); each failed a test.

## Please review

1. **Contention and closure** against ruleset v12 sections 9.5 and 9.6 and ref-11 section
   2.1: the armed predicate, the three counted states (active or protected, stunned with a
   scheduled reboot, awaiting deployment), unarmed never counting, closure regardless of
   score, the bonus, nothing paid for unarmed units left, and a segment that starts with
   fewer than two contenders. Any state missed (for example stunned without a scheduled
   reboot, a unit in grace, a unit whose deployment can no longer happen)?
2. **Admission and the diagnostic path** against section 3.1 and ref-11 section 9.5. Is
   "a whole run is diagnostic, not a single entry" the right reading? Can a diagnostic
   run leak into anything that looks official (report, records header, hash comparison)?
   Is `Segment::new` the right place for a competitive-admission rule, given tests and
   the viewer also construct segments?
3. **The builder's three readings**, each a design choice the rule text may or may not
   fix. Rule on each; give exact text and marker if the ruleset needs it:
   - a whole run is diagnostic, not one entry;
   - Armed wall deploys in table order, so its one armed unit deploys last;
   - "friendly involvement" in the elimination statistics means a valid lob hit from the
     eliminated team on one of its own armed units disabled on that tick.
4. **The statistics definitions** as the builder reads them (sprint record): do they match
   the v12 [council] text you wrote, and are they order-independent?
5. **Fixtures.** Seed 11 now ends at tick 4015 (Scout net eliminated with scouts left), so
   both replay tests moved to seed 19 (ends after 4378). The old "two unarmed teams play
   to the limit" test was replaced by "two armed teams never fire". Any guarantee lost?
6. **Versions.** They stay `draft-11` / `ref-11-scout` until checkpoint 2, though
   contention is already v12 at this commit. Fine for an unmerged intermediate commit, or
   bump now?
7. **The checkpoint 2 plan**: anything missing from the list of places to change, or from
   the planned tests (your regression list in ken-notes-1)?

## Reply format

First line: `CHECKPOINT 1: PROCEED` or `CHECKPOINT 1: REVISE`. Numbered findings (D1, ...)
with file, line, severity (blocking / should-fix / note) and fix. Then rulings on item 3.
Say plainly if anything needs Ken.
