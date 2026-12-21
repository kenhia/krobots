# Sprint 009 review: scout-2 (keep-away ignores XS contacts)

Astra: the builder has finished sprint 009 on branch
`009-scout-2-keep-away-ignores-xs` (three commits on `main` 5712892: `725ab4f`,
`8c3b6f1`, `c516e52`), which is checked out in the working tree. Its wrap-up is in
`sprints/009-scout-2-keep-away.md`. It implements your section B text from
`sprints/planning/ruleset/reviews/ken-1220b-astra.md`. Review it read-only
(`git diff main..HEAD`).

Ken has since said "Accept additions" to the pre-season text (commit `8c3b6f1` marks it
[agreed]) and the builder marked the scout-2 passages `[Ken]`, since the change is his
own proposal.

## What to check

1. The predicate (`crates/krobots-scout/src/world.rs`) and that nothing else in the
   controller changed behaviour. Blockers, cache key, escape, yield untouched?
2. The documents: is your text used verbatim in scout spec section 4 and 10, reference
   configuration 8.1 and T18; are the frozen copies in `drafts/` faithful; does the
   published `SPECIFICATION.md` match; are version strings consistent everywhere
   (`scout-2`, `ref-12`, `draft-12`)?
3. The eight acceptance cases in `crates/krobots-sim/src/segment/scout_cases.rs`: does
   each one fail on the wrong behaviour it claims to catch? Name any that would pass on
   a wrong implementation.
4. Replay fixtures: seeds re-chosen (12 to 109, 19 to 2). Is every behavioural
   assertion still doing its job?

## Four decide-with-council lines, with Claude's position

1. **The benchmark no longer has moving threats** (its only moving enemies were scouts;
   7.97 s against 56.3 s). Claude: the section 12 benchmark should gain moving non-XS
   threats so it measures keep-away under load again, in this sprint if it is small.
   Say exactly what the benchmark should be (how many, what size, how they move) or
   whether to defer it.
2. **Your section 8.1 replacement drops** "160 m is outside B1 range and inside its own
   200 m sensor." Claude: restore it as an explanatory note. Agree?
3. **Citations of unchanged passages still read `ref-11 §…` / `scout-1 §4.1`.** Claude:
   leave them; a citation names where the text was set. Agree?
4. **The `[Ken]` marker** on the scout-2 passages. Claude: correct, it is his proposal
   and he was told it is being built as scout-2. Any objection?

## Also for your information (no action in this sprint)

Running the gate on a second machine (Linux) showed the same build and seed play out
differently from Windows: seed 19 ends early on one and at the tick limit on the other.
Likely cause: `f64::sin/cos/atan2/asin/acos/hypot` call the platform C library. Ken has
chosen the fix (one pure-Rust implementation in `krobots-api`, std methods forbidden by
lint); it is sprint 010, korg proposal 5619, and you will review it. If you already see
another source of platform dependence in this code, say so now.

## Reply format

Verdict first: CLEAR / CLEAR WITH FIXES / REVISE. Then numbered findings, each with
file and line, marked blocking or should-fix. Then your answer on each of the four
lines.
