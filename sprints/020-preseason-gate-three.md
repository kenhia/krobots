# 020 · Finish the first preseason and investigate gate 3

> Agreed. Ship sprint 019 and play the remaining 180 games with the same teams and build. Then let's dig into what's happening at gate 3 in the three-team games.

## Before the second set

Keep the original release runner from `06e8b4143972` and the
[opening group](019-preseason-three-passes.md). We checked the binary
checksum and the source tree. No engine, team or configuration change.
Run the [remaining passes](planning/preseason-01.csv) in order, using
three workers. Check the same three assignments per pass with one
worker each and import reproductions separately.

Gate 3 earned two of the first 72 trio survival awards. Before looking
at the new results we chose to check first hostile hits and whether
two opponents hit the same team's armed units before the first
elimination. Compare the gates within each game. An early attack on
a scout need not mean the armed force is under pressure.

## Scheduled results

The [six-pass report](../docs/eval/preseason-01/through-6/README.md)
includes every fixture, final practice tables and the field study.
The same four teams played the second 180 games without failures or
retries. All nine selected replays matched their game reports including
seeds, scores and final hashes.

| Pass | Games | Ticks | Elapsed | Replay games | Replay ticks | Replay elapsed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [1108](../docs/eval/preseason-01/pass-4/attempts.csv) | 60 | 69,888 | 41.789 s | 3 | 3,209 | 2.573 s |
| [1109](../docs/eval/preseason-01/pass-5/attempts.csv) | 60 | 66,957 | 36.591 s | 3 | 2,942 | 2.894 s |
| [1110](../docs/eval/preseason-01/pass-6/attempts.csv) | 60 | 72,775 | 38.354 s | 3 | 3,534 | 2.753 s |

## Replaying and testing layouts

The [observation example](../crates/krobots-run/examples/gate_pressure.rs)
linked to the original release libraries. We matched 144 archived
trios before using their valid hostile hits, then played three separate
diagnostic variants. All three passed the field checks. We kept the
Crossroads name as the seed key, labelled each variant separately and
verified the derived seed for each assignment. Only the observer used
the diagnostic layouts. No simulation, team or competition field changed.

| Additional work | Games | Ticks | Workers | Elapsed |
| --- | ---: | ---: | ---: | ---: |
| Matched trio reproductions | 144 | 197,986 | 6 | 79.708 s |
| Mirror obstacles | 144 | 199,403 | 10 | 42.098 s |
| Open, same starts | 144 | 189,391 | 10 | 26.656 s |
| Open, equally spaced starts | 144 | 188,458 | 10 | 22.283 s |

The [ledger totals](../docs/eval/totals.md) include the three passes
and their replay batches, six more reproduction batches linked to
their original passes, and three labelled diagnostic development
batches. No diagnostic or reproduction earned practice points.

The example takes a competition seed, three roster-name and gate pairs
in entrant order, the expected segment seed, then the original hash
or a diagnostic name (`mirror`, `open`, `equal`). It also accepts
`check-fields` alone. Each line after the header gives hit tick, source
gate, target gate and whether the target was armed. The original files
were grouped as `pressure-N/ABC-123.txt`, the variants as
`MODE/N-ABC-123.txt`, with pass number N, fixture ABC and assignment
digits in entrant order. The [opening analysis](../tools/gate_pressure.py)
and [layout analysis](../tools/field_comparison.py) accept that root with
`--extract`. Without this flag they read the compact, published tables.
Run `just check-preseason` to check those tables and the round archives
without playing. Record any reruns separately.

## Council review

Fable reproduced the first-elimination and bonus counts. Its first
manual tally of placements differed. We summed exact assignment
scores independently of the collector. Fable then recounted with
team names attached to each score, confirming both practice tables.
The strongest evidence concerns the starting layout. The open field
also has a left–right difference, so cover alone cannot explain it.
We recommend smaller changes to one coordinate at a time, with the
same scoring and a breakdown by team. No rule or map change.

Separately, the chair and Fable reviewed the viewer's sample.
The [box score decision](../docs/box-score-contract.md) assigns the
typed record, timeline and JSONL to the runner and presentation to
the viewer. The export remains to be implemented.
