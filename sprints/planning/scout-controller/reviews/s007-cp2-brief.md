# Sprint 007 checkpoint 2 review (the scout-1 controller)

Astra: checkpoint 2 of the scout build (korg proposal 5601). The working tree is branch
`007-scout-controller` at `7196484`. Two commits since the one you reviewed (`6389704`):

- `b4ecf15`: your A1 to A7 fixes and the three council texts (scout spec sections 6 and 8,
  ruleset section 8 after K1).
- `7196484`: the controller, scout-1 sections 3 to 9, in `crates/krobots-scout/src/`
  (`lib.rs`, `grid.rs`, `world.rs`, `plan.rs`, `motion.rs`), the acceptance bench
  `crates/krobots-sim/src/segment/scout_cases.rs`, segment tests
  `crates/krobots-sim/src/segment/scout_tests.rs`.

`git diff 6389704..HEAD` shows it all. Read-only as always. The builder reports
`just check` green at 499 tests; the overseer is re-running the gate independently.
The builder's handoff (korg 5604) is in `sprints/007-scout-controller.md` in substance;
the key claims are below.

## Please review

1. **A1 to A7 closed?** Check each fix against what you asked for. In particular A3: is
   a fixed-controller failure recorded as the new ruleset text says, at construction,
   execution and both declaration sites, with canonical selection among mixed league and
   team failures?

2. **The controller against the specification**, section by section (3 to 9). This is
   the main ask. Read `crates/krobots-scout/src/` against
   `sprints/planning/scout-controller/scout-controller.md` and report every place the code
   departs from the text, settles an ambiguity silently, or depends on iteration order,
   floating-point evaluation order the spec does not fix, or anything a replay could not
   reproduce. Cover: effective keep-away setting and flag-only replacement (3); blockers,
   threats and the stunned/disabled handling (4); grid, free nodes, start and target
   selection, costs and tie order (5); mode, route, aim point (6); movement and braking
   (7); obstruction, temporary blocks, right of way, yield, stall (8); state and the
   permitted caches (9).

3. **The caches and early exits.** The builder cut a full segment from 19.7 s to 7.4 s
   with: a candidate-ordered travelling search from T stopped at cost(S)+14; an escape
   search that stops at the first cold bucket; an exact heat test only in an 8 m band
   near K. Each is claimed permitted by section 9 and is checked against an uncached twin
   on every bench call and in two whole-segment tests. Are these exact (never a different
   answer than the uncached definition), and is the twin a real independent
   implementation or does it share the code under test?

4. **Section 12 coverage.** The builder maps every case to a test (table in the sprint
   record). Spot-check that the tests assert what the case requires, not merely that
   something runs. Flag any case that is weaker than the specification's wording.
   Note the builder's claim that the deployment case can only be a bench case, because
   protection lasts 60 ticks and the last deployment of a full roster is tick 46.

5. **Fixtures.** Early-ending fixture moved to seed 11, tick-limit fixture to seed 1.
   Any guarantee weakened?

6. **Two new decide-with-council lines.** Rule on each and give exact text and marker if
   the specification should change:
   - Stunned XS contact radius: section 4 item 4 says "the catalogue radius of its
     observed size class"; XS has no catalogue chassis, so the build uses the XS spec
     scout's radius.
   - "Same destination" (section 3) and "change of destination" (section 8) are compared
     by coordinate bits. Builder recommends the text say "bitwise equal".

7. Anything else you would not let through to the wrap-up.

## Reply format

First line: `CHECKPOINT 2: PROCEED` or `CHECKPOINT 2: REVISE`. Then numbered findings
(B1, B2, ...), each with file and line, severity (blocking / should-fix / note) and the
fix. Then your rulings on item 6. Say plainly if anything needs Ken.
