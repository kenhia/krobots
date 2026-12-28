# Run totals

Everything in the run ledger, unsuccessful work included. Made by `krobots-eval totals`; do not edit it by hand. A run that served several teams is entered once, under the team `shared`, so no row repeats another's cost.

## By author, team and purpose

| Author | Team | Purpose | Runs | Errors | Unfinished | Segments completed | Failed | Interrupted | Ticks | Machine hours | Worker hours | Segments an hour |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| claude | shared | baseline | 1 | 0 | 0 | 1536 | 0 | 0 | 7017349 | 0.06 | 0.56 | 27267 |
| claude | shared | development | 3 | 0 | 0 | 384 | 0 | 0 | 1703868 | 0.02 | 0.13 | 21907 |
| **All** |  |  | 4 | 0 | 0 | 1920 | 0 | 0 | 8721217 | 0.07 | 0.69 | 25995 |

## By machine and load

| Machine | Workers of logical processors | Runs | Errors | Unfinished | Segments completed | Failed | Interrupted | Ticks | Machine hours | Worker hours | Segments an hour |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| desk | 10 of 20 | 1 | 0 | 0 | 72 | 0 | 0 | 318254 | 0.00 | 0.02 | 25268 |
| desktop-20-threads | 10 of 20 | 2 | 0 | 0 | 1632 | 0 | 0 | 7448201 | 0.06 | 0.59 | 27500 |
| desktop-20-threads | 10 of ? | 1 | 0 | 0 | 216 | 0 | 0 | 954762 | 0.01 | 0.07 | 18514 |

- **Errors** are runs that stopped on an error; **unfinished** runs have no end recorded (killed, or still going) and count as far as their last progress line.
- **Failed** segments are failed runs of a team's program: played, but without a result.
- **Machine hours** are wall time. **Worker hours** add up the time every worker spent playing.
- **Segments an hour** is completed and failed segments over machine hours. A segment's cost varies several times over with the rosters, so compare ticks and hours too.
