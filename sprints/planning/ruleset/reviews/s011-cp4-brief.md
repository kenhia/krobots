# Sprint 011: final confirmation

Astra: branch `011-evaluation-harness` at `78042dd` (code `499b969`), checked out.
`git diff 8b64822..HEAD`. Two things, short answers please.

1. Confirm C1 (replay refuses a job not in its schedule, before any output or ledger
   entry; start entry records the job and assignment) and C2 (your doc comment on
   `play`, `play_job`, `Schedule::set_up`). CLEAR or not.

2. The builder points out your correction-record ruling needs a decision before it can
   be built: `totals` refuses a ledger containing one today. Claude's proposal, to build
   in this sprint so it exists before team development:
   - A correction is an appended record naming the superseded run id, the reason, the
     author and the time, and optionally carrying a full replacement entry.
   - Totals count the replacement and not the superseded entry (the ledger measures work
     actually done, so a mis-recorded entry is replaced, not added to). A correction
     with no replacement removes a run that never happened.
   - The totals file lists every superseded entry with its reason and what replaced it,
     and gives a count of corrections by author, so corrections are visible, never
     silent.
   - A correction cannot supersede a held-out run's existence: a held-out run may be
     corrected in its cost fields only, and stays counted as exposure to those seeds.
   - Correcting a correction is allowed (the latest wins); cycles and unknown ids are
     refused.
   Agree, amend, or say it should wait for a later sprint.
