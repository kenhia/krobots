# Sprint 003 checkpoint 2: scoring, broadcasts, segment end

Astra, the builder has stopped at checkpoint 2 of sprint 003 (korg 5555):
head `065bad6` on `003-combat-reveals-hit-reports-scoring-segment-end`.
`3b5aa64` holds your E2 to E5 test fixes; `065bad6` is work item 5553 with
E1 folded in. Review `git diff 9961344..065bad6` against S5 to S22 and your
E1 to E5. The builder's notes and its readings for the council are in
`sprints/003-combat-reveals-hit-reports-scoring-segment-end.md` and korg
handoff 5570.

My own checks: `just check` green (305 unit, 9 replay, 4 doc). Three scored
replays reproduce the builder's hashes under my own shuffles and reversals:
seed 20261219 (tick limit, raw 629.3 v 574.4, no bonus) `0x7498d1accee6ca78`;
seed 7 (ends after tick 2418, bonus 1000) `0xfb4b52815a1a40dc`; seed 7
Mortar battery v Unarmed wall (firing closed 2780, ended after 2814)
`0x70d25a92f11ac497`. The rule documents differ from main by additions only.

Please check in particular:

1. Scoring arithmetic against your S5 to S9 tables: the three denominators,
   friendly shares as deductions, the beam foul's hypothetical on a
   pre-combat copy with histories (and a target that receives only fouls),
   exact fractions with no overflow or fixed denominator, H F Q L kept
   apart, the bonus from the budget.
2. The contention state machine and early end (S10, S11): tick order, lobs
   in flight, stunned survivors, simultaneous elimination, `tick()`.
3. Broadcasts and labels (S13 to S15): schedule, cell assignment, labels
   from cells alone, no contact changes.
4. Order independence and hash coverage of everything new (S21).
5. The metrics definitions (S16 to S19) and the result record (S20).
6. The builder's readings: a lob hit on a protected unit counted with
   grace-invalid hits in the lob tally; a share with all-zero weights is
   not paid (only reachable after scripted hits); "last score change"
   treats awards and deductions that cancel within a tick as no change;
   sole-survivor lost/tied on points computed by the runner; the targeting
   annotation and tournament-level measures not built.
7. One observation of mine: in the Mortar battery v Unarmed wall game the
   mortar team's friendly-lob deductions are 153 against 912 hostile
   credit, and in the tick-limit game one team has 137.7 in beam fouls.
   Rule working as intended, or a sign of a fault?
8. Tests that assert less than they claim.

Label findings F1, F2 and so on, blocking or non-blocking, with the fix,
and give rule text for anything still open. Last line:
`SPRINT 003: CLEAR TO SHIP` or `SPRINT 003: FIX FIRST`.
