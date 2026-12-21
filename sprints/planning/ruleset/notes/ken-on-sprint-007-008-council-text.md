# Ken on the council text added during sprints 007 and 008

2026-12-20. Claude walked Ken through six clarifications Claude and Astra had
agreed while the scout controller (sprint 007) and armed contention (sprint
008) were built, one at a time (korg work item 5608). His replies are
verbatim.

## The six

| # | Where | Clarification | Ken |
| --- | --- | --- | --- |
| 1 | Scout spec §6, *Aim point* | A grid route includes its start node `S` as `P1`, including when `S = T`; a direct route consists of `D` alone. | "Accept" |
| 2 | Scout spec §8, *Stall* | A reset for a gap or a changed order establishes the new low on the same call; a call on which a stall triggers leaves the tracker clear. | "Accept" |
| 3 | Ruleset §8, after K1 | The fixed scout controller is a league program; its failure is a league failure recorded against its version, with no team fault, and the run gives no competitive result. | "Accept." (with the pre-season proposal below) |
| 4 | Scout spec §4 item 4 | A stunned XS contact is assumed to have the XS spec scout's radius. | "Accept...but," (with the keep-away note below) |
| 5 | Scout spec §3 | Two destinations are the same exactly when their coordinates are bitwise equal, compared on the effective order. | "Accept" |
| 6 | Ruleset §3.1 | Diagnostic admission applies to the whole segment, which never gives an official result. | "Accept." (with the idea below) |

Each is now marked [agreed] with the date.

Not ruled on: the definitions of the elimination statistics in ruleset §9.5
(elimination tick, unarmed units left and their value, friendly
involvement). They stay [council].

## On clarification 3: a pre-season

> Accept. On failures in general - I propose we have a "Pre-season" during
> which we shake out both issues with spec units (just scout-1 for now) and
> team coding issues. Any crash is inspected by the council and, at our
> discretion, we may issue a notice that generalizes the problem that was
> encountered without discussing which team encountered it (we may choose
> not to if such disclosure reveals a novel tactic/strategy)

Ken on the additions (results do not count, a spec-unit fix gets a new
version, teams may fix code between pre-season matches, failure-record
access): "Accept additions"

## On clarification 4: keep-away and enemy scouts

> Accept...but, I would code the scout so it only does "keep-away" from non
> scout units. All the teams will know (until/unless we release another XS
> spec unit or allow teams to build XS) that an XS means "scout". As both
> scouts should see each other at same time, I don't see a benefit from
> keep-away from other scout (feel free to push back)

Claude did not push back: keep-away from an unarmed unit protects nothing,
does not hide the scout (it senses to 200 m and keeps 160 m), and lets a
team herd an opponent's scouts with a scout of its own.

Ken, asked to confirm it as released scout-2 behaviour ("Do you confirm
keep-away ignoring enemy scouts as the released scout-2 behaviour?"):
"Confirm scout-2"

## On clarification 6: a scouts-only third team

> Accept. The description does open something up in my mind: a match
> between two "real" teams and a third that is just scouts with a "coach"
> written by the council. The third team would never win and any scouts
> left over at end of match don't add to score, *but* scouts stunned or
> disabled *during* the match do score points. Something for later.

Parked as a brainstorm in korg.

## Where each landed

See `../reviews/ken-1220b-astra.md` for Astra's review of the pre-season and
keep-away proposals, and the ruleset and scout specification for the text.
