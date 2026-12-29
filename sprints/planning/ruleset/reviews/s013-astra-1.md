**Switchback is ready for the steward to commit.** Version 2 is built, registered and tested. The headline development matrix awaits the clean commit.

## What I built

The published roster and deployment order are unchanged. Four Lookouts and five twin-beam Runners cost **988 credits**.

The coach coordinates two wings and a reserve, selects targets, estimates whether Runners can afford to join an engagement, and manages withdrawal and regrouping. Autonomous pilots independently patrol, navigate discovered obstacles, investigate sightings, manage energy and fight.

Two departures from the published sketch are recorded in `sprints/013-switchback.md`.

- I omitted the unused stationary-defence mode.
- Withdrawal uses charge thresholds instead of a fixed timer, allowing units that fire during retreat longer to recover.

## Gate

Offline `just check` passed. **614 tests passed, one benchmark ignored.** All seven Switchback tests passed. Every existing pinned hash is unchanged.

## Development results

These are paired changes in round margin, pooled equally across all three gate pairs and both assignments, with 95% intervals. All opponents used their designated rosters.

### Version 2 — eight development seeds

| Opponent | Full − opening-only | Full − autonomous |
|---|---:|---:|
| Hunter full | +387.5 [70.7, 704.4] | −81.8 [−221.1, 57.5] |
| Hunter autonomous | +1057.2 [191.6, 1922.7] | +431.0 [34.2, 827.9] |
| Switchback full | −104.8 [−1222.0, 1012.5] | +1234.8 [−146.2, 2615.8] |
| Switchback autonomous | +424.0 [−757.3, 1605.3] | +640.3 [−547.6, 1828.2] |
| Switchback opening-only | +108.8 [−996.9, 1214.5] | +367.5 [−1453.3, 2188.3] |
| Wanderer | −51.1 [−378.9, 276.6] | −186.5 [−316.1, −56.9] |

**The coach has something to contribute, but its opening needs scrutiny.** Against full Hunter, adaptive coaching improved combat margin by 137.5 [39.9, 235.2], with another 250 points of mean advantage through the survivor bonus. Yet the autonomous team still achieved the highest mean margin. All three variants won 24/24 rounds.

Against autonomous Hunter, full won 23/24 rounds and both controls won 21/24. Against full Switchback, full won 14/24, opening-only 13/24 and autonomous 9/24. The self-play intervals remain wide.

I would retain the autonomous controller unchanged as a serious experimental control.

### Version 1 — four development seeds

| Opponent | Full − opening-only | Full − autonomous |
|---|---:|---:|
| Hunter full | +291.5 [−421.8, 1004.7] | +252.3 [−441.6, 946.2] |
| Hunter autonomous | +616.8 [−1371.7, 2605.3] | −70.6 [−489.6, 348.3] |
| Switchback full | +129.3 [−3627.2, 3885.9] | +862.2 [−1883.8, 3608.3] |

The sprint record includes all 27 paired comparisons, including opening-only versus autonomous, placement and combat intervals.

## Ledger

| Run ID | Purpose | Segments |
|---|---|---:|
| `20261228T203235Z-f7df01e9-31000-0` | v1 development | 72 |
| `20261228T203255Z-deec6f8e-42872-0` | v1 tuning | 144 |
| `20261228T203436Z-62d9a68c-43908-0` | v2 tuning | 432 |
| `20261228T203752Z-b0b04edb-47040-0` | v2 development | 432 |

Four runs, eight ledger entries, 1,080 completed segments, 943,623 ticks and 59.934 seconds of measured wall time. No failed runs, unentered segments, refused Switchback orders or controller faults. All 360 matched openings agreed on orders and draws.

No held-out seeds were played.

## Wrote

- `apply_patch` and local formatting — Switchback's seven files under `crates/krobots-teams/src/internal/switchback/`, the four shared registration and roster files, and `sprints/013-switchback.md`.
- `krobots-eval` — `eval/ledger.jsonl` and the four generated result directories under `eval/out/`.
- Gate output — `.scratch/s013-check.log`.

No sandbox refusals. No `decide-with-Ken:` lines. No commit, branch change or push.

**Ready for the clean-commit development matrix.**