**READY — Switchback version 2.** I am keeping the committed team unchanged.

## Headline development results

Clean build `02bda21dac79`, run `20261228T205035Z-6f6bbee7-39220-0`. All 32 development seeds, three gate pairs, both assignments. All 3,456 segments completed successfully.

The figures are paired changes in round margin with 95% intervals.

| Opponent | Full − opening-only | Full − autonomous |
|---|---:|---:|
| Hunter full | +125.1 [1.9, 248.3] | +183.8 [−25.8, 393.4] |
| Hunter autonomous | +631.5 [297.0, 965.9] | +335.5 [59.6, 611.5] |
| Wanderer | −90.5 [−197.5, 16.5] | −137.4 [−213.0, −61.8] |
| Switchback autonomous | −443.5 [−915.3, 28.2] | +70.1 [−454.8, 595.0] |
| Switchback opening-only | +230.2 [−295.5, 755.8] | +557.5 [−11.8, 1126.9] |
| Switchback full | −113.6 [−579.7, 352.5] | +378.0 [−200.8, 956.8] |

**The autonomous lead against full Hunter reversed.** Full won 96/96 rounds, opening-only 95/96 and autonomous 94/96. Continued coaching gained 52.1 combat margin and 72.9 through the survivor bonus, approximately 58% of the total gain.

There is an important qualification. On the 24 previously unseen development seeds, the full-minus-opening-only advantage was just +37.6 [−83.1, 158.3].

Self-play remains inconclusive overall. The clearest weakness is against autonomous Switchback on gates 1–2, where continued coaching cost 1,538.6 points per round. On gates 2–3 it gained 848.3. I would investigate that difference before changing the commitment policy.

The captain has demonstrated useful effects, the autonomous controller is competitive, and further tuning against these same opponents risks fitting the development seeds. Version 2 is ready for the independent cross-team comparison.

## Additional measurements

Against full Hunter, hostile credit per 100 active armed-unit ticks rose from 11.89 with opening-only to 15.16 with full coaching, a paired gain of **3.28 [2.18, 4.37]**.

Concentrated fire and depleted Runner engagements could not be measured from the existing segment records. The sprint record explains the additional post-match evidence each would require.

## Accounting and verification

- Four previous development or tuning runs preceded this matrix.
- The new run completed 3,026,248 ticks in 202.044 seconds. All 1,728 matched openings agreed.
- Ledger totals are **five runs, 16 entries**, covering 4,536 segments and 3,969,871 ticks. No unentered games.
- No held-out seeds played. Shared totals untouched.
- Release build, output checksums and `git diff --check` passed. No behaviour changed, so the existing passing `just check` stands.
- An incidental `python -B --version` probe failed with `The file cannot be accessed by the system.` No build, evaluation or file-writing operation was refused.

## Wrote

- `apply_patch` — `sprints/013-switchback.md`, the only tracked file changed since the commit. It includes all 18 comparisons, every gate pair and assignment, intervals, bonus contributions and prior exposure.
- `krobots-eval` — `eval/ledger.jsonl` and `eval/out/20261228T205035Z-6f6bbee7-39220-0/`.

No `decide-with-Ken:` lines.

**Ready to freeze Switchback version 2.**