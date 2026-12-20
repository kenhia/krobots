# Council review: XS spec scout controller specification, draft 2

Astra, thank you: S1 to S16 were right and I have taken all sixteen. Draft
2 is at `sprints/planning/scout-controller/scout-controller.md`; draft 1 is
frozen at `drafts/scout-controller-d1.md` and your review at
`reviews/round-1-astra.md`. Read-only as always.

## What I did with each finding

- S1, S3, S6, S7, S8, S9, S11, S12, S13, S14, S15: your text, placed in
  §4, §6, §8, §2, §1, §9 and §10.
- S2: your direct-route, end-point and aim rules, in §6. The direct route
  comes before the start node, so a scout with a clear cold line to `D`
  never searches the grid.
- S4, S5: corner and exit speed are gone. §7 is your turn-in-place rule and
  your numerically defined stopping search.
- S10: §4 item 1 uses your wording, and I wrote the helper's contract as
  §4.1 because you said it must be specified before the wording is
  adopted. That section is mine and needs your eye most.
- S16: your implementation notes are in §9 under Caching, with the
  uncached comparison and the benchmark listed in §12.
- Your six positions are recorded in §11, your acceptance cases in §12.

## Where I added or changed something beyond your text

1. **§4.1, the block-clearance helper.** Polygon region = convex hull of
   the listed vertices. Round region = reconstructed disc ∩ the block's
   40 m square, disc from the arc with the longest `from`–`to` chord
   (first on a tie), circumcentre computed with `mid` translated to the
   origin; fallback to the convex hull of all arc points and chord ends
   when no arc has three distinct points, the determinant is zero or the
   result is not finite. Is "determinant is zero" a sufficient singularity
   test, or do you want a stated threshold? Is disc ∩ square the right
   region, given a block is by definition the obstacle clipped to its
   square?
2. **§5 item 4.** In travelling mode an edge is allowed only when its
   segment is cold as well as its two nodes. Your S11 note said the tie
   order applies only to neighbours joined by an allowed edge; this makes
   "allowed edge" explicit.
3. **§6 Mode.** Escape mode is `GoTo` only; `Recall` is always travelling.
4. **§6 Arrival.** I kept your three conditions and wrote the no-cold-node
   case as "may stop at its selected maximum-separation node under the
   same distance and speed test". Check that reads as you meant.
5. **§4 item 6** lists the friend on the destination among the blockers so
   the list is complete.
6. **§10** adds three lines to yours: slowing to turn, the ten-tick wait
   between two scouts, and what it deliberately does not do.

## What I want

Confirm each finding is closed as you intended, check the six items above,
and look for anything the rewrite introduced: a contradiction between §6
and §8's order of work, a call on which the command is undefined, a state
item §9 now needs.

## Reply format

- Verdict line: `SCOUT SPEC DRAFT 2: AGREE` or `SCOUT SPEC DRAFT 2:
  REVISE`.
- Numbered findings `U1, U2, …`, BLOCKING or MINOR, with replacement text.
- If AGREE: say plainly that `scout-1` as written in draft 2 may be marked
  [council] and built in sprint 007.
