# Robot arena ruleset — draft v0

Status: rough draft by Ken and Claude, 2026-12-18. Not yet reviewed by Astra.

Markers: **[Ken]** is something Ken stated. **[proposed]** is Claude's proposal,
not yet agreed. Every number is a first guess for testing to change. Open
questions are collected in §12 and cited as `Q1`, `Q2`, ….

## 0. Pillars

These are what a rule gets judged against.

1. **Sport, not war.** [Ken] Combat is laser tag. Units are disabled, never
   destroyed. When the round ends the teams shake hands and go home.
2. **N teams from day one.** [Ken] Two-team rounds are the common case, but
   nothing in the rules or the data model assumes two. Target 2 to 5.
3. **Budgets make teams different.** [Ken] Every team spends the same budget.
   Many light units and a few heavy ones must both be reasonable choices.
4. **Information is a resource.** [Ken] Fog of war. A team knows only what its
   units have sensed and shared.
5. **Teams are optimized, not hand-coded.** [Ken] So the rules must be fully
   deterministic, cheap to simulate thousands of times, and free of anything
   that needs human judgement to resolve.
6. **No perfect robot.** The CROBOTS league at Mission Critical died when three
   designs dominated. A rule is suspect if it makes one roster or one tactic
   best against everything. [proposed]

## 1. Competition structure

- **Round**: one continuous simulation on one field, 2 to 5 teams, fixed tick
  limit. [proposed]
- **Match**: several rounds between the same teams on different fields, with
  gate assignments rotated. The match result is the sum of round scores.
  [proposed]
- **Season**: a league of many teams playing many matches. Standings come from
  results against the whole pool, not from beating the current leader. This is
  the guard against the A-beats-B-beats-C trap. [proposed]
- A team's **roster** is fixed for a match. Whether it may change between
  rounds of a match is `Q1`.

## 2. The field

- 2D, continuous coordinates. [Ken]
- **Obstacles** block movement and line of sight. [Ken] v0 shapes: circles and
  convex polygons. [proposed]
- **Fairness**: fields are generated from a seed with N-fold rotational
  symmetry for an N-team round, so every gate sees the same field. That makes
  the arena a circle or regular polygon, not a rectangle. [proposed] `Q2`
- **Unknown at the start**: teams know the arena boundary and their own gate.
  Obstacles and other teams' gates must be scouted. [proposed, from Ken's fog
  of war point]
- **Gates**: each team has one gate where its units emerge. [Ken] A gate is a
  pad with a small **safe zone** around it: units inside cannot be hit and
  cannot fire. That stops gate camping, and it means a gate works anywhere on
  the field, not only at the edge. [proposed] v0 fields put gates near the
  perimeter; interior gates are a later field type.
- **Deployment**: units leave the gate one at a time, a fixed number of ticks
  apart. The coach chooses the order, and may hold units back and deploy them
  later in the round (the bench). [proposed] `Q3`

## 3. Units and construction

A unit is a chassis plus components, bought from the team budget. [Ken]

| Part | What it buys | What it costs besides budget |
| --- | --- | --- |
| Chassis (S/M/L) | component slots, base integrity | mass, size (bigger target) |
| Drive | thrust | mass |
| Armor | integrity points | mass |
| Emitter | a weapon (§5) | mass, energy per shot |
| Sensor | range, arc (§6) | mass |
| Power | energy capacity and recharge | mass |
| Recovery | extra or faster reboots (§4) | mass |

- **Speed and turn rate come from thrust divided by mass.** Nothing has a
  speed stat. This is the loop Ken described: armor adds mass, mass needs
  drive, drive adds mass and cost. [Ken]
- **Energy** is the one in-round resource. Moving, firing and rebooting draw
  it; the power component refills it. A unit that fires constantly cannot also
  run constantly. [proposed]
- **Standard package**, free and massless on every unit: [Ken, list proposed]
  - team comms (§7)
  - knowing its own position, heading and status
  - a short-range, all-round proximity sense, enough to avoid walls
  - telling friend from foe on anything it senses
  - one reboot (§4)
- **Limits**: a team fields at most 24 units; a unit must have a drive and a
  power component. No other constraints. A unit with no emitter is legal (a
  pure scout). [proposed]
- **Pricing**: start with hand-set prices. Later, let prices float between
  seasons: components that every top team buys get dearer, ignored ones get
  cheaper. Balance by market instead of by argument. [proposed] `Q4`

## 4. Tagging: integrity, stun, disable

There is no damage. [Ken] A unit has **integrity points** (IP): chassis base
plus armor.

- A hit removes IP equal to the weapon's power.
- At 0 IP the unit is **stunned**: it cannot move, fire, sense or communicate.
- After its reboot time, a stunned unit comes back with half its IP, if it has
  a reboot left. Every unit has one; the recovery component buys more or makes
  them faster. [Ken's idea, numbers proposed]
- A hit on a stunned unit **disables** it for the rest of the round. So does
  reaching 0 IP with no reboots left. [Ken]
- Disabled and stunned units stay where they are and block movement and line
  of sight, like a small obstacle. [proposed]

Ken's examples under these rules: a mapping drone with 1 IP is stunned by any
hit, reboots after N ticks, and is out if anyone tags it while it is down. A
heavy artillery unit with 6 IP takes several hits before its first stun.

**What the opponent sees** (Ken's question): anyone with line of sight to a
unit sees whether it is active, stunned or disabled, like the lights on a
laser-tag vest. They do not see its remaining IP, reboots or reboot timer. So
the decision is not "is it worth a second shot" (it always is) but "can I stay
here long enough to take it". [proposed] `Q5`

## 5. Weapons

v0 has two. [proposed]

- **Beam**: instant, needs line of sight, limited range, cooldown, energy per
  shot. Accuracy falls with range and target speed and rises with target size.
- **Lob** (the artillery piece): fires over obstacles at a *point*, lands after
  a delay, tags everything in a small radius. It needs no line of sight, so it
  needs a spotter. This is the weapon that makes shared information pay.
- **Friendly fire is on.** A lob that lands on your own scout tags it.
  [proposed] `Q6`
- **Firing gives you away**: a shot reveals the shooter's position to every
  unit within a reveal radius, whether or not they have line of sight.
  [proposed]

## 6. Sensing and fog of war

- A sensor has a range and an arc. It sees units and obstacles inside both,
  with clear line of sight. [proposed]
- Sensing is passive and free in v0. Active scanning that sees further but
  gives the scanner away is a v1 idea.
- Each team has a **team picture**: the obstacles it has discovered (permanent)
  and enemy contacts (position, chassis size, state, and the tick last seen).
  Contacts go stale; they are not removed. [proposed]
- A team never learns an enemy unit's component list directly. It can infer
  from size, speed and what the unit fires. [proposed]

## 7. Comms

- v0: team comms are perfect, instant and free. Anything one unit senses is in
  the team picture the same tick. [Ken: comms are standard]
- v1 candidates, in order of interest: comms range with relaying, a stunned
  relay breaking the chain, jamming. All of these make information something
  you can attack, which fits pillar 4, but they multiply the things that can go
  wrong in a first build. [proposed]

## 8. The coach

Ken's question: is the commander on the field and targetable?

**Proposed for v0: the coach is on the sideline and cannot be tagged.** It sees
only the team picture, never ground truth. It thinks slowly and deeply; units
think fast and shallowly.

- Each unit runs a **controller** every tick with a small compute allowance:
  steer, aim, fire, dodge.
- The coach runs every K ticks (first guess 20) with a large allowance. It
  issues **orders**: per unit, a mode (scout, hold, attack, escort, retreat), a
  waypoint and optionally a target. It also decides bench deployment.
- A unit that gets no order keeps following its last one.

This split matches how the teams get optimized: a strategic policy and a
reactive policy, trained separately or together.

**v1 variant, the field captain**: the coach's orders reach the field through
one designated unit. Stun or disable the captain and the team runs on its last
orders until it reboots or another unit takes the role. This gives a targetable
commander without making the whole team brainless when it is hit. [proposed]
`Q7`

## 9. Scoring and round end

Last-team-standing is a bad rule with fog of war and three or more teams: the
team that hides while the others fight wins. So rounds are scored. [proposed]

- **Tag points**: disabling an enemy unit scores its budget cost. Stunning it
  scores a quarter of that. Credit goes to the team that landed the hit. `Q8`
- **Objective points**: the field has control zones, placed symmetrically. A
  zone pays points per tick to the only team with active units inside it, and
  nothing when it is contested. This is what makes teams come out and meet.
- **Survival points**: at the end, each still-active unit scores a fraction of
  its cost.
- The round ends at the tick limit, or early when at most one team has active
  or bench units left.
- In a round with more than two teams, round score converts to placement
  points (first, second, …) for the match, so a team cannot win a match by
  farming one weak opponent. [proposed] `Q9`

## 10. Simulation contract

- Fixed ticks. All teams' actions for a tick are collected, then resolved
  together. No team acts "first". [proposed]
- Fully deterministic from (field seed, rosters, controllers, match seed).
  Every round can be replayed exactly. [proposed]
- Runs headless, far faster than real time, for optimization. The ksim window
  is a viewer on the same simulation. Matches ksim's existing rule that sim
  crates do not depend on a window or GPU.
- The rules define what a controller and a coach can observe and command. They
  do not define how controllers are represented or optimized; that is a
  separate design. [proposed]

## 11. Deliberately not in v0

Terrain types and elevation. Destructible obstacles. Explicit alliances or
diplomacy between teams. Repairing at the gate (a pit stop). Active sensing,
stealth, jamming. Mines and other placed objects. Mid-round budget.

## 12. Open questions

- **Q1** May a team change its roster between rounds of a match, after seeing
  the opponent? Adapting is interesting; it also doubles what must be
  optimized.
- **Q2** Symmetric generated fields (fair, a little sterile) or asymmetric
  fields with rotated gate assignments across a match (fair on average, more
  character)?
- **Q3** Is the bench worth its complexity in v0, or should every unit deploy
  at the start?
- **Q4** Free-form components as in §3, or a short list of fixed unit classes
  first, with components later? Free-form is the richer design space and the
  harder one to balance.
- **Q5** Should stunned and disabled look the same to the enemy, so a team must
  spend shots to be sure?
- **Q6** Friendly fire on beams too, or only on lobs?
- **Q7** Sideline coach in v0 and field captain in v1, as proposed, or
  targetable from the start?
- **Q8** Who gets credit when two teams tag the same unit: last hit, or split
  by IP removed?
- **Q9** How to stop two teams ganging up on the leader from being the only
  sane strategy in 3+ team rounds, or is that simply part of the sport?
- **Q10** What is the sim called?

## 13. Numbers to tune

| Thing | First guess |
| --- | --- |
| Teams per round | 2 to 5 |
| Max units per team | 24 |
| Round length | 6000 ticks |
| Coach period | every 20 ticks |
| Reboot | 150 ticks, returns at half IP |
| Stun score | 25% of unit cost |
| Deployment interval | 10 ticks per unit |
