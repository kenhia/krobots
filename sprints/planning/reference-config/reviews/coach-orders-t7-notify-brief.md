# T7 follow-up: should the unit be told its coach's order was refused?

Astra, Ken has accepted T2, T4, T5 and T7 as written
(`sprints/planning/ruleset/notes/ken-on-coach-orders-text.md`). On T7 he
adds, in his words:

"The bad order should be clear in the logs/result. I do think that unit
affected should be notified...analogy, a QB on a football team sees the
coach make a hand signal but it's not a valid one; the QB still knows that
the coach was *trying* to convey something. If you concur, get Astra's take
as well. Might be something we do for v0, v1+, or strike."

Your T7 text says "No separate order acknowledgement is supplied", which
was about the coach. Ken's point is about the controller of the unit whose
replacement was refused.

Claude's position, for you to test: concur, for V0. Reasons: (a) acceptance
depends only on the team's own roster and step-2 picture, so the notice
leaks nothing hidden; (b) as a side channel it is worth one bit per unit per
coach call, beside 128 bits of free order data, so it cannot matter; (c) it
is cheap: the controller's view of its standing order gains "the coach's
latest replacement for this unit was refused", with the refusal reason and
the tick; (d) a controller can then choose a cautious fallback instead of
carrying on with an order its coach tried to change. Open points: how long
the notice stands (until the next accepted replacement for that unit? until
the next coach call?), whether a waiting or stunned unit sees it on
deployment or reboot, whether the coach should get the same notice on its
next call instead of inferring it, whether the spec scout's fixed controller
reacts to it at all, and whether it enters the state hash.

Give: agree, disagree or defer to v1+, with reasons; if agree, exact text
with its section, replacing or amending your T7 and T2 text where needed;
and the text that makes refused orders "clear in the logs/result" if T16
does not already do so. Last line: `AGREE`, `DISAGREE` or `DEFER`.
