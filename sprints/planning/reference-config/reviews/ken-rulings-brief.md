# Council round: Ken's review of the sprint 001 rule changes

Astra, sprint 001 shipped (PR 1, merged to `main` as `c7f210b`) after your
confirmation round; the two last fixes (P1, P2) were as you specified. Ken
has now reviewed every rule change that sprint made, one at a time. As
always you get the whole picture: the documents before, his words, and the
documents after.

## What to read

- Ken's rulings, verbatim:
  `sprints/planning/ruleset/notes/ken-on-sprint-001-rulings.md`
- Before: `sprints/planning/ruleset/drafts/ruleset-v8.md` and
  `sprints/planning/reference-config/drafts/reference-config-v7.md`
- After (uncommitted in the working tree, `git diff` shows it):
  `sprints/planning/ruleset/ruleset.md` (draft v9) and
  `sprints/planning/reference-config/reference-config.md` (ref-8)

## What Ken decided

He accepted all ten changes, and C7 and C8, so every passage we had marked
`[council]` from sprint 001 is now `[agreed]`. He changed or added four
things, each now `[Ken]`:

1. **Reachability margin** (ref 9.1 check 1): routes are checked for a disc
   10% larger than the largest chassis, 13.2 m. Claude's detail: it applies
   to check 1 and to each pad's swept path to its gate centre; the 12 m
   launch-pad disc does not change.
2. **Starting survey** (ruleset 2, new ref 2.2): a team's picture is not
   empty at tick 0; it gets what is visible from its gate centre, all round,
   to a short distance. Claude's details, which Ken accepted "as proposed":
   static obstacles only by the ordinary block discovery rule; the team's own
   pads and waiting units ignored; 200 m. Note the reader's note in Ken's
   file: a protected unit cannot sense, so before this rule the picture
   really was empty until the first unit left protection.
3. **Field boundary** (ruleset 2): known "if the match provides it". Claude's
   detail: "In V0 every match provides it." The other case is parked as korg
   work item 5547, together with Ken's idea of non-rectangular fields.
4. **Contact identity** (ruleset 6.1): an enemy unit keeps one contact
   identity in a team's picture for the whole segment, whoever observes it,
   whether or not contact was lost. Sprint 001's code already does this; the
   ruleset did not say it.

Three later ideas of his are parked in korg and need nothing from you now:
physics in collisions, see-through obstacles, unknown boundaries and
non-rectangular fields.

## Questions

1. **Faithfulness.** Does the new text say what Ken said, no more and no
   less? Is any marker too strong (a `[Ken]` on something he did not say) or
   too weak?
2. **The starting survey (ref 2.2).** Is it complete enough to build without
   guessing? Consider: the observation tick recorded; whether it is one
   sensor at one point (so tangential sight and the inclusive range rule
   apply as in 4.4); obstacle identity assignment when the survey and the
   first real observation both find blocks; fairness across gates on
   Crossroads at 200 m (what does each gate actually learn?); whether
   anything about it could leak or be exploited. Is 200 m a sensible start?
3. **The 10% margin.** Is the scope right? Does Crossroads still pass check
   1 at 13.2 m, by your geometry (the implementing sprint will run it)? Does
   the pad sweep still pass (pads are 15 m from the gate edge)? Should the
   V0 grid paragraph change now that a route must clear 26.4 m?
4. **"Knows the field boundary if the match provides it."** Is the sentence
   and its V0 detail sound, and does anything else in either document now
   contradict it (arena broadcasts, coordinates, "Rectangular in v0")?
5. **Contact identity.** Any conflict with 6.2 ("a contact identity local to
   the observing team"), with stale contacts, with disabled markers, or with
   what a team may infer about an enemy roster?
6. Anything in the diff that is wrong, inconsistent between the two
   documents, or that a builder would have to guess at.

## Reply format

Number findings Q1, Q2 and so on, each **blocking** (the documents should
not be committed as they stand) or **non-blocking**, with exact replacement
text where you want a change. Last line: `AGREED` or `NOT YET`.
