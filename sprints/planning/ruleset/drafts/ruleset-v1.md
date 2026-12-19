# krobots ruleset — draft v1

Status: draft v1, 2026-12-18. Draft v0 plus Ken's notes on it
([notes/ken-on-v0.md](notes/ken-on-v0.md)). Not yet reviewed by Astra. The
frozen v0 is [drafts/ruleset-v0.md](drafts/ruleset-v0.md).

**krobots** is a team robot arena for the ksim sandbox, descended from CROBOTS
(Tom Poindexter, 1985).

Markers:

- **[Ken]**: Ken stated it or decided it.
- **[agreed]**: Claude proposed it in v0 and Ken accepted it.
- **[proposed]**: Claude's proposal that Ken has not yet ruled on. Anything new
  in v1 carries this marker.

Every number is a first guess for testing to change. Open questions are in §12
and keep their v0 numbers; settled ones are listed there with their answer.

"v0" below means the first playable build (the POC). "v1+" means later.

## 0. Pillars

1. **Sport, not war.** [Ken] Combat is laser tag. Units are disabled, never
   destroyed. When the round ends the teams shake hands and go home.
2. **N teams from day one.** [Ken] Two-team rounds are the common case, but
   nothing in the rules or the data model assumes two. Target 2 to 5.
3. **Budgets make teams different.** [Ken] Every team spends the same budget.
   Many light units and a few heavy ones must both be reasonable choices.
4. **Information is a resource.** [Ken] Fog of war. A team knows only what its
   units have sensed and shared.
5. **Teams are optimized, not hand-coded.** [Ken] So a round must be cheap to
   simulate thousands of times and need no human judgement to resolve.
6. **No perfect robot, kept true by changing the rules.** [Ken] The CROBOTS
   league at Mission Critical died when three designs dominated. When a
   dominant roster or tactic appears, the league issues new rules, as Formula 1
   does when teams find a way to bend the old ones. The rules are versioned
   (§10) and results are only comparable within one version.

## 1. Competition structure

- **Round**: one continuous simulation on one field, 2 to 5 teams, fixed tick
  limit. [agreed]
- **Casual round**: one round, gates as the field has them. It may be unfair,
  and that is fine. [Ken]
- **League round** (extended round): the same field is played once for every
  assignment of teams to gates. Each play is a **segment**. With teams A, B, C
  and gates 1, 2, 3 the segments are A1 B2 C3, A1 B3 C2, A2 B1 C3, and so on.
  The round score is the sum over segments. [Ken]
  - Segment count is N factorial: 2, 6, 24, 120 for 2, 3, 4, 5 teams. For 5
    teams a balanced subset may be needed. `Q11` [proposed]
  - Each segment uses a different random seed (§10), so a league round is also
    a sample over the randomness. [proposed]
- **Match**: league rounds between the same teams on several fields.
  [proposed]
- **Season**: a league of many teams playing many matches. Standings come from
  results against the whole pool. [agreed]
- **Roster**: one roster per team for the whole match in v0. Changing roster
  between rounds is for the council to revisit in v1+. [Ken, was Q1]

## 2. The field

- 2D, continuous coordinates. [Ken]
- Rectangular, with no symmetry requirement. Fairness comes from league
  rounds (§1), not from field shape. [Ken, was Q2]
- **Obstacles** block movement and line of sight. [Ken] v0 shapes: circles and
  convex polygons. [agreed]
- **Unknown at the start**: teams know the field boundary and their own gate.
  Obstacles and other teams' gates must be scouted. [agreed]
  - In a league round the same field is replayed across segments. A team's
    knowledge does **not** carry from one segment to the next; each segment
    starts blind. [proposed]
- **Gates**: each team has one gate where its units emerge. [Ken] A gate is a
  pad with a small **safe zone**: units inside cannot be hit and cannot fire.
  That stops gate camping and lets a gate sit anywhere on the field. [agreed]
  - A unit may not re-enter a safe zone after leaving it, so the zone is not a
    place to hide. [proposed]
- **Deployment**: every unit deploys at the start of the round, leaving the
  gate one at a time a few ticks apart, in an order the team sets beforehand.
  The bench (holding units back) is deferred to v1+. [Ken, was Q3]

## 3. Units and construction

### 3.1 Custom units

A custom unit is a chassis plus components, bought from the team budget,
free-form. [Ken, was Q4]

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
  speed stat. Armor adds mass, mass needs drive, drive adds mass and cost.
  [Ken]
- **Energy** is the one in-round resource. Moving, firing and rebooting draw
  it; the power component refills it. [agreed]
- A custom unit must have a drive and a power component. It need not have an
  emitter. Custom units are chassis S or larger. [Ken]
- A team fields at most 24 units. [proposed]

### 3.2 Standard units

Standard units are league-issued designs that every team can buy and no team
can change, like a spec engine in racing. [Ken]

- **XS spec scout**: the only XS chassis. Fixed design, fixed controller code,
  no emitter. Teams may design their own scouts, but those are S or larger.
  [Ken]
- **Other standard units**: a short list of fixed designs (for example a
  standard beam skirmisher and a standard lob piece), priced a little below
  what the same parts would cost in a custom unit. More units for the money,
  less freedom. [Ken]
- **Sub-budget**: at most 30% of a team's budget may go to standard units.
  [Ken, number to test]
- Proposed details: [proposed]
  - The spec scout runs its fixed controller but still takes coach orders
    (§8), so a team chooses where it scouts, not how it drives.
  - Other standard units have a fixed design but run the team's own
    controller. `Q12`
  - The spec scout counts toward the 30% sub-budget. `Q12`

### 3.3 Standard package

Free and massless on every unit: [Ken, list agreed]

- team comms (§7)
- knowing its own position, heading and status
- a short-range, all-round proximity sense, enough to avoid walls
- telling friend from foe on anything it senses
- one reboot (§4)

### 3.4 Pricing

Hand-set prices to start. Prices changing between seasons is one of the tools
of pillar 6: components every top team buys get dearer, ignored ones cheaper.
[proposed]

## 4. Tagging: integrity, stun, disable

There is no damage. [Ken] A unit has **integrity points** (IP): chassis base
plus armor.

- A hit removes IP equal to the weapon's power.
- At 0 IP the unit is **stunned**: it cannot move, fire or sense. It sends
  nothing to its team except its own condition, so the coach knows it is
  stunned and when it will come back. [Ken]
- After its reboot time, a stunned unit comes back with half its IP, if it has
  a reboot left. Every unit has one; the recovery component buys more or makes
  them faster. [agreed]
- A hit on a stunned unit **disables** it for the rest of the round. So does
  reaching 0 IP with no reboots left. [Ken]
- Any unit, in any state, blocks movement and line of sight like a small
  obstacle. [proposed, widened from v0 which said this only of downed units]

**What the opponent sees**: anyone with line of sight to a unit sees whether
it is active, stunned or disabled, like the lights on a laser-tag vest. They
do not see its remaining IP, reboots or reboot timer. [Ken, was Q5]

**Keeping stun-and-revive meaningful.** Ken expects the dominant tactic to be
firing an extra shot at every downed unit, which would make the stun state
decoration. Proposed for v0: a **stun grace**. For the first part of its stun
(first guess: 40% of the reboot time) a stunned unit cannot be tagged. To
finish it, the attacker must still be in position when the grace ends. That
turns the second shot from a reflex into a decision about holding ground, and
gives the stunned unit's teammates time to cover it. [proposed] `Q13`

## 5. Weapons

v0 has two. [agreed]

- **Beam**: instant, needs line of sight, limited range, cooldown, energy per
  shot. Hit chance falls with range and target speed and rises with target
  size; the roll uses the seeded randomness of §10.
  - A beam stops at the first unit or obstacle on its line. If that unit is a
    teammate nothing happens to it, but the shot is spent. So beams have no
    friendly fire, and teammates still block each other's shots. [Ken for no
    friendly fire, was Q6; blocking is proposed]
- **Lob** (the artillery piece): fires over obstacles and units at a *point*,
  lands after a delay, tags everything in a small radius. It needs no line of
  sight, so it needs a spotter. [agreed]
  - **Lobs do friendly fire.** A piece may fire indiscriminately; the
    consequence is its own team's tagged units. [Ken]
  - Tagging your own unit scores nothing for anyone (§9). [proposed]
- **Firing gives you away**: a shot reveals the shooter's position to every
  unit within a reveal radius, line of sight or not. The lob's radius is
  larger than the beam's. [agreed; Ken on the radii]
- v1+: **counter-battery sensor** (Ken's reverse-ballistic idea). A unit
  carrying one that observes a lob in flight gets the exact launch point.
  Mines and traps, with friendly fire, whose owning team always knows where
  they are. [Ken]

## 6. Sensing and fog of war

- A sensor has a range and an arc. It sees units and obstacles inside both,
  with clear line of sight. [agreed]
- Sensing is passive and free in v0. [agreed]
- Each team has a **team picture**: the obstacles it has discovered
  (permanent) and enemy contacts (position, chassis size, state, team, and the
  tick last seen). Contacts go stale; they are not removed. [agreed]
- A team never learns an enemy unit's component list directly. It can infer
  from size, speed and what the unit fires. [agreed]

## 7. Comms

- v0: team comms are perfect, instant and free. Anything an active unit senses
  is in the team picture the same tick. [agreed]
- A stunned unit reports only its own condition (§4). A disabled unit reports
  nothing further. [Ken]
- **There is no channel between teams**, and creating one is cheating (§9.3).
  [Ken]
- v1+ candidates: comms range with relaying, a stunned relay breaking the
  chain, jamming. [agreed as deferred]

## 8. The coach

The coach is on the sideline and cannot be tagged. It sees only the team
picture, never ground truth. A field captain that can be tagged is considered
only after v0 has been played. [Ken, was Q7]

- Each unit runs a **controller** every tick with a small compute allowance:
  steer, aim, fire, dodge.
- The coach runs every K ticks (first guess 20) with a large allowance. It
  issues **orders**: per unit, a mode (scout, hold, attack, escort, retreat), a
  waypoint and optionally a target.
- A unit that gets no order keeps following its last one.

## 9. Scoring and round end

### 9.1 The v0 game mode: skirmish

v0 has one mode, a tag skirmish. Objective modes from laser tag, paintball and
battleground PvP (capture an area, capture and return a flag, and so on) come
in v1+ as further game modes. [Ken]

This removes the control zones v0 proposed as the cure for hiding. The
replacement: **skirmish scores only what a team does to others**. There are no
points for surviving, so a team that hides scores zero. Arriving late to tag
units that others have weakened is allowed and is a tactic, not a loophole.
[proposed] `Q14`

### 9.2 Points

Every unit has a **value** V, its budget cost. Points go to the team that
earned them. [Ken for the shape; the formula is proposed] `Q8`

- **Hit points.** Each hit that removes IP scores
  `0.4 × V × (IP removed ÷ unit's full IP)` for the hitting team. Simultaneous
  hits in one tick each score for what they removed; if together they would
  remove more IP than is left, the remaining IP is shared in proportion to
  weapon power.
- **Stun bonus**, `0.1 × V`, paid when the unit is stunned. Split among the
  teams that removed IP since the unit was last at full or last rebooted, in
  proportion to the IP each removed.
- **Disable bonus**, `0.5 × V`, paid when the unit is disabled. Half goes to
  the team that landed the disabling hit (shared equally if two teams land it
  in the same tick). The other half is split among all teams in proportion to
  the IP each removed from that unit over the round. A team that does it all
  alone gets everything; a team that only lands the last shot gets half the
  bonus.
- Hits on your own units score nothing and count in none of the splits.

### 9.3 Conduct

- Opportunism is legal. Team B may see C attacking A and choose not to engage
  C until A is out. [Ken]
- **Collusion is cheating from the start.** No agreements between teams, and
  no signalling between teams by any means, including movement patterns used
  as a code. [Ken]
- Ganging up on the leader is allowed in v0. The council watches for it, and
  for teaming-up becoming the dominant strategy, and changes the league rules
  if so. [Ken, was Q9]
- Enforcement for optimized teams: teams in a league must be optimized
  independently, never jointly with another team in the same round, since
  joint training is how a movement code would arise. Suspicious rounds go to
  the council. [proposed] `Q15`

### 9.4 Round end

- A segment ends at the tick limit, or early when at most one team has units
  that are active or stunned with a reboot pending. [agreed, adjusted]
- In a round with more than two teams, round score converts to placement
  points for the match, so a team cannot win a match by farming one weak
  opponent. [proposed]

## 10. Simulation contract

- Fixed ticks. All teams' actions for a tick are collected, then resolved
  together. No team acts first. [agreed]
- **Randomness is part of the game.** Hit rolls and similar draws come from a
  seeded generator. The best team is found by playing many rounds, where luck
  averages out. [Ken]
- **Reproducibility**: the same seed, rosters, controllers and the same build
  (git hash) play out identically. A different build or rules version need
  not. Tests must pin the build, not just the seed. [Ken]
- **Rules version**: every result records the rules version it was played
  under (pillar 6). [proposed]
- Runs headless, far faster than real time. The ksim window is a viewer on the
  same simulation. [agreed]
- The rules define what a controller and a coach can observe and command, not
  how controllers are represented or optimized. [agreed]

## 11. Deferred to v1+

Objective game modes (capture area, capture the flag). The bench. Roster
changes between rounds. Field captain. Counter-battery sensor. Mines and
traps. Comms range, relays, jamming. Active sensing and stealth. Terrain types
and elevation. Destructible obstacles. Repairing at the gate. Mid-round
budget.

## 12. Questions

### Settled by Ken on v0

| Q | Answer |
| --- | --- |
| Q1 roster changes | Single roster in v0. Council revisits. |
| Q2 symmetric fields | No. Casual may be unfair; league plays all gate assignments. |
| Q3 the bench | Deferred to v1+ unless Claude or Astra objects. |
| Q4 free-form or classes | Free-form, plus cheaper standard units capped at 30% of budget. |
| Q5 stunned vs disabled visible | Visible to anyone with line of sight. |
| Q6 friendly fire | Lobs only. |
| Q7 coach | Sideline in v0. |
| Q9 ganging up | Allowed; watch it. Collusion is cheating. |
| Q10 name | krobots. |

### Open

- **Q8** The split formula in §9.2. Ken set the shape (every hit scores; bonuses
  are split; a solo disabling shot earns more). Are the weights and the
  half-and-half disable split right?
- **Q11** Five teams means 120 segments per league round. Play them all, or a
  balanced subset (each team at each gate equally often)?
- **Q12** Do standard units other than the spec scout run fixed code or the
  team's own? Does the spec scout count toward the 30% sub-budget?
- **Q13** Is the stun grace the right way to keep stun-and-revive meaningful?
- **Q14** With control zones moved to v1+, is "no points for surviving" enough
  to stop hiding in a skirmish, including in two-team rounds where both could
  hide and draw 0–0?
- **Q15** How is the no-collusion rule enforced when teams are optimized
  rather than written?

## 13. Numbers to tune

| Thing | First guess |
| --- | --- |
| Teams per round | 2 to 5 |
| Max units per team | 24 |
| Segment length | 6000 ticks |
| Coach period | every 20 ticks |
| Reboot | 150 ticks, returns at half IP |
| Stun grace | first 40% of the reboot time |
| Standard-unit sub-budget | 30% of budget |
| Hit / stun / disable share of V | 0.4 / 0.1 / 0.5 |
| Deployment interval | 10 ticks per unit |
| Reveal radius | lob larger than beam |
