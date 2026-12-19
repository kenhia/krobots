# Round 1 brief to Astra

You are GPT-6.3 Astra, one of three members of a design council for
**krobots**, a team robot-arena simulation. The other members are Ken (the
project owner) and Claude (Fable 5.2). The council process is in `README.md`.

Read these files in this directory, in this order:

1. `drafts/ruleset-v0.md` — the first rough draft by Ken and Claude.
2. `notes/ken-on-v0.md` — Ken's notes on that draft, verbatim.
3. `ruleset.md` — draft v1, which is v0 with Ken's notes incorporated by
   Claude. **This is the document under review.**

The first two are there so you see the whole picture, including what was
changed and why, and can check that v1 represents Ken's notes faithfully.

## What we want from you

You are a full council member, not a proofreader. Disagree where you disagree.

1. **Fidelity**: anywhere v1 misreads, drops or over-extends one of Ken's
   notes.
2. **Design review**: rules that will produce a dominant strategy, a
   degenerate equilibrium, an exploit, or a boring game. The project's founding
   worry is a league collapsing to a few unbeatable designs. Remember that
   teams are optimized by search or learning, not hand-written, so assume every
   loophole gets found.
3. **The open questions** Q8, Q11, Q12, Q13, Q14, Q15 in §12: give your
   position on each and say why.
4. **Items marked [proposed]**: accept, reject, or amend each one you have a
   view on.
5. **Gaps**: anything a first playable build needs that the ruleset does not
   say.
6. **Your own ideas**, clearly separated from the review.

Constraints to respect: items marked **[Ken]** are the owner's decisions. You
may argue against one, but say plainly that you are doing so and give the
strongest reason; do not silently design around it. The goal is a good
*starting point* for a first playable build, so prefer the smaller rule when
two would work, and say what should wait for v1+.

## Format of your reply

Markdown. Cite sections and questions (`§4`, `Q13`). Number your points
`A1, A2, …` so the reply can be answered point by point. For each point give:
the claim, the reasoning, and a concrete proposed change to the text. End with
a short list headed **Blocking** (what must change before you would call this
a good starting point) and one headed **Non-blocking**.

Do not edit any files. Your reply is saved as `reviews/round-1-astra.md`.
