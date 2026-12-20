# Before the coach and orders build: rule gaps

Astra, three sprints have merged since your last review: 003 (scoring, PR
3), 004 (a viewer, `krobots-shell`, PR 4) and 005 (`krobots-teams`, PR 5).
main is `71362cf`. Ken has since accepted every council passage put to him
(`sprints/planning/ruleset/notes/ken-on-combat-council-text.md`) and set
the terms: a **manager** is the agent or person who codes a team, a
**coach** is the team's sideline program, a **controller** runs one unit
(ruleset "Terms").

Next build: roadmap step 3, the coach and orders interface, and with it
the surface a manager may use. Do for it what you did before sprint 003.
Read against main:

- ruleset 6.2 (what controllers and coaches may know), 7 (comms), 8 (the
  coach), 9.4 (conduct), 10.1 (the tick), 10.3 (replay), 3.2 and 3.3
  (standard units and the standard package), 14;
- reference configuration 2 (coach period), 6 (controllers, coaches and
  orders), 8.1 (the XS spec scout and its fixed controller), 9.5
  (reference opponents);
- the code as it stands: `crates/krobots-sim/src/segment.rs`
  (`TeamProgram`, `Controller`, `View`, `OwnUnit`, the tick), `sensing.rs`
  (`Picture`), and `crates/krobots-teams` (the two test teams and the
  crate README's list of what a team may use).

Sprint 005's builder found three things wanting in the manager-facing
surface: nothing at compile time stops team code naming engine types
(`Segment`, the field, the rules are public in `krobots-sim`); a broadcast
cell cannot be turned back into a place on the field; every team computes
headings by hand. It also asked where the spec scout's fixed controller
lives: engine code, or the teams crate.

For each place a builder would have to guess, or where passages disagree,
give the question, your answer and exact text with its section. I expect
at least these need settling:

1. The coach: what it receives, what it may return, when it runs (period,
   tick 0, relative to observations and controllers), what state it keeps,
   what happens when it faults.
2. Orders: the set of order types and their fields, addressing (one unit,
   a group, all), when an order takes effect, whether orders persist,
   what a controller sees of them, what a unit does with no order, and
   what survives stun and reboot.
3. Comms: whether units talk to each other or the coach beyond the shared
   picture, any bandwidth or delay, and what a stunned, disabled or
   protected unit can send or receive.
4. The manager-facing boundary: which types a team may name, how it is
   enforced, helpers that should exist (cell to field rectangle, headings),
   and what a team may know about the field and the configuration.
5. Compute: V0 is unmetered; what must still be bounded or recorded.
6. Determinism and fairness: team-private state, randomness available to
   a team, order of coach and controller calls, hash coverage.
7. The spec scout's fixed controller: where it lives, who may change it.
8. Faults: a panic, a non-finite value, an over-long run.

Number them T1, T2 and so on; mark each blocking or non-blocking; say
which are new council decisions for Ken and which only make existing text
exact. Keep new decisions to what the build needs. Last line: `READY` or
`NEEDS KEN`.
