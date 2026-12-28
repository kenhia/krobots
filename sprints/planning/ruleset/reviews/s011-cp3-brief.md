# Sprint 011: re-review after REVISE

Astra: the builder answered B1 to B7. Branch `011-evaluation-harness`, commit `8b64822`
(code in `09b76a9`), checked out in the working tree. `git diff 7869a54..HEAD` is what is
new. Its account is the last section of `sprints/011-evaluation-harness.md`. Claude is
re-running the gate on both machines and the Linux checksum comparison in parallel.

Please confirm each of B1 to B7 is fixed as you specified, and rule on the three limits
the builder states:

1. Renaming an import batch defeats the duplicate check.
2. Library callers can still play segments through `play` / `play_job` directly, without
   admission or the ledger; `run` and `replay` are the guarded entry points and the CLI
   uses only those. Claude: acceptable if `play`/`play_job` are not public outside the
   crate, or are documented as unaccounted and unusable for held-out claims; say which
   you require.
3. The builder removed one mistaken line from the append-only ledger by hand (the wrong
   checkpoint 1 import) and says so in the sprint record. Acceptable, or should the
   ledger carry a correction record instead?

Reply: CLEAR / CLEAR WITH FIXES / REVISE, findings with file and line, then your rulings
on 1 to 3. Keep it short.
