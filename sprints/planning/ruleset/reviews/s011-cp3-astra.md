REVISE

One remaining admission fault, otherwise the fixes are sound.

| Finding | Verdict |
|---|---|
| B1 | Fixed. Output restrictions and alias checks are in place. |
| B2 | Fixed. Replays are accounted for, including the previously missing reproduction. |
| B3 | Partly fixed. `run` is correct. See C1. |
| B4 | Fixed. Progress reporting survives a stalled first segment. |
| B5 | Fixed. Stable batch identities and corrected load accounting. |
| B6 | Fixed. The self-play comparison test also passed independently. |
| B7 | Fixed. Writers lock through synchronisation, readers take shared locks. |

The regenerated totals match the ledger exactly.

**C1 — blocking. `crates/krobots-eval/src/run.rs:137–162`, `src/schedule.rs:372–379`.** `replay` validates `schedule.seeds`, then plays a separately supplied `job.seed`. A caller can supply a development schedule and a job containing a reserved seed. The replay passes admission and records the wrong seed in its ledger entry.

Require `schedule.jobs().contains(job)` before creating output or entering the ledger. Test rejection of an unscheduled seed, gate pair and pairing index, with no files created. Record the selected job, including its assignment, in the replay start entry.

**C2 — should-fix. `crates/krobots-eval/src/play.rs:65–90`, `src/schedule.rs:371–372`.** Document the unaccounted entry points as specified below.

## Rulings

1. **Accept.** A stable batch identity prevents accidental duplicate import. Deliberate renaming is a conduct issue. Further machinery is unwarranted.
2. **Documentation sufficient.** Keep the public functions for tests and diagnostics. Add to `play`, `play_job` and `Schedule::set_up`:

   > This low-level interface performs no seed admission or ledger accounting. Its results are ineligible for held-out evaluation claims. Development work performed through it must be imported into the ledger. Use `run` or `replay` for accounted evaluation.

3. **Accept this correction.** The original mistake and its replacement are explicitly documented, and the corrected entries reconcile. Once actual team development begins, preserve the append-only contract through correction records identifying the superseded entry and reason. That need not delay this sprint.

C1 is the only merge blocker. Nothing needs Ken.