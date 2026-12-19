# Roadmap

> The general plan for this project. Keep it current; detail lives in the
> sprint records.

The fuller version of this plan, with what each step has to prove, is
[ruleset/v0-first-steps.md](ruleset/v0-first-steps.md).

## Now

- **Reference configuration:**
  [reference-config/reference-config.md](reference-config/reference-config.md),
  ref-7, with the ruleset at draft v8. Ken accepted ref-2 as the V0
  configuration on 2026-12-18 with notes; ref-5 to ref-7 and drafts v7 and
  v8 carry the council rulings made while building sprint 001 (A1 to A5, O1,
  and the checkpoint 3 rulings S1 to S3, T1 to T4, M6, §10.2 and obstacle
  overlap), which await his ratification.
- **Sprint 001, sim core without weapons: built** (korg proposal 5526,
  work items 5520 to 5525; [record](../001-sim-core-without-weapons.md)).
  A whole 6000-tick Crossroads segment plays headless in about a second
  and replays bit for bit, whatever the team order, unit order, or the
  order of the field's gate and obstacle arrays. Checkpoint 3's review fixes
  are in; shipping waits for the confirmation review.
## Next

V0, the pre-league build. Roughly one sprint each, in this order:

1. ~~Sim core without weapons~~: done in sprint 001.
2. Combat and scoring: beams, lobs, stun, grace, reboot, disable, credit,
   fouls, last team standing. Every worked example in the ruleset is a test.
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
