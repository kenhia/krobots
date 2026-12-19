# Roadmap

> The general plan for this project. Keep it current; detail lives in the
> sprint records.

The fuller version of this plan, with what each step has to prove, is
[ruleset/v0-first-steps.md](ruleset/v0-first-steps.md).

## Now

- **Reference configuration:**
  [reference-config/reference-config.md](reference-config/reference-config.md),
  ref-8, with the ruleset at draft v9. Ken accepted ref-2 as the V0
  configuration on 2026-12-18, and on 2026-12-19 reviewed and accepted every
  rule change sprint 001 made
  ([his rulings](ruleset/notes/ken-on-sprint-001-rulings.md)), adding a
  reachability margin, a starting survey and one contact identity per enemy
  unit. As of sprint 002, the simulator follows draft v9 and ref-8 for the
  simulation core, sensing, unit life cycle and weapons. Firing reveals, hit
  reports, scoring, arena broadcasts and segment end are scheduled for
  sprint 003. Coaches, orders and the spec scout's fixed controller follow
  later.
- **Sprint 001, sim core without weapons: shipped** (korg proposal 5526,
  work items 5520 to 5525; [record](../001-sim-core-without-weapons.md)).
  A whole 6000-tick Crossroads segment plays headless in about a second
  and replays bit for bit, whatever the team order, unit order, or the
  order of the field's gate and obstacle arrays. Shipped 2026-12-19 after
  four review rounds by Claude and Astra.
- **Sprint 002, combat: unit life cycle, beams and lobs: shipped** (korg
  proposal 5554, work items 5548 to 5551;
  [record](../002-combat-life-cycle-beams-lobs.md)). The ref-8 catch-up,
  the unit life cycle, firing requests with private results and ready
  ticks, beams and lobs, reviewed over four rounds by Claude and Astra.
- **Rules for sprint 003: written** (ruleset draft v10, reference
  configuration ref-9). Astra read the reveal, scoring, broadcast and
  segment-end rules for gaps before the build and supplied the text
  ([review](reference-config/reviews/sprint-003-pre-astra.md)). All of it is
  marked [council]; Ken's review of it is korg work item 5566.
- **Sprint 003, combat scoring and segment end: next** (korg proposal
  5555).

## Next

V0, the pre-league build. Roughly one sprint each, in this order:

1. ~~Sim core without weapons~~: done in sprint 001.
2. Combat and scoring, in two sprints. Every worked example in the ruleset is
   a test.
   - ~~Sprint 002 (korg proposal 5554)~~: done: ref-8 catch-up, integrity,
     stun, grace, reboot, disable, beams and lobs.
   - Sprint 003 (korg proposal 5555): firing reveals, hit reports, credit,
     fouls, last team standing, arena broadcasts, segment end.
3. Coach and the controller interface; the spec scout's fixed controller.
4. Viewer: watch a segment through a pan-and-zoom viewport, with per-team fog of war and a whole-field inset
   map. Units have character (see `docs/look.md`).
5. Box score, first pass. Expect this one to repeat.
6. League round runner: all gate assignments, placement points, 2 to 5 teams.
7. Pre-league teams, written by Claude and Astra: minimal swarm, very heavy,
   balanced, scout-and-artillery, fast evasive, ambush, hider.
8. First council review of play.

Steps 4 and 5 can start now: step 1 has something moving.

## Later / Ideas

- The league: team builders, a sanitized Team Ruleset, compute metering,
  team repositories with results and game film.
- Before a league, the council ruleset must stop being readable by team
  builders: it holds the exploit watch-list (ruleset §14.1).
- Everything in ruleset §11: objective game modes, the bench, field captain,
  counter-battery sensor, mines, known fields, scouting reports.
- Possibly merging with ksim.
