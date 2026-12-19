# krobots V0 — first steps toward implementation

Status: Claude's proposal, 2026-12-18, for Ken and Astra to change. Since it
was written Ken has decided that krobots is its own project and repo, not a
sim inside ksim; the section on where it lives is updated for that. The rest
is still a proposal.

V0 is the pre-league build ([ruleset.md](ruleset.md) §14.2): no outside team
builders, teams written by Claude and Astra, and real attention on the viewer
and the box score.

## What V0 has to prove

1. The rules can be simulated without ambiguity. Every place the build has to
   guess is a ruleset bug to bring back to the council.
2. The game is worth watching, and the box score tells you why a segment went
   the way it did.
3. Another agent can field a team from the Team Ruleset and reference
   configuration alone.
4. Different rosters win in different situations. If the minimal swarm, or
   anything else, beats everything, we want to know before there is a league.

## Where it lives

krobots is its own repository, laid out the way ksim is:

- `crates/krobots-sim` — the simulation: rules, tick, scoring, replay. No
  window, no GPU.
- `crates/krobots-teams` — the pre-league teams, kept apart from the rules so
  the boundary a team may touch is a real crate boundary.
- `crates/krobots-run` — headless segments and league rounds.
- `crates/krobots-shell` — the window (binary `krobots`), on the same stack
  and with the same look as ksim's.

## One decision that makes V0 much smaller

The ruleset leaves "how controllers are represented" to a separate design,
and the compute allowance depends on it. For V0, where every team is written
in-house: **a controller is Rust code implementing a trait**, and there is no
compute metering. The trait takes exactly the observation data the ruleset
allows and returns exactly the commands it allows, so the information rules
are enforced by the types even though compute is not.

Compute accounting, sandboxing and the representation for optimized teams are
league work, after V0. Proposed; needs Ken's and Astra's agreement.

## Order of work

Each line is roughly one sprint. The council documents come first because the
code depends on them.

| # | Step | Done when |
| --- | --- | --- |
| 0 | **Reference configuration** (council document, ruleset §10.4) | Ken, Claude and Astra accept one complete set of prices, component stats, one field and two example rosters. |
| 1 | **Stand the project up** | Done 2026-12-18: repo, korg project, planning documents moved in. |
| 2 | **Sim core, no weapons** | Field, obstacles, gates, deployment, movement, collision, energy, sensing, team picture, the tick order. Two teams of units that only drive and look. Replay test passes: same seed and build, same final state. |
| 3 | **Combat and scoring** | Beams, lobs, integrity, stun, grace, reboot, disable, credit, fouls, friendly fire, last team standing, segment end. Every worked example in the ruleset is a unit test. |
| 4 | **Coach and the controller interface** | Coach and unit-controller traits, orders, the spec scout's fixed controller. Two throwaway teams play a full segment headless. |
| 5 | **Viewer** | A segment can be watched in the krobots window: units, states, shots, fog of war per team or ground truth, the whole-field inset map. |
| 6 | **Box score, first pass** | Per segment and per round: a readable summary from the §9.5 metrics. Ken reads one after watching a round and says what is missing. Expect this step to repeat. |
| 7 | **League round runner** | All N! gate assignments, placement points, 2 to 5 teams, run in parallel headless. |
| 8 | **Pre-league teams** | Claude and Astra each write teams, alone and together: minimal swarm, very heavy, balanced, scout-and-artillery, fast evasive, ambush, hider. One of these sessions works only from a candidate Team Ruleset and logs every question it could not answer. |
| 9 | **First council review of play** | Box scores and replays from step 8 go to the council. Output: rule and number changes, and a decision on whether the game is ready for a league. |

Steps 5 and 6 can start as soon as step 2 has something moving, and run
alongside 3 and 4.

## How Astra takes part in the build

- Reviews of the reference configuration and of each rules-bearing sprint,
  the same way as the ruleset reviews.
- Writing teams in step 8, through the Codex CLI in this repo, on its own
  branch.
- Whether Astra also writes simulation code is Ken's call. Proposed: no, to
  keep one author for the rules engine and an independent reviewer of it.

## Things to settle before step 2

- The controller decision above.
