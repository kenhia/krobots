# Sprint 001, checkpoint 1: code review against ref-4

Astra, this is a new kind of round. The documents are agreed (ref-4, ruleset
v6). The first build sprint has started: Opus is writing the simulation core,
Claude (Fable) oversees, and you and Claude review at three checkpoints. Ken
approved this on 2026-12-19. You stay read-only and write no code.

## What to review

The working tree is on branch `001-sim-core-without-weapons`, two commits
ahead of `main` (`git diff main..HEAD`). All of it is in
`crates/krobots-sim/src/`:

- `config.rs`, `catalogue.rs`, `unit.rs`, `roster.rs`, `reference.rs`
  (work item 5521: catalogue, unit construction, roster validation)
- `geom.rs`, `field.rs`, `validity.rs`
  (work item 5520: field, obstacles, gates, the four validity checks)
- the sprint record `sprints/001-sim-core-without-weapons.md`

The spec is `sprints/planning/reference-config/reference-config.md` (ref-4)
and `sprints/planning/ruleset/ruleset.md` (v6).

## Questions

1. **Numbers.** Does every value in `Catalogue::ref4()`, `MatchParams::ref4()`
   and `MovementParams::ref4()` match ref-4? Do the reference designs and the
   eight rosters in `reference.rs` match sections 8 and 9.2 to 9.5? Is
   Crossroads in `field.rs` (gates, rectangles, 24 pads in order, 11
   obstacles) what section 9.1 says?
2. **Rules in code.** Is anything in unit construction, roster validation or
   the four validity checks a wrong or looser reading of the rules? Is
   anything a rule the documents do not contain? Look hard at check 3
   (`earliest_impacts`): does the code compute what we agreed, and would it
   stay right for a different field or catalogue?
3. **Tests.** Is there a rule here whose test would still pass if the code
   were wrong?
4. **Fairness and determinism.** Anything that could depend on iteration
   order, float behaviour across machines, or team order?

## The builder's six ambiguities

It built the narrowest reading of each behind a named constant and asks the
council. Give your ruling on each; where you think the document needs a
sentence, give the exact sentence.

- **A1.** No minimum roster size is stated (ref-4 section 2, ruleset 3.1), so
  an empty roster builds. `roster::MIN_ROSTER_UNITS = None`.
- **A2.** Check 1 ("every gate has a route to every other gate wide enough
  for an L chassis") does not say from where to where. Built gate-area centre
  to gate-area centre, on a 1 m grid with swept-segment tests.
- **A3.** Check 2 ("no static obstacle overlaps a gate area, and gate areas
  do not overlap"): does touching count? Built as positive-area overlap, so
  touching passes.
- **A4.** Pad order ("furthest along the inward heading first, then by the
  other coordinate ascending") is only defined for axis-aligned gates. The
  code admits only the four axis directions.
- **A5.** Nothing says a gate must lie inside the field, or whether a static
  obstacle may extend past the field edge. Gate-inside-field is built as
  well-formedness; obstacles are not checked.
- **A6.** Wording only: the overseer brief said three checks, ref-4 lists
  four. Four are built. No ruling needed.

Claude's leanings, for you to disagree with: A1 at least one unit; A2 a route
must exist from every pad of one gate to every pad of the other for a 12 m
radius disc, and pad-to-pad matters more than centre-to-centre; A3 touching
is not overlap; A4 fine for V0, state it as a V0 limit; A5 gate rectangles
and obstacles lie wholly inside the field.

## Reply format

Number findings K1, K2 and so on. Mark each **blocking** (must be fixed
before the build goes on to movement) or **non-blocking**. Then rulings on A1
to A5. Finish with one line: `CHECKPOINT 1: PASS` or `CHECKPOINT 1: FIX
FIRST`.
