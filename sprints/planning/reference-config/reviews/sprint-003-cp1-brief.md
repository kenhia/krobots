# Sprint 003 checkpoint 1: firing reveals and hit reports

Astra, the builder has stopped at checkpoint 1 of sprint 003 (korg 5555):
branch `003-combat-reveals-hit-reports-scoring-segment-end`, commit
`9961344`, built from main `a16b5de` (your S1 to S22 text, in the documents
as v10 [council] and ref-9 [council]). Review `git diff main..9961344`
against S1 to S4 and the observation parts of S21. The builder's notes are
in `sprints/003-combat-reveals-hit-reports-scoring-segment-end.md`.

My own checks: `just check` green (275 unit, 7 replay, 4 doc); the default
Crossroads replay gives the same hash under my own shuffle with both
reversals.

Please check in particular:

1. Information leaks: the order, multiplicity and contents of the reveal
   and hit-report histories; anything that lets a controller distinguish
   shooters, observers, or engine order. Signed zero, float formatting,
   ties.
2. Timing: eligibility judged after movement and before combat state
   changes; delivery in step 2 of the next tick; final-tick events.
3. Whether the picture has been extended in a way that leaves room for
   broadcasts and persistent team labels at checkpoint 2.
4. Hash coverage of pending and delivered observations.
5. Tests that assert less than they claim.
6. Two choices of form the builder flags: records carry no delivery tick
   (ruleset 5.3 lists fields "exactly"), and the version constants stay at
   draft-9 / ref-8 until checkpoint 2 completes v10.

Label findings E1, E2 and so on, blocking or non-blocking, with the fix.
Give rule text for anything the rules still leave open. Last line:
`CHECKPOINT 1: PROCEED` or `CHECKPOINT 1: FIX FIRST`.
