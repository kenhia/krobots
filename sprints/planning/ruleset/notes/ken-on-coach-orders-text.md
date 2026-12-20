# Ken on the coach and orders council text

Ken's rulings, in his words, on the new decisions in ruleset v11 and
reference configuration ref-10 (korg work item 5581). Source text:
`../../reference-config/reviews/coach-orders-pre-astra.md`.

## 1. What the coach and controllers receive (T2)

2026-12-19: "Accept, but I see some more advanced teams (we can defer for
v0) that could thrive on inter-unit communication. The balance (which we can
also defer for later) is we want to keep the coach necessary. Not sure we
need a WI for this as it feels a bit YAGNI."

No work item filed, at Ken's word. The idea is recorded here and in ruleset
11.2 only.

## 2. How orders are addressed (T4)

2026-12-19: "Accept. One of our examples should include a simple
implementation of a group within coach code (create_group,
add_unit_to_group, remove_unit_from_group, send_group_order or something
similar, the send_group_order would simply send the order to each unit in
the group)"

To do in the coach and orders build: one reference team's coach carries
such a group helper, written as an example for managers.

## The spec scout's controller is open to read (T17)

2026-12-19, on the summary line "A team can't replace or inspect it": "I do
think all teams should be able to inspect the scouts (and any future "spec"
unit we provide). It's knowing how the spec unit will act that gives the
team manager the knowledge to make the decision to use this or build their
own scout on a S chasis; it also gives a concrete example of coding a scout
unit. I see this as analogous to spec components in F1 racing, the team
can't change the component (for some of them anyway), but they are given
all the specs."

Recorded in ruleset 3.2 as a [Ken] passage. Claude's reading of how it sits
with the council text: "inspect" there meant a team's program reading a
running scout's private memory during a segment, which stays closed; the
source and specification are published to every manager.

## 3. What makes an order legal (T5)

2026-12-19: "Accept. Somewhat interestingly, I'm looking at Rattle in
another session, a "research preview" of a language based on Rust syntax
that includes proofs...with Rattle it might be possible to prove the code
only produced valid orders (could do with Rust, just more setup).

The example you gave, waypoint inside an obstacle, does make me think about
"real movement orders". At times they included alternate routes for both
real possible issues and contrived ones (during an exercise a bridge might
be marked with tape as "destroyed"). Might be something to add later...but
I'm thinking we make the team managers ask for it...so the WI from this is
not to allow alternatives, but to have as part of the instructions to team
managers "what features/changes would you like to the ruleset/code/etc.?"
and have them (at their option) write a feedback to the "league
commissioners" as one of the wrap-up items when they create/edit their
team."

Alternate routes in an order are not added. The manager feedback step is a
work item.

## 4. A malformed order (T7)

2026-12-19: "Accept. The bad order should be clear in the logs/result. I do
think that unit affected should be notified...analogy, a QB on a football
team sees the coach make a hand signal but it's not a valid one; the QB
still knows that the coach was *trying* to convey something. If you concur,
get Astra's take as well. Might be something we do for v0, v1+, or strike."

Claude concurs with notifying the unit and has asked Astra
(`../../reference-config/reviews/coach-orders-t7-notify-*.md`).

Astra agrees for V0, with a qualification Claude accepts: the notice
carries the tick of the refusal only, not the reason or the refused order,
and is delivered once. The text is in as [council]; Ken has not ruled on the
delivery details.

2026-12-19, on the refusal notice as Astra and Claude wrote it (told once,
tick only, no reason, the coach not told): "Accept the notice"

## 5. What a team may know (T10)

2026-12-19: "Accept decision 5. If we don't have a "for later" WI, I foresee
during league play it might be interesting to publish a field and notify
teams in advance of the exact layout...the teams would not know what gate
they will be assigned. Thinking it would be interesting to see games where
the teams know the terrain."

Held for later in ruleset 11.2 and as a parked korg work item.

## 6. Randomness for teams (T13) — not yet ruled

2026-12-19: "FWIW, I'm not as concerned with exact reproduction of a round,
but understand why it can be a good thing.

I'm curious why we are steering toward each manager writing their own
generator rather than having a stock function that any team can use,
something like `get_team_random(team_id, ...)`"

Claude changed its recommendation to a simulator-supplied stream per
program and asked Astra
(`../../reference-config/reviews/coach-orders-t13-random-*.md`).

Astra agrees and withdrew its original T13. The replacement text (one
private simulator-supplied stream per coach and per team-written
controller) is in as [council]; Ken has not ruled on it.
