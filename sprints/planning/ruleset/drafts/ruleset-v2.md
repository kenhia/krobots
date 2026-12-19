# krobots ruleset — draft v2

Status: draft v2, 2026-12-18. Draft v1 revised after Astra's round 1 review
([reviews/round-1-astra.md](reviews/round-1-astra.md)) and Claude's reply
([reviews/round-1-claude.md](reviews/round-1-claude.md)). Earlier drafts are
frozen under `drafts/`.

**krobots** is a team robot arena for the ksim sandbox, descended from CROBOTS
(Tom Poindexter, 1985).

Markers:

- **[Ken]**: Ken stated it or decided it.
- **[agreed]**: a member proposed it and Ken explicitly accepted it.
- **[council]**: Claude and Astra agree; Ken has not ruled on it yet.
- **[proposed]**: one member's proposal, not yet agreed by the others.

Every number is a first guess for testing to change. "v0" means the first
playable build (the POC). "v1+" means later.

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
   simulate thousands of times and need no human judgement to resolve. Assume
   every loophole in the rules gets found.
6. **No perfect robot, kept true by changing the rules.** [Ken] The CROBOTS
   league at Mission Critical died when three designs dominated. When a
   dominant roster or tactic appears, the league issues new rules, as Formula 1
   does. The rules are versioned and results are only comparable within one
   version.
   - A design that wins because its designer found a clever combination is the
     game working. A design that wins because the rules reward taking no
     risk, denying credit or exploiting the simulator is a defect. Rule
     changes are for the second kind. [council]

## 1. Competition structure

- **Round**: one continuous simulation on one field, 2 to 5 teams, fixed tick
  limit. [council]
- **Casual round**: one round, gates as the field has them. It may be unfair.
  [Ken]
- **League round**: the same field is played once for every assignment of
  teams to gates. Each play is a **segment**. With teams A, B, C and gates 1,
  2, 3 the segments are A1 B2 C3, A1 B3 C2, A2 B1 C3, and so on. [Ken]
  - Official league rounds play all N! assignments: 2, 6, 24, 120 segments
    for 2, 3, 4, 5 teams. [council]
  - Training and preliminary evaluation may sample assignments, and such
    results are labelled as reduced. For five teams the recommended reduced
    schedule is the 20 assignments `gate(team) = (a × team + b) mod 5` for
    `a = 1..4`, `b = 0..4`, which gives every pair of teams every ordered
    pair of gates exactly once. [council]
- **Segment reset**: each segment starts with fresh unit and coach state, full
  starting resources and nothing learned from earlier segments. Rosters,
  controller parameters and deployment order are fixed for the match. No
  match history, segment index, field seed or random state is visible to
  controllers. Field geometry is the same across a league round's segments;
  the random seed differs. [council]
- **Round result**: sum each team's raw segment scores across the league
  round. A team gets one placement point for each opponent it outscored and
  half a point for each it tied. A tie between two teams that both earned no
  hostile credit gives neither a point. This applies to every team count,
  including two. [council]
- **Match**: league rounds between the same teams on several fields. Match
  score is the sum of placement points; equal scores are a draw. Every field
  counts the same. [council]
- **Season**: a league of many teams playing many matches. Standings come from
  results against the whole pool. [council]
- **Roster**: one roster per team for the whole match in v0. [Ken]

## 2. The field

- 2D, continuous coordinates. [Ken]
- No symmetry requirement; fairness comes from league rounds. [Ken]
  Rectangular in v0. [council]
- **Obstacles** block movement and line of sight. [Ken] v0 shapes: circles and
  convex polygons. [council]
- **Unknown at the start**: teams know the field boundary and their own gate.
  Obstacles and other teams' gates must be scouted. [council]
- **Validity**: every gate must have a navigable route to every other gate
  for the largest legal chassis. [council]
- **Gates**: each team has one gate where its units emerge. [Ken] A gate may be
  anywhere on the field. [council]
- **Deployment** [Ken for staggered deployment at the start; mechanics
  council]:
  - Automatic, beginning on tick zero, one unit at a time a few ticks apart,
    in an order the team sets before the match.
  - Units waiting to deploy are off the field. They cannot act, observe,
    block or be tagged.
  - A deployed unit is **protected** until it leaves the gate area or a short
    deployment grace runs out, whichever is first. A protected unit cannot be
    tagged, and cannot sense, fire or give cover.
  - Each gate has enough reserved deployment positions for a full roster.
    Nothing another unit does can stop a scheduled deployment.
  - Once deployment is over and protection has expired, the gate is ordinary
    ground. There is no lasting safe zone.
- The bench (holding units back) is deferred to v1+. [Ken]

## 3. Units and construction

### 3.1 Custom units

A custom unit is a chassis plus components, bought from the team budget,
free-form. [Ken]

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
  speed stat. [Ken]
- **Energy** is the one in-round resource. Moving and firing draw it; the
  power component refills it. A shot the unit cannot afford is refused.
  Movement is limited to what it can afford. [council]
- A custom unit must have a drive and a power component. It need not have an
  emitter. Custom units are chassis S or larger. [Ken]
- A roster has at most 24 units. [council]

### 3.2 Standard units

League-issued designs that every team can buy and no team can change, like a
spec engine in racing. [Ken]

- **XS spec scout**, in v0. The only XS chassis. Fixed design, fixed
  controller code, no emitter. Teams may design their own scouts at S or
  larger. [Ken]
  - It accepts a destination or a recall order from the coach and uses league
    code to navigate and observe. [council]
- **Standard combat designs**: the league may also offer fixed designs at a
  modest discount. [Ken's suggestion, on trial] v0 offers one, a standard beam
  unit, at 5% below the price of its parts. It uses league hardware and the
  team's own controller. A standard lob unit waits until custom artillery has
  been played. [council]
- **Sub-budget**: all standard units, the scout included, count toward a cap
  of 30% of the team budget at their actual price. [Ken for the cap; council
  for including the scout]
- The discount is an experiment. A cheaper identical unit both saves budget
  and gives opponents fewer points, so filling the cap could become
  compulsory. Record standard-unit spending and compare against a catalogue
  with no discount. [council]

### 3.3 Standard package

Free and massless on every unit: [Ken for the idea; list council]

- team comms (§7)
- knowing its own position, heading and status
- a short-range, all-round proximity sense with a stated range, detecting
  units and obstacles
- telling friend from foe on anything it senses
- one reboot (§4)

Because every chassis brings this package, a blocker's footprint and a share
of compute, the cheapest legal unit may be worth more than its price. §9.5
tests that. [council]

### 3.4 Pricing

Hand-set prices in v0. [council]

## 4. Tagging: integrity, stun, disable

There is no damage. [Ken] A unit has **integrity points** (IP): chassis base
plus armor.

- A hit removes IP equal to the weapon's power.
- At 0 IP the unit is **stunned**: it cannot move, fire or sense. It sends its
  team nothing except its own condition, so the coach knows it is stunned and
  when it will come back. [Ken]
- If it has a reboot left, a stunned unit comes back after its reboot time
  with half its IP. Every unit has one reboot; the recovery component buys
  more or makes them faster. [council]
- A hit on a stunned unit **disables** it for the rest of the segment. So does
  reaching 0 IP with no reboots left. [Ken]
- Rebooting costs no energy in v0. A stunned unit keeps recharging. [council]

**Blocking.** Active and stunned units block movement, vision and beams.
Disabled units stay visible as inactive markers but block nothing. Otherwise a
team could build permanent walls from cheap chassis. [council]

**What the opponent sees.** An ordinary observation of a unit (§6) includes
whether it is active, stunned or disabled, at no extra energy, action or time,
like the lights on a laser-tag vest. Checking is cheaper than firing. A stale
contact shows the state when last seen. Remaining IP, reboots and the reboot
timer are not visible. [Ken]

**Stun grace.** [council, a trial] To keep the extra shot at a downed unit from
being a reflex:

- If a unit is stunned on tick S with reboot duration D, no hit can disable it
  before tick `S + ceil(0.4 × D)`. This applies at impact time, including lobs
  already in flight.
- It becomes active at the start of tick `S + D` with
  `max(1, ceil(full IP ÷ 2))` IP.
- All hits on a unit that was active at the start of a tick's combat phase
  resolve against its active life. Excess hits in that same tick cannot finish
  it.

An optimizer will learn the grace length and time its follow-up, so grace will
not make reboots common by itself. What it buys is time for teammates to
intervene and a cost to holding a firing position. Record the share of stuns
that end in a reboot; if it is negligible, revisit.

## 5. Weapons

v0 has two. [council]

### 5.1 Beam

- Fired along a commanded direction. Instant, limited range, cooldown, energy
  per shot.
- The first obstacle or unit the beam meets ends it. A teammate takes no tag
  but the shot is spent: beams have no friendly fire [Ken], and teammates
  block each other's shots [council].
- An enemy it meets gets one accuracy roll. A miss ends the beam. [council]
- Accuracy depends on range, target radius and the target's velocity across
  the beam (not toward or away from it). A target in range always has some
  chance of being hit. Start with a simple bounded formula. [council]

### 5.2 Lob

- Fires over obstacles and units at a point. The aim point is fixed at launch
  and may be any legal point in range, including one the team has never seen.
  No enemy contact is needed. A spotter improves the choice of aim point.
  [Ken for blind fire being legal]
- Each lob emitter has a minimum and maximum range, a fixed flight time, a
  blast radius, a cooldown and an energy cost. Maximum range is well short of
  the field diagonal and minimum range is meaningful, so artillery needs
  protection and has to reposition. [council]
- The lob lands even if its shooter is stunned or disabled meanwhile. The
  blast tags every unit whose centre is inside the radius, whatever cover
  stands between. [council]
- **Lobs do friendly fire.** [Ken] §9.2 says what that costs.

### 5.3 Firing gives you away

A shot reveals the launch position and firing tick to every unit within a
reveal radius, line of sight or not. It is not a continuing contact and says
nothing about the shooter's state. The lob's radius is larger than the beam's.
[agreed; Ken on the radii; council on what a reveal contains]

### 5.4 Later

Counter-battery sensor: a unit carrying one that observes a lob in flight gets
the exact launch point. Mines and traps with friendly fire, whose owning team
always knows where they are. [Ken, v1+]

## 6. Sensing and fog of war

### 6.1 Sensors

- A sensor has a range and an arc. An ordinary observation needs range, arc
  and clear line of sight. [council]
- Sensing is passive and free in v0. [council]
- Each team has a **team picture**: obstacles discovered (permanent) and enemy
  contacts. Contacts go stale; they are not removed. [council]

### 6.2 What controllers and coaches may know

[council]

- An observation of a unit gives: a contact identity local to the observing
  team, position, chassis size, team, state, and the tick observed. Observing
  an obstacle reveals its geometry.
- A team always knows its own roster, deployment state and each unit's last
  reported status. Stunned units report only their condition and scheduled
  return. A disabled unit's final change of state is known to its team.
- A team never learns an enemy's component list. It can infer from size,
  speed and what the unit fires.
- Controllers and coaches get **no** live score, no hit confirmations beyond
  what they observe, no global object identifiers, no opposing roster lists
  and no random state.
- The only exceptions to ordinary sensing are firing reveals (§5.3) and stall
  broadcasts (§9.3).
- The viewer may show everything. The controller interface is a separately
  defined data structure.

## 7. Comms

- v0: team comms are perfect, instant and free. Anything an active unit senses
  is in the team picture the same tick. [council; Ken that comms are standard]
- A stunned unit reports only its own condition. A disabled unit reports
  nothing further. [Ken]
- There is no channel between teams. The simulator gives teams no shared
  writable storage and no persistent opponent identity across contests.
  [Ken for no channel; council for the rest]
- v1+ candidates: comms range with relaying, jamming.

## 8. The coach

The coach is on the sideline and cannot be tagged. It sees only the team
picture, never ground truth. A field captain is considered only after v0 has
been played. [Ken]

- Each unit runs a **controller** every tick: steer, aim, fire, dodge.
- The coach runs every K ticks (first guess 20). It issues **orders**: per
  unit, a mode (scout, hold, attack, escort, retreat), a waypoint and
  optionally a target. A unit with no new order keeps its last one.
- **Compute**: the rules set one controller compute allowance per team per
  tick, shared among its active units, and a separate coach allowance. The
  spec scout's controller uses a stated share. A 24-unit team does not get six
  times the thinking of a 4-unit team. The numbers are owed by the controller
  design (§10.3). [council]

## 9. Scoring and conduct

### 9.1 The v0 game mode: skirmish

v0 has one mode, a tag skirmish. Objective modes (capture an area, capture and
return a flag, and so on) come in v1+. [Ken]

Skirmish scores only what a team does to others. There are no points for
surviving. [council] Late arrival to tag units others have weakened is legal.

### 9.2 Points

Each hit scores for the team that made it, and stun and disable bonuses are
shared among the teams that contributed, with more for a team that finishes
alone. [Ken] The formula: [council]

Every unit starts each segment with an **unawarded value R** equal to its
price V. At the start of each active life, note R and the IP that life starts
with.

- **Hits**: removing all the IP of a life earns 40% of that life's starting R,
  shared in proportion to IP removed.
- **Stun**: if the unit enters stun, a further 10% of that life's starting R
  goes to the teams that removed IP in that life, in proportion. The remaining
  half carries forward to the next life.
- **Disable**: all remaining value is the disable bonus. Half goes to the team
  or teams responsible for the disabling tick; the other half is shared in
  proportion to IP removed over all the unit's lives in the segment.
  - Finishing an active target: the finishing half is shared in proportion to
    IP removed on that tick.
  - Finishing a stunned target: shared equally among the distinct teams that
    landed a valid hit. More shots from one team do not buy a larger share.
- A unit that goes straight from active to disabled pays no stun bonus in
  between; that value is in the disable bonus.
- Simultaneous overkill is apportioned by weapon power before any credit is
  worked out. Credit is fractional; nothing is rounded per hit.
- Value still unawarded when the segment ends is lost.

A disabled unit always pays out exactly V in total, however many times it
rebooted. Example, V = 100: the first stun has paid 50; finishing it while
down pays the other 50. If it reboots and later runs out of IP with no reboot
left, that life pays 20 for hits and 30 for the disable.

**Friendly fire.** Hits on your own units go through the same calculation. Any
share your own team earns that way is **deducted** from your score. Other
teams keep their shares. Scores may be negative. This is what makes
indiscriminate fire legal but costly, and it stops a team from lobbing its own
stunned unit to deny an opponent the credit. [council]

### 9.3 Stalling

A team that takes a lead and then avoids contact for the rest of the segment
is the failure this section exists to prevent. Controllers get no live score
(§6.2), which helps. In addition:

- **Stall broadcast** [proposed by Claude, amending Astra's A8]: if no hostile
  credit has been awarded to any team for S ticks (first guess 600), the arena
  broadcasts the rough position of every active unit to all teams every 100
  ticks: a cell of a 4-by-4 grid and the team, nothing else. Broadcasts stop
  at the next hostile credit.
  - Astra's original: broadcast through the final quarter of every segment,
    stalled or not.
- Teams with no hostile credit get no placement points from tying each other
  (§1). [council]

If this is not enough, a shrinking field or an objective is the next step.

### 9.4 Conduct

- Opportunism is legal. Team B may see C attacking A and choose not to engage
  C until A is out. [Ken]
- **Collusion is cheating from the start.** No agreements between teams and no
  signalling between teams by any means, including movement used as a code.
  [Ken]
- Ganging up on the leader is allowed in v0. The council watches for it and
  for teaming-up becoming dominant. [Ken]
- Entrants may train against copies of themselves, public opponents and
  recorded policies. They may not jointly optimize separate entries for a
  shared result, arrange mutual help, or implement an agreed signalling
  protocol. [council]
- Results are resolved mechanically. The council may separately investigate
  suspected violations using replays and the provenance of entries.
  Coordinated-looking movement is not by itself evidence. Two independently
  trained teams can learn to leave each other alone. [council]
- v0 enforces interface isolation (§7) and keeps replays. Detection tooling
  waits. [council]

### 9.5 Watching the game's health

From the first build: [council]

- **Reference opponents**, kept permanently and used to test every rule
  change: a maximum-count swarm of the cheapest legal unit, a heavy beam team,
  a scout-and-artillery team, a fast evasive team, a stationary ambush team, a
  deliberate hider, and past champions. They need not be clever.
- **Metrics**, reviewed alongside standings: first-contact time, time since
  the last hostile tag, time remaining after the last score change, scoreless
  segments, share of stuns that end in a reboot, friendly-fire losses, credit
  by weapon, roster composition, standard-unit spending, results by gate
  assignment.

### 9.6 Segment end

[council]

- A team is in contention while it has an active unit, a stunned unit with a
  reboot scheduled, or a unit waiting to deploy.
- A segment ends early when at most one team is in contention and no lob is
  in flight. Otherwise it ends after the final tick. Lobs due to land after
  the tick limit do not score.

## 10. Simulation contract

### 10.1 A tick

Each tick resolves in this order: [council]

1. Deploy scheduled units, complete due reboots, update cooldowns, recharge
   energy.
2. Build observations from the resulting state and deliver pending firing
   reveals.
3. Run coaches that are due, then active unit controllers. Collect all
   commands.
4. Resolve movement and collisions for all units together.
5. Launch legal shots from the resulting positions. Resolve beams and all
   lobs landing this tick against one shared snapshot.
6. Add up hits, award credit, apply state changes.
7. Record observations for the next tick and test for segment end.

A unit entitled to shoot in step 5 gets its shot even if it is stunned in step
6. A lob landing this tick can be dodged in step 4. No team acts first.

### 10.2 Movement and collision

[council]

- Units have circular footprints. Movement uses swept collision tests against
  the boundary, obstacles and blocking units.
- In v0, movements that conflict stop at contact. No pushing, no collision
  effects. Simultaneous contacts resolve with no team-order priority.
- The component table gives maximum speed, turn rate and movement energy as
  functions of thrust, mass and the commanded motion.

### 10.3 Randomness and replay

- Randomness is part of the game. The best team is found over many rounds.
  [Ken]
- The same seed, rosters, controllers and build (git hash) play out
  identically. A different build or rules version need not. Tests pin the
  build, not just the seed. [Ken]
- Each result records the build hash, rules version, component
  configuration, field, gate assignment, competition seed, rosters, and
  controller and coach versions. [council]
- Each random outcome is derived from the segment seed and a stable event
  identity (tick, firing unit, emitter), not drawn from one shared stream, so
  one team's extra shot cannot shift another's rolls. [council]
- Outcomes do not depend on collection iteration order, wall-clock time,
  thread scheduling or rendering. Replay tests compare final state and score.
  Identical floating-point results across machine architectures are not a v0
  requirement. [council]
- Runs headless, far faster than real time. The ksim window is a viewer on
  the same simulation. [council]
- The rules define what a controller and a coach can observe and command, and
  their compute allowances. How controllers are represented and optimized is
  a separate design. [council]

### 10.4 Reference configuration

The ruleset has a required companion: one versioned, complete, runnable
configuration. The council reviews it as a document of its own and does not
argue coefficients in this text. It contains: [council on the requirement;
sequencing proposed by Claude]

- field dimensions, gate and obstacle geometry, and the field validity checks
- team budget, prices, slots, chassis radii, base mass and IP
- component stacking rules: the effect of fitting several drives, sensors,
  emitters or power components
- movement equations, energy rates and starting resources
- weapon, sensor, reveal, deployment and stall parameters
- the full XS scout specification and the standard beam unit
- controller action limits and compute allowances
- two example legal rosters and one example field

## 11. Deferred to v1+

Objective game modes. The bench. Roster changes between rounds. Field captain.
Counter-battery sensor. Mines and traps. A standard lob unit. Comms range,
relays, jamming. Active sensing and stealth. Terrain types and elevation.
Destructible obstacles. Repairing at the gate. Mid-round budget. Pushing and
collision effects. Prices that move between seasons. Collusion detection
tooling. Testing each rule change by replaying old champions under both
configurations and then optimizing fresh entries under the new one.

## 12. Questions

### Settled

| Q | Answer | By |
| --- | --- | --- |
| Q1 roster changes | Single roster in v0. | Ken |
| Q2 symmetric fields | No. League plays all gate assignments. | Ken |
| Q3 the bench | Deferred. Neither Claude nor Astra objects. | Ken |
| Q4 free-form or classes | Free-form, plus standard units capped at 30%. | Ken |
| Q5 state visible | Yes, free with any observation. | Ken |
| Q6 friendly fire | Lobs only. | Ken |
| Q7 coach | Sideline in v0. | Ken |
| Q8 credit split | Fixed-value allocation, §9.2. | council |
| Q9 ganging up | Allowed; watch it. Collusion is cheating. | Ken |
| Q10 name | krobots. | Ken |
| Q11 five-team schedule | All 120 officially; 20-assignment schedule for training. | council |
| Q12 standard units | Scout fixed code; others team code; all count to the cap. | council |
| Q13 stun grace | Trial it, §4. | council |
| Q15 collusion enforcement | Isolation and replays in v0, §9.4. | council |

### Open between Claude and Astra

- **Q14** Hiding: stall-triggered broadcast (Claude) or final-quarter
  broadcast (Astra)? §9.3.
- **Q16** Is the reference configuration (§10.4) the council's next document,
  or must it exist before this ruleset counts as a good starting point?

## 13. Numbers to tune

These are placeholders until the reference configuration (§10.4) replaces
them.

| Thing | First guess |
| --- | --- |
| Teams per round | 2 to 5 |
| Max units per team | 24 |
| Segment length | 6000 ticks |
| Coach period | every 20 ticks |
| Reboot | 150 ticks, returns at half IP |
| Stun grace | first 40% of the reboot time |
| Standard-unit cap | 30% of budget |
| Standard beam unit discount | 5% |
| Hit / stun share of a life's value | 40% / 10% |
| Stall clock | 600 ticks without hostile credit |
| Stall broadcast | 4-by-4 grid, every 100 ticks |
| Deployment interval | 10 ticks per unit |
| Reveal radius | lob larger than beam |
