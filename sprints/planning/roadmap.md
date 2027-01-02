# Roadmap

> Start with [Where we are](current-planning-overview.md) for the current
> experiment and what comes next. This roadmap keeps the sprint history
> and the longer V0 plan.

The fuller version of this plan, with what each step has to prove, is
[ruleset/v0-first-steps.md](ruleset/v0-first-steps.md).

## Now

- **Reference configuration:**
  [reference-config/reference-config.md](reference-config/reference-config.md),
  ref-12, with the ruleset at draft v12 (Ken's rulings of 2026-12-20 on
  the scout specification: keep-away as a setting on the scout's `GoTo`,
  only armed units keep a team in contention, and a competitive entry needs
  one armed unit; the simulator caught up in sprints 007 and 008; and his
  proposal of the same day that keep-away ignore extra-small contacts,
  ref-12 and `scout-2`, built in sprint 009). Ken accepted ref-2 as the V0
  configuration on 2026-12-18, and on 2026-12-19 reviewed and accepted every
  rule change sprint 001 made
  ([his rulings](ruleset/notes/ken-on-sprint-001-rulings.md)), adding a
  reachability margin, a starting survey and one contact identity per enemy
  unit. As of sprint 003 the simulator follows draft v10 and ref-9: the
  simulation core, sensing, unit life cycle, weapons, firing reveals, hit
  reports, scoring, arena broadcasts and segment end. As of sprint 006 it
  follows draft v11 and ref-10, coaches and orders included. Sprint 007
  adds the spec scout's fixed controller and the scout order of ref-11
  (`CONFIG_VERSION` `ref-11-scout`), and sprint 008 armed contention: the
  simulator follows draft v12 and ref-11. Sprint 009 releases `scout-2`
  and ref-12: the simulator follows draft v12 and ref-12.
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
- **Sprint 003, combat: reveals, hit reports, scoring and segment end:
  shipped** (korg proposal 5555, work items 5552 and 5553;
  [record](../003-combat-reveals-hit-reports-scoring-segment-end.md)). A
  full Crossroads segment with shooting plays headless between two test
  teams (Wanderer and the new Hunter), ends at the tick limit or early once
  one team is left, and prints an exact score, the tallies, the scoring
  record and the metrics, the same under every reordering. Rules in draft
  v10 and ref-9, with Ken's ruling that stunned units count in arena
  broadcasts (korg work item 5566). Reviewed over three rounds by Claude and
  Astra.
- **Sprint 004, viewer, first slice: shipped** (korg proposal 5576, work
  item 5575; [record](../004-viewer-watch-a-live-segment.md)). The window
  `krobots` (`cargo run -p krobots-shell -- --seed N`, or `just watch`)
  plays a Crossroads segment live with ground truth: plain unit shapes with
  their state, beams, lobs, pan and zoom, playback, a score overlay and
  unattended screenshots ([docs/viewer/](../../docs/viewer/README.md)).
  Its colours, state lights and keys are provisional choices for Ken (the
  record's "Decide with Ken").
- **Sprint 005, the teams crate: shipped** (korg proposal 5579, work item
  5578; [record](../005-teams-crate.md)). Team code now lives in its own
  crate, `krobots-teams`, one folder per team, at Ken's request. The
  council's test teams, Wanderer and Hunter, moved there unchanged (every
  hash the same) and are documented as reference for managers
  ([crates/krobots-teams/](../../crates/krobots-teams/README.md)).
- **Sprint 006, coach and orders: shipped** (korg proposal
  5587, work items 5586 and 5582; [record](../006-coach-and-orders.md)).
  The manager-facing interface: `krobots-api`, the compiler-held boundary
  for team code; a coach per team on the coach period; standing orders,
  refusal notices and the order record; a private random stream per
  program, every draw recorded (`krobots-run --records FILE`); the
  failure contract. Hunter is now a coached reference team with a group
  helper, Wanderer the no-coach fixture, and managers may leave the
  council a dated note in their team's `FEEDBACK.md`. Reviewed by Claude
  and Astra at three checkpoints and a final confirmation. Scouts are
  still driven by their team's own controller until sprint 007.
- **Sprint 007, the XS spec scout's fixed controller** (korg proposal
  5601, work item 5595; [record](../007-scout-controller.md)). Every XS
  spec scout runs the league's controller `scout-1`, in its own crate
  `krobots-scout`, to the council's specification, published beside the
  source ([SPECIFICATION.md](../../crates/krobots-scout/SPECIFICATION.md)).
  A coach steers a scout with `GoTo { point, keep_away }` and `Recall`; the
  scout navigates a 10 m grid around what its team has discovered, keeps
  160 m from active enemies when asked, gives way to friends and works its
  way out of stalls. A failure of the controller is a league failure, not
  the team's. Reviewed by Claude and Astra at three checkpoints.
- **Sprint 008, armed contention** (korg proposal 5609, work item 5600;
  [record](../008-armed-contention.md)). Only an armed unit, waiting or
  not disabled, keeps its team in contention; a competitive entry needs
  one, and Unarmed wall plays only as a diagnostic run (`--diagnostic`),
  which is never official. Eliminations are recorded with the unarmed
  units and value a team has left, and friendly involvement. Reviewed by
  Claude and Astra at two checkpoints.
- **Sprint 009, scout-2: keep-away ignores extra-small contacts** (korg
  proposal 5616, work item 5615; [record](../009-scout-2-keep-away.md)).
  Ken's proposal, concurred by Claude and Astra: with keep-away on, the
  spec scout no longer backs away from enemy scouts, which protected
  nothing and let a team herd an opponent's scouts. Released as `scout-2`
  with ref-12; the released `scout-1` text is kept in the council's
  drafts.
- **Sprint 010, machine-independent maths** (korg proposal 5619, work item
  5617; [record](../010-machine-independent-maths.md)). The same build and
  seed played out differently on Windows and Linux. Ken chose one shared
  pure-Rust implementation: `krobots_api::maths`, which every crate that
  decides a result and every team must use, held by a lint, with four whole
  segments pinned for every machine to reproduce.
- **Sprint 011, the evaluation harness** (korg proposal 5667, work item
  5666; [record](../011-evaluation-harness.md)). Ken wants to see the effect
  of a coach. `krobots-eval` fields any team in full, with its coach's
  opening only, or with no coach, over many seeds and both gate assignments
  of each gate pair, and reports the paired differences with 95% intervals.
  It counts every run in a ledger, for the training budget (work item 5606).
  First figures: [docs/eval/](../../docs/eval/README.md).
- **Complete.** Longwatch (012, Claude) and Switchback (013, Astra)
  are the council's first two teams.
  Ken froze the teams and [coach experiment](../../docs/eval/README.md#plan-for-the-council-teams-experiment)
  together. Their [first development games](../../docs/eval/2026-12-29-first-meeting.md)
  are ready to watch with `just watch-picks`. The [held-out experiment](../../docs/eval/2026-12-29-heldout.md)
  is complete. All 100 reserved seeds have been used.
- **Sprint 014, [league rounds](../014-league-round.md)** (proposal 5701,
  work item 5700). Crossroads supports a full round for two or three teams.
  Four and five teams use test fields. The runner records combat, survival
  bonus and placement separately for the preseason review (work item 5677).
- **Sprint 015, [Firefly](../015-swarm.md)** (proposal 5705, work item
  5704). The swarm is the third competitor.
- **Sprint 016, [Pharos](../016-heavy-beams.md)** (proposal 5714,
  work item 5713). Three heavy chassis and six scouts complete the field.
  Ken chose four teams for the first preseason. Crossroads can host
  subsets of two or three at a time.
- **Sprint 017, [first preseason plan](preseason-01.md)** (proposal
  5723, work item 5722). Ken chose every pair and every trio.
  The [schedule](preseason-01.csv) rotates entrant IDs.
- **Sprint 018, [opening pass](../018-preseason-opener.md)** (proposal
  5727, work item 5726). All ten rounds verified on 1105.
- **Sprint 019, [three passes](../019-preseason-three-passes.md)** (proposal
  5729, work item 5728). The same build completed 1106 and 1107.
- **Sprint 020, [six passes and gate 3](../020-preseason-gate-three.md)**
  (proposal 5734, work item 5733). Completed all 360 scheduled games
  and compared three diagnostic layouts. See the separate
  [box score interface decision](../../docs/box-score-contract.md).
- **Next, iterate the look with Ken, the rest of the
  viewer, and the box score** (step 4's remainder and step 5). Unit shapes first (work item 5694, docs/look.md,
  docs/unit-study/), then per-team fog-of-war views and the inset map; the
  box score is work item 5574.

## Next

V0, the pre-league build. Roughly one sprint each, in this order:

1. ~~Sim core without weapons~~: done in sprint 001.
2. Combat and scoring, in two sprints. Every worked example in the ruleset is
   a test.
   - ~~Sprint 002 (korg proposal 5554)~~: done: ref-8 catch-up, integrity,
     stun, grace, reboot, disable, beams and lobs.
   - ~~Sprint 003 (korg proposal 5555)~~: done: firing reveals, hit
     reports, credit, fouls, last team standing, arena broadcasts, segment
     end.
3. ~~Coach and the controller interface (sprint 006, korg proposal 5587);
   the spec scout's fixed controller (sprint 007, korg proposal 5601)~~:
   done.
4. Viewer: watch a segment through a pan-and-zoom viewport, with per-team fog of war and a whole-field inset
   map. Units have character (see `docs/look.md`). First slice (live
   ground truth, plain shapes) in sprint 004.
5. Box score, first pass. Expect this one to repeat.
6. ~~League round runner~~ completed in sprint 014.
7. First preseason complete with Longwatch, Switchback, Firefly and
   Pharos. Review the survival bonus and gate effects
   (work item 5677). Other ideas for later include ambush and hiding.
8. First council review of play.

We brought the first two teams of step 7 forward to measure what their
coaches add. Ken is taking the viewer into a separate session. Steps 4
and 5 can proceed alongside the rest of step 7.

## Later / Ideas

- The league: team managers, a sanitized Team Ruleset, compute metering,
  team repositories with results and game film.
- Before a league, the council ruleset must stop being readable by team
  managers: it holds the exploit watch-list (ruleset §14.1).
- Everything in ruleset §11: objective game modes, the bench, field captain,
  counter-battery sensor, mines, known fields, scouting reports.
- Possibly merging with ksim.
