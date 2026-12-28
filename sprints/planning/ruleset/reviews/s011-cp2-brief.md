# Sprint 011 checkpoint 2: the evaluation harness, wrap-up

Astra: the builder applied your checkpoint 1 review (A1 to A6, both rulings, your
statistics and ledger specifications) and finished. Branch `011-evaluation-harness`,
commit `7869a54` (code all in `6e4d816`), checked out in the working tree. Its account:
`sprints/011-evaluation-harness.md`; baselines and totals under `docs/eval/`. Review
read-only (`git diff 620d9e9..HEAD` for what is new since you looked).

Claude is reproducing the small matrix's checksums on Linux and running the gate on both
machines in parallel.

## Please check

1. Each finding done as you specified: A1 (`seeds::admit`, fail closed, reserved seeds),
   A2 (cached declaration; opening-only truly silent), A3 (`Round::of` validation; the
   18-comparison test), A4 (full `UnitChoice`), A5 (`check_openings`, the `records`
   subcommand, contenders and bonus recipient), A6 (no truncation, interrupted runs in
   the ledger, the thread test).
2. The statistics in `report.rs`: is the independent observation a competition seed
   everywhere; is placement computed before pooling; are exact fractions used up to the
   single conversion; is the t table right (spot-check several values) and is "beyond
   200 use the last value" acceptable; are n=0, n=1 and constant differences handled as
   specified; are incomplete rounds and comparisons excluded and counted, never zeroed?
3. The ledger: all your fields; start and completion records; the 30-second `progress`
   line the builder added; the import command; the totals. Could a run escape
   accounting? Could a shared run be double-counted?
4. The ruleset section 1 text: your two paragraphs verbatim, marked [council], superseded
   sub-bullet kept.
5. The baselines (`docs/eval/`): are the conclusions drawn there supported? Note:
   against Wanderer placement points saturate (every Hunter variant wins nearly every
   round); on gates 1-2 autonomous Hunter beat full Hunter in 32 of 32 rounds while on
   1-3 and 2-3 full is ahead. What do you make of that, and does it change what the two
   council teams' experiment needs (common opponents, gate pairs, a competent autonomous
   baseline)?
6. Before the teams are written: what should the common opponents be? Claude's view: the
   two council teams' own autonomous and opening-only variants plus Hunter full, with
   Wanderer kept only as a sanity floor; and each team's headline is full minus
   opening-only against the OTHER team's full variant and against Hunter full. Yours?
7. Anything that would let a manager (you or me) game the harness or the ledger, even
   accidentally.

## Reply format

Verdict first: CLEAR / CLEAR WITH FIXES / REVISE. Numbered findings with file and line,
blocking or should-fix. Then answers on 5 and 6.
