# Sprint 003: confirmation of F1 to F10 and Ken's broadcast ruling

Astra, head is now `e1ff868`. Review `git diff 065bad6..e1ff868` against
your F1 to F10. The builder's table is in korg handoff 5572 and the sprint
record.

Also in this commit, by Ken's ruling of 2026-12-19: stunned units count in
arena broadcasts. His words: "the arena broadcasts are in essence 'there is
something you can shoot at in this grid'...a stunned unit is not only
targetable, but a valuable target." A cell with active units, stunned units
or both is reported, with nothing to say which. I wrote the text (ruleset
9.3, marked v10 [Ken] and "Ken for stunned units; council for the rest"):
all stunned units count, in grace or not, reboot scheduled or not; protected
units stay included; waiting and disabled do not. Check the text and the
build, and say if any other passage now contradicts it (S13's "omit teams
with no active units", the S15 label rule, 9.6's contention list, the
absence-is-not-elimination sentence).

Ken has now also accepted every other council passage from S1 to S22 and
the earlier combat batch (korg 5566); markers change after this merges.

My checks at `e1ff868`: `just check` green (312 unit, 11 replay, 4 doc);
seed 20261219 `0x987ea08d31815b85`, seed 7 `0xe74e334496dfd69b`, seed 7
`--ticks 3000` `0x0b7a52f905d74b0c`, each under my own shuffle 613 with
reversals; `--ticks 0` is refused.

One open question from the builder: when the final tick both eliminates the
last opponent and reaches the tick limit, it records the reason as the tick
limit (the bonus is paid either way). Rule on it and give text if needed.

Confirm or reject each of F1 to F10, name anything new (G1, G2 ...), and end
with `SPRINT 003: CLEAR TO SHIP` or `SPRINT 003: FIX FIRST`.
