# 019 · Three passes on Crossroads

> Agreed. Ship sprint 018 and play the next 120 games with the same teams and build. Let's see if the Switchback and gate 3 patterns hold up.

## Before play

Use the [opening pass](018-preseason-opener.md) release binary from
clean build `06e8b4143972`. Its bytes match the original release output.
The shipped sources and dependencies are unchanged. Longwatch v1,
Switchback v2, Firefly v2 and Pharos v4 use the same deployments on
draft-12, ref-12, scout-2 and krobots-maths-1. Each match runs all six
assignments with three workers and the standard 6,000-tick limit.

Follow the [schedule](planning/preseason-01.csv) for 1106 and 1107.
Check each pass and ledger before continuing. For both seeds we chose
three replays in advance, with Switchback at gate 3 against Longwatch
at 1, Pharos at 2 and both together. Keep the gates when the IDs swap.
Stop after pass 3.

## What happened

The [three-pass report](../docs/eval/preseason-01/through-3/README.md)
shows each seed, cumulative placement and the gate breakdown.
Switchback finished last in every trio with Firefly. It won both new
rounds with Longwatch and Pharos. Gate 3 earned one trio bonus on
1105, one on 1106 and none on 1107. Its team went out first in 41 of
the 72 trios. We extended the collector to check elimination records
against final contenders. That lets us separate early exits from
survival after the first team goes out.

## Accounting

| Seed | Games | Ticks | Elapsed | Replays | Replay ticks | Replay elapsed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [1106](../docs/eval/preseason-01/pass-2/attempts.csv) | 60 | 71,089 | 34.025 s | 3 | 3,773 | 2.819 s |
| [1107](../docs/eval/preseason-01/pass-3/attempts.csv) | 60 | 73,265 | 35.866 s | 3 | 5,725 | 6.001 s |

All 120 games ended by firing closure. No errors, missing games,
duplicates or retries. All six replay reports matched the originals
including the final state hashes, with only the heading and log
destination changed. The order and draw logs stay private.
The [ledger](../docs/eval/totals.md) counts each pass once
(`import-019-preseason01-pass2` and `import-019-preseason01-pass3`)
and the respective child batches `import-019-preseason01-replays2`
and `import-019-preseason01-replays3` separately. The cumulative ledger
also includes six intervening viewer reproductions.

Run `just check-preseason` to verify all three archives and reproduce
the tables. Run `just watch-switchback` to compare Switchback against
Longwatch at the same gates on both new seeds.

## Council check

Fable independently read the header, assignment, ending and round
score data. We agreed on the two tables, gate counts and the 12
reversals across 36 comparisons. A recount caught a missed 2,000
for Switchback in LSF on 1107. Its trio bonus total is 6,000.
We also reconciled how to rank teams without bonuses. Summing combat
before ranking a whole seed would change the unit of competition.
Awarding points within each six-game round puts Switchback fourth
on combat alone, one point behind Pharos.

The group meets the plan's integrity and version conditions. Both
reviewers recommend finishing the rotation on 1108–1110 with the
same build. Retain all comparisons. Investigate how teams at gate 3
come into contact and get eliminated before considering any change
to the field, teams or scoring. Work item 5677 stays open.
