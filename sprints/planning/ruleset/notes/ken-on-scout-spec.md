# Ken on the scout controller specification, 2026-12-20

Ken read `scout-1` draft 3 and wrote the notes below, with a sketch of a
scout, its sensing circle, an obstacle just outside it and a `GoTo` line
running through the obstacle. Verbatim.

## His notes

> My scout questions/observations for discussion, not decisions.
>
> See image. If a scout who is given an order to GoTo (orange line) a coord
> has an obstacle in the path just outside it's sensing range (i.e. the team
> does not know about this obstacle yet), does it stop or attempt to route
> around? If it stops in a situation like I've drawn, then it "wastes" most
> of of it's movement until the coach responds. Fixing this *might* be a
> reason to allow the scout to read from the random stream (a scout that
> always routes to the left to go around an obstacle is "leaking
> information" to enemies, albeit in a way that is somewhat fair to other
> teams. The unbalance would occur between a team that has built a strategy
> around scouting against a team that has not). Note: I may be missing
> something as there's also mention of "block-clearance helper".
>
> Avoiding the enemy/herding. A variation of reconnaissance by fire is
> reconnaissance drawing fire. Fast moving hard to target unit(s) move
> through an unknown area to expose enemy positions. Should the scout have a
> mode where it does not back away from enemy units, instead putting itself
> at risk to quickly get the combat side of the team information? The
> flip-side of this is "Recall" that ignores keep-away. My lean would be
> that keep-away is a setting the coach can toggle, something like
> `goto(coord, keep_away=false)`, `recall(coord, keep_away=true)`
>
> Game resolution - as scout is a non-firing unit (and if we take this,
> apply to all non-firing units), then a round is essentially over if the
> opposing team(s) no longer have firing units and the team still having
> firing units has the high score. Should we consider a rule around this? If
> so, my take is that, especially for league/season, the team with remaining
> active combatants would get a reduced additional score (1/2 of the score
> they would receive if they hunted down the scouts? A score based on number
> of live scouts and the remaining ticks in the round? Some formula that we
> derive from testing on expected number of disables in time remaining?)

## What followed

Claude answered the first note (the scout does not stop; it stays free of
random draws) and gave a lean on the other two. Ken: "Take both to Astra".
The brief and Astra's reply are
`../../scout-controller/reviews/ken-notes-1-brief.md` and
`ken-notes-1-astra.md`. Claude then put three rulings to him:

1. The keep-away flag on `GoTo` (`GoTo { point, keep_away }`; `Recall`
   unchanged; a Boolean, not a distance).
2. Armed-only contention, regardless of score: only a unit whose design
   carries a weapon keeps its team in contention; the last such team gets
   the existing bonus and can still lose on points; nothing is paid for
   unarmed units left on the field. (This sets aside his reduced-score
   idea, which he was told.)
3. At least one armed unit per competitive entry (Astra's addition).

Ken: "Accept all three".

## Where they landed

| Ruling | Text |
| --- | --- |
| 1 | reference configuration ref-11 §6 and §8.1; scout specification draft 4 |
| 2 | ruleset v12 §9.5, §9.6, §10.3, §11.1; ref-11 §2.1 |
| 3 | ruleset v12 §3.1; ref-11 §9.5 (Armed wall; Unarmed wall diagnostic) |

His first note produced no rule change, only the reworded §8.1 bullet in
ref-11 ([council]).
