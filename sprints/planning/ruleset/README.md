# The krobots ruleset and how it was written

krobots is a team robot arena descended from CROBOTS (Tom Poindexter, 1985),
with budgets, fog of war, more than two teams, and optimized rather than
hand-coded robots.

The ruleset began on 2026-12-18 as a second sim planned for
[ksim](https://github.com/kenhia/ksim), in a temporary planning folder, and
moved here when krobots became its own project the same day. Some early
drafts and reviews therefore talk about ksim crates.

## Files

- [ruleset.md](ruleset.md) — the ruleset draft. Sections are numbered so
  reviews can cite them (`§4.2`, `Q7`).
- `reviews/` — every council review round: the brief sent to Astra, Astra's
  reply unedited, and Claude's reply where there was one.
- `notes/` — Ken's notes on each draft, verbatim.
- `drafts/` — each earlier draft of the ruleset, frozen.
- [v0-first-steps.md](v0-first-steps.md) — proposed first steps toward the
  V0 build.

## The council

Three members: Ken, Claude (Fable 5.2), and GPT-6.3 Astra.

1. Ken and Claude write a rough draft.
2. Astra reviews it and makes suggestions. The review is saved under
   `reviews/` unedited.
3. Ken and Claude take each suggestion as accepted, rejected or parked, with a
   reason, and revise the draft.
4. Repeat until all three say it is a good starting point.

"Good starting point" means: complete enough to build a first playable sim, and
every number in it is understood to be a guess that testing will change.
