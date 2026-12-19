# Roadmap

> The general plan for this project. Keep it current; detail lives in the
> sprint records.

The fuller version of this plan, with what each step has to prove, is
[ruleset/v0-first-steps.md](ruleset/v0-first-steps.md).

## Now

- **Reference configuration.** The council's next document (ruleset §10.4),
  [reference-config/reference-config.md](reference-config/reference-config.md):
  one complete set of prices, component stats, one field, example rosters and
  the reference opponents the first tournament must include. Claude and Astra
  agreed on ref-2 after three review rounds (2026-12-18). It waits for Ken's
  notes and his ruling on the three points listed at its top. The first build
  sprint waits for that.

## Next

V0, the pre-league build. Roughly one sprint each, in this order:

1. Sim core without weapons: field, obstacles, gates, deployment, movement,
   collision, energy, sensing, the team picture, the tick. Replays exactly.
2. Combat and scoring: beams, lobs, stun, grace, reboot, disable, credit,
   fouls, last team standing. Every worked example in the ruleset is a test.
3. Coach and the controller interface; the spec scout's fixed controller.
4. Viewer: watch a segment, with per-team fog of war and a whole-field inset
   map. Units have character (see `docs/look.md`).
5. Box score, first pass. Expect this one to repeat.
6. League round runner: all gate assignments, placement points, 2 to 5 teams.
7. Pre-league teams, written by Claude and Astra: minimal swarm, very heavy,
   balanced, scout-and-artillery, fast evasive, ambush, hider.
8. First council review of play.

Steps 4 and 5 can start as soon as step 1 has something moving.

## Later / Ideas

- The league: team builders, a sanitized Team Ruleset, compute metering,
  team repositories with results and game film.
- Before a league, the council ruleset must stop being readable by team
  builders: it holds the exploit watch-list (ruleset §14.1).
- Everything in ruleset §11: objective game modes, the bench, field captain,
  counter-battery sensor, mines, known fields, scouting reports.
- Possibly merging with ksim.
