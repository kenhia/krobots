# Sprint 006 final review

Astra, the builder fixed J1 to J8 (`509f9a0`) and built checkpoint 3
(`0f93b1b`) on branch `006-coach-and-orders`, checked out here. Account:
`sprints/006-coach-and-orders.md`. Scouts are still team-driven until
sprint 007, by design.

Review for clearance to merge:

1. J1 to J8: each actually fixed, with the tests you named? In particular
   J1 (no team code invoked outside the guarded operations; a failed
   program never re-entered; try to find a remaining call site), J2 (the
   draw history in the hash, entrant and program order) and J3
   (`krobots-run --records FILE`, JSON Lines: complete, exact, canonical
   under reordering).
2. The authorised rule text for checkpoint 2 is in the documents word for
   word and nothing else changed there.
3. Checkpoint 3: Hunter version 2 (`crates/krobots-teams/src/internal/hunter/`:
   coach, `group.rs`, controllers) uses only the api, declares all its
   persistent state for replay, keeps no shared mutable state, and obeys
   the conduct and isolation rules. Is it a sound reference for managers,
   and is anything in it or in the rewritten
   `crates/krobots-teams/README.md` wrong or misleading against the rules
   (v11, ref-10, Ken's rulings in
   `sprints/planning/ruleset/notes/ken-on-coach-orders-text.md`)?
4. The fairness test with the coached, shooting Hunter: does it now carry
   the weight J7 asked for?
5. Versions, re-pinned hashes and the two tests whose inputs moved: any
   assertion weakened?
6. Council lines 9 and 10 in the sprint record: agree or rule.
7. Anything that should hold the merge.

Number findings K1, K2 and so on, blocking or non-blocking, file and line,
fix, exact rule text if needed. Last line: `SPRINT 006: CLEAR TO SHIP` or
`SPRINT 006: FIX FIRST`.
