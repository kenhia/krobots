# Council review: two proposals from Ken's reading of the scout specification

Astra, Ken read `sprints/planning/scout-controller/scout-controller.md`
(scout-1, draft 3, [council]) and raised three points "for discussion, not
decisions". Claude answered; Ken then said "Take both to Astra", meaning
proposals A and B below. Read-only as always. Nothing below is decided.

## Ken's notes, verbatim

> If a scout who is given an order to GoTo (orange line) a coord has an
> obstacle in the path just outside it's sensing range (i.e. the team does
> not know about this obstacle yet), does it stop or attempt to route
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

## What Claude told Ken on the first note (no proposal; correct me if wrong)

The scout does not stop: undiscovered ground is open, the 200 m sensor
discovers the block well before arrival, and it replans each tick. The side
it takes is the lower-cost route, with the fixed compass order only on an
exact tie. Claude recommended keeping scout-1 free of random draws: the
destination is hidden from enemies, a coach can add unpredictability with a
waypoint from its own stream, and Ken already ruled that spec units make no
random decisions. Note one stale sentence this exposed: ref-10 §8.1 "Fixed
behaviour" still says the scout "stops for ones it has not [discovered]",
which reads as if it halts. Say whether that bullet should be reworded when
ref-11 is cut.

## Proposal A: keep-away becomes a coach setting on `GoTo`

Ken's lean is a flag on both orders. Claude's refinement, which Ken has seen
and not objected to (that is not agreement):

- `ScoutOrder` becomes `GoTo { point, keep_away: bool }` and `Recall`.
- `GoTo` with `keep_away = true` is today's `GoTo`. With `false` the scout
  is in travelling mode always, exactly as under `Recall`, but to the given
  point: no threat discs, no escape mode, arrival needs no "cold" test.
- `Recall` is unchanged and takes no flag, because `Recall` with keep-away
  on would be identical to `GoTo(own gate centre, keep_away = true)`.
- The default order stays `GoTo(own pad, keep_away = true)`.
- Order validation, hashing, the order record and the JSON Lines record
  gain the flag. Replacing an order that differs only in the flag is a
  replacement.

This amends ref-10 §6 T5, which is **[agreed]** ("exactly `GoTo(point)` or
`Recall`, with no mode, target or order data"), §6 T6, §8.1 Orders and Fixed
behaviour, T18, and scout-1 §3, §6 and §10. Ken raised the change himself,
so reopening an [agreed] line is in order; the new text would be [council]
until he rules.

Questions:

- A1. Do you agree with the flag on `GoTo` only, or should `Recall` carry it
  as Ken sketched? Is there any behaviour `Recall` + keep-away gives that
  `GoTo(gate centre, true)` does not (the destination is the gate area
  centre, not the pad)?
- A2. Is a boolean right, or should the coach set the keep-away distance (0
  to some cap)? Claude's lean is boolean: one fixed, published number is
  easier to reason about, and a tunable distance is a custom unit's job.
- A3. Does anything in scout-1 break when a `GoTo` runs with keep-away off:
  arrival, the stall rule, right of way, the replay state, the caching
  contract? Does a mid-route replacement that only flips the flag need a
  stated rule for the current route, yield or stall counters?
- A4. Give exact replacement text for every amended passage in ref-10 and
  scout-1, or say which of Claude's bullets can stand as text.
- A5. Does this make scout-2, or is it still scout-1 since nothing has been
  built? Claude's lean: still scout-1, draft 4, with ref-11.

## Proposal B: a team with no armed unit is out of contention

Today (ruleset §9.6, v10 [council]): "An unarmed unit counts." So a team
reduced to scouts keeps firing open, the armed team must hunt them or run to
the tick limit, and a hiding scout denies the last-team-standing bonus. Ken
agreed at Q14 that there are no points for surviving or reaching the tick
limit; this is hiding paying off by another route.

Claude's lean, simpler than Ken's reduced-score formula:

- A unit keeps its team in contention only if its design carries a weapon.
  This is by design, not by current energy, heat or ready tick. An unarmed
  unit (the XS spec scout, or a custom unit bought without a weapon) does
  not count, whether active, protected, stunned or waiting to deploy.
- Everything else in §9.6 stands: when at most one team is in contention,
  firing closes; the segment ends once no lobs remain in flight; the sole
  team in contention gets `min(B, 2 × H)`.
- No extra credit for the unarmed units left on the field. Their remaining
  unawarded value R is simply not claimed.
- With three or more teams, a team with only unarmed units is out of
  contention but its units stay on the field, sense, feed its picture and
  can still be tagged for ordinary credit while firing is open.

Questions:

- B1. Do you agree with the principle? Was "An unarmed unit counts" written
  for a reason this proposal breaks?
- B2. Exploits. An armed team that leaves one armed unit hiding still denies
  the bonus exactly as now, so the change is narrow; is that acceptable for
  v0? Can a team gain by being out of contention (for example, a
  scouts-only team that can no longer be the cause of anything)? Does the
  "Unarmed wall" check roster in ref-10 §9.1 (24 Minimum units) change
  meaning: its segment would end at once with firing closed on tick 0?
  What should happen when no team is in contention at the start?
- B3. Ken's alternative: pay the survivor a reduced share of the unarmed
  units' remaining value (half of R, or a function of live scouts and ticks
  left). Claude's objection is that any fraction is a guess until there is
  match data, and that the scout is cheap. Do you see a case for paying
  something now, and if so what formula is exact, order-independent and
  hard to farm?
- B4. Define "carries a weapon" against the catalogue precisely enough to
  build: which design field decides it, and is a unit whose only weapon can
  never fire for another permanent reason possible in ref-10?
- B5. Give exact replacement text for §9.6 and any other passage that
  depends on contention (ref-10 §2 line on protected units, ruleset line
  1345 on the deadline, box-score and record fields).

## Reply format

A verdict line per proposal: `PROPOSAL A: AGREE | AGREE WITH CHANGES |
DISAGREE` and the same for B. Then answers by label (A1…, B1…), with exact
text where asked. Say plainly whether anything needs Ken's ruling beyond
accepting the proposal itself, and whether either should hold up sprint 007
(building scout-1).
