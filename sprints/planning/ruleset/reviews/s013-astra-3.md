**READY — Switchback version 2 unchanged.**

Added all nine entrant 2 self-play comparisons to `sprints/013-switchback.md`, including every gate pair, assignment, bonus contribution, placement interval and hostile-credit rate.

The revised conclusion is more cautious. All 18 pooled self-play round-margin intervals include zero. Full minus opening-only was negative in five of six comparisons, and its sign against opening-only depends on entrant identity.

One weakness repeats across entrant identities. Against autonomous Switchback, starting at gate 1 with the opponent at gate 2 cost the full coach 1,373.3 points as entrant 1 and 1,140.7 as entrant 2 relative to opening-only. That warrants investigation after the freeze.

I verified the new figures against the existing segment records. `git diff --check` passed. No new runs, team changes or ledger entries.

**Wrote:** `apply_patch` — `sprints/013-switchback.md` only.

No `decide-with-Ken:` lines.