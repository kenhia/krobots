# 012: Longwatch, Claude's council team

korg proposal 5684, work item 5682. Branch `012-longwatch`.

## Goal

The first of the council's two teams for the coach experiment. The direction
recorded for Claude's was scouting-led indirect fire: a scout screen, lob
units, and a coach that acts on distant information
([exchange with Astra](planning/ruleset/reviews/ken-1220b-astra.md)). The
harness fields a team as itself, with its coach's opening only, and with no
coach, so the controllers had to be competent alone.

## What it is

The team's [README](../crates/krobots-teams/src/internal/longwatch/README.md)
has the design in full. In short:

- **Roster, 990 credits:** four scouts, five mortars (M, D1, P2, L1, Plate),
  a Sentry (M, D2, P2, B2, S2 front) and a Skirmisher.
- **The battery works out one fire plan without messages.** Every gun holds
  the same picture and reports, computes the plan for all the guns, and fires
  its own part.
- **Lobs are led by what has worked on that target:** straight on, half way
  or standing, scored on its own last 120 ticks.
- **The coach runs the scouts and nothing else after the opening.** It keeps
  them 178 m from what has been found and searches with the rest.

## Decisions

- **The coach does not steer the armed units.** That is a result, not a plan:
  see the table of trials.
- **The roster is in `krobots-sim/src/council.rs`, not in the reference
  configuration.** `council::fieldable()` lists both, and the three programs
  that look up a roster by name use it.
- **The version stays 1.** Nothing outside the branch ran an earlier one.

## Working it up

Development seeds only: the first 4 to 12 of `dev-32`, 23 tuning matrices,
10,248 segments. The held-out list was not run.

Longwatch's first version already beat Hunter in nearly every round, so
Hunter could not tell later changes apart. The sparring partner became a
frozen copy of that first version (`lwbase`, since deleted), with mortar
rosters and with "Mobile", the roster published for Switchback. That copy ran
my code: it says nothing about how Switchback plays. No Switchback source was
read.

Rounds won by full Longwatch against `lwbase` with the first mortar roster, a
second one and Mobile. Each group was compared on the same seeds:

| Trial | Mortars 1 | Mortars 2 | Mobile | Kept |
| --- | --- | --- | --- | --- |
| *8 seeds, 24 rounds* | | | | |
| before (guns close to 0.7 of range) | 21 | 18 | 19 | |
| guns stand off at 0.9 | 18 | 18 | 19 | no |
| guns stand off at 0.8 | 23 | 21 | 15 | yes |
| and guards fight from farther off | 23 | 18 | 18 | yes |
| and guns back away from close enemies | 23 | 18 | 21 | yes |
| and the coach keeps the guards with the battery | 21 | 15 | 21 | no |
| *12 seeds, 36 rounds* | | | | |
| the version kept | 32 | 27 | 33 | yes |
| scouts watch from 192 m, not 178 | 33 | 21 | 29 | no |
| coach points the battery at a group | 30 | 26 | 28 | no |
| the same, preferring nearer groups | 28 | 29 | 29 | no |
| opening screen at 400 m, not 480 | 34 | 28 | 32 | no |
| one watcher a group, the rest held back | 19 | 18 | 30 | no |

Most of these differences are within noise at 8 or 12 seeds, so "kept" is a
judgement, not a finding. The last row is the clear one: fewer scouts forward
cost a great deal. The 400 m screen was about as good; I kept 480 because it
did better against the opening-only variant (33 rounds against 27).

The roster was one of about a dozen tried the same way. Trading a scout for a
sixth gun was worse. Trading a scout and a gun for a second Sentry was worse
against mortars, about even against Mobile, and better with no coach. I kept
the four scouts because the coached team is the one the direction is about.

## Development results

Build `8f7be5df2224`, clean; all 32 development seeds, three gate pairs, both
assignments: 3456 segments, 8,275,759 ticks, none failed
([full summary](../docs/eval/2026-12-28-longwatch.md)). Rounds won of 96, and
mean round margin:

| Longwatch | Wanderer | full Hunter | no-coach Hunter |
| --- | --- | --- | --- |
| full | 96 (+3849) | 96 (+3568) | 96 (+3449) |
| opening only | 96 (+3312) | 96 (+2422) | 96 (+1640) |
| no coach | 95 (+2797) | 94 (+1873) | 96 (+2152) |

The variants against each other. Each pairing was played with either one
listed first, 96 rounds each way:

| More coached | Less coached | Rounds won | Mean margin |
| --- | --- | --- | --- |
| full | opening only | 86 and 86 | +2166 and +2168 |
| full | no coach | 78 and 82 | +2160 and +2295 |
| opening only | no coach | 83 and 83 | +2051 and +1905 |

What coaching after the opening adds (full minus opening-only, pooled, 95%
interval over seeds):

| Opponent | Round margin | Placement points | Combat margin |
| --- | --- | --- | --- |
| full Hunter | +1146 [996, 1296] | 0 (every round won) | +386 [318, 454] |
| no-coach Hunter | +1809 [1608, 2010] | 0 (every round won) | +580 [503, 657] |
| Wanderer | +538 [425, 650] | 0 (every round won) | +256 [218, 294] |

Reading it:

- **The coach earns its place through sight.** It orders only scouts after
  the opening, so the gain from coaching is the gain from moving them.
- **About two thirds of the gain against full Hunter is the survivor bonus:**
  +1146 in margin, +386 in combat.
- **Hunter is too weak to give placement points.** Every coached round was
  won, so only the margins can move. The comparison with Switchback has to
  carry the points.
- **Gates 1-2 are odd.** There full Longwatch only split its rounds with the
  no-coach variant, 16-16 and 18-14, while the opening-only variant beat
  no-coach 31-1 and 32-0 and lost to full 3-29 and 6-26. I have not
  explained it.
- **The opening alone can hurt.** Against no-coach Hunter the opening-only
  variant did worse than no coach at all, by 512 [300, 724] in margin.
- **These are flattering figures.** The team was tuned on some of these same
  seeds, and the table holds many comparisons. They are development results,
  not evidence for a claim.

## What I would change next

- Find out why gates 1-2 differ: watch full against no-coach there.
- Investigate why the opening alone lost margin against no-coach Hunter.
  See the integration review below.
- Give up fewer lobs to sounds and old sightings when there is no coach.
- A stronger common opponent than Hunter, so that points can move.

## Questions at the end of the build

- **Council rosters:** is `krobots-sim/src/council.rs` the right home, apart
  from the reference rosters? I chose it because the reference tables are the
  council's numbers. Switchback needs an entry there too.
- **Beam units in a lob team:** two of the eleven units are beam guards. I
  read "scouting-led indirect fire" as allowing them.
- **Switchback's published roster as a sparring roster,** played by my own
  code. I took the brief's "published design is fine to read" to cover it.
- **A shared fire plan with no messages** uses only permitted information,
  but it does work a coach might have been meant to do. It is item 1 of the
  team's [feedback](../crates/krobots-teams/src/internal/longwatch/FEEDBACK.md)
  to the council.

## Runs

25 ledger runs: 23 tuning, one development matrix, and one entry by hand for
two single segments played with other tools. That entry first counted the
second segment as completed; it was stopped at tick 950, and
`krobots-eval correct` put it right. The tuning builds were uncommitted
(`65f26a0-dirty`), and their sparring partner is gone, so they cannot be
reproduced.

## State

`just check` on Windows: 615 passed, 0 failed, 1 ignored (the scout
benchmark). The pinned segments did not change. Pushed for the overseer's
review; no pull request yet.

## Integration with Switchback · 2026-12-29

**Correction from the integration review.** The original report attributed
the loss of margin to the coach sending armed units to a worse starting
point. The opening order and the autonomous fallback both use
`Sight::staging()`, computed from the gate and field geometry. The scouts
fan out instead of staying near their pads. The scores alone cannot tell
us how that changed the fight.

Ken accepted having the coach direct scouts while the guns pick targets.
For this first test season he also accepted practice against a published
roster using the manager's own code. The Mobile games above used Longwatch
code on both sides. They tell us nothing about Switchback's program.

The joint build keeps the two beam guards and all other units in their
original order. Both teams' lineups live in `krobots-sim/src/council.rs`.
The nine reference rosters retain their original definitions and order.
