# krobots ruleset — draft v12

Status: draft v12, 2026-12-20. This is v11 plus two rulings Ken made after
reading the scout controller specification
([notes/ken-on-scout-spec.md](notes/ken-on-scout-spec.md), verbatim; the
council's text is in
[../scout-controller/reviews/ken-notes-1-astra.md](../scout-controller/reviews/ken-notes-1-astra.md)).
Only an armed unit keeps its team in contention, whatever the scores (§9.6,
with §9.5, §10.3 and §11.1), and a competitive entry must contain at least
one armed unit (§3.1). Ken's two ruleset decisions are marked "v12
[agreed]"; the exact wording is Astra's. The qualification concerning the
future bench (§11.1), the additional statistical definitions (§9.5) and
the reading of the reference swarm (§9.5) are [council]. His third ruling, keep-away as a setting on the scout's
`GoTo`, is in reference configuration ref-11 and the scout specification.
In §9.6 the first two bullets and one paragraph, all council text, are
replaced; in §9.5 one sentence is. The [agreed] line in §3.1 is left in
place with its amendment below it. v11 is frozen as
`drafts/ruleset-v11.md`. **The simulator implements draft v12 and
ref-12** (`RULES_VERSION` `draft-12`, `CONFIG_VERSION` `ref-12`), armed
contention included (sprint 008), with the scout controller `scout-2`,
whose keep-away ignores extra-small contacts (sprint 009).

Added 2026-12-28 with sprint 010, still draft v12: results must be the same
on every supported machine (§10.3, two bullets marked "v12 [agreed]
(machine-independent replay ...)", replacing one council bullet that said
they need not be; the old bullet is kept below them). This follows Ken's
decision of 2026-12-20 on korg work item 5617. The text is Astra's
([reviews/s010-cp1-astra.md](reviews/s010-cp1-astra.md), section 7); Ken
accepted the wording on 2026-12-28
([notes/ken-on-sprint-009-011-council-text.md](notes/ken-on-sprint-009-011-council-text.md)).
No rule of play changes.

Added 2026-12-28 with sprint 011, still draft v12: what a league round is on
a field with more gates than teams, and how two teams are evaluated on one
(§1, two passages marked "v12 [agreed] (Astra, sprint 011 checkpoint 1; accepted
by Ken 2026-12-28)"; the superseded sub-bullet is kept below its
replacement). The text is Astra's
([reviews/s011-cp1-astra.md](reviews/s011-cp1-astra.md), section 1).

Draft v11, as it stood:

Status: draft v11, 2026-12-19. This is v10 plus the text Astra and Claude
agreed before the coach and orders build, so that build would not have to
guess
([../reference-config/reviews/coach-orders-pre-astra.md](../reference-config/reviews/coach-orders-pre-astra.md),
T1 to T20). Each addition is marked "v11 [council]" with its T number. Ken's rulings on the coach and orders text are recorded in `ken-on-coach-orders-text.md`. Sprint 006 implements draft v11 and ref-10, with the fixed XS spec scout controller deferred to sprint 007. Nothing is deleted except step 3 of §10.1,
which was council text. Where a v11 passage makes an older sentence exact
(the coach period in §8), the older sentence is left in place above it. v10
is frozen as `drafts/ruleset-v10.md`.

Draft v10, 2026-12-19, markers updated 2026-12-19 after Ken reviewed
the council text added for the combat build and for sprint 003
([notes/ken-on-combat-council-text.md](notes/ken-on-combat-council-text.md)).
He accepted every passage put to him; those now read "v9 [agreed]" and
"v10 [agreed]". He changed one rule: stunned units count in arena broadcasts
(§9.3, "v10 [Ken]"). Passages still marked "v10 [council]" were not put to
him as decisions: the step-by-step scoring arithmetic and the segment-end
sequence (which restate rules he had accepted), the result and replay
record, and four passages that came out of the sprint 003 reviews. The
simulator implements all of v10 as of sprint 003.

As first written, v10 was v9 plus the text Astra and Claude
agreed before sprint 003 so that the build of firing reveals, hit reports,
scoring, arena broadcasts and segment end would not have to guess. Each
addition is marked "v10 [council]"; Ken has not ruled on any of them. The
text is Astra's
([../reference-config/reviews/sprint-003-pre-astra.md](../reference-config/reviews/sprint-003-pre-astra.md),
S1 to S21), which also says which are new decisions and which only make an
existing rule exact. The first three bullets of §9.6, already [council], are
replaced. No [Ken] or [agreed] sentence is changed. v9 is frozen as
`drafts/ruleset-v9.md`. (That was true when v10 was written; see above.)

Draft v9, 2026-12-19. This is v8 after Ken reviewed every rule change
sprint 001 made ([notes/ken-on-sprint-001-rulings.md](notes/ken-on-sprint-001-rulings.md),
verbatim). He accepted all of them, so the passages marked "v7" and "v8" are
now [agreed]. He amended one (§2: the field boundary is known "if the match
provides it") and added two rules, each marked "v9": a starting survey (§2,
detail in reference configuration ref-8 §2.2) and one contact identity per
enemy unit for the whole team (§6.1). He also accepted C7, so a missed beam
ends there in V0 (§11.2). v8 is frozen as `drafts/ruleset-v8.md`. As of sprint
002, the simulator follows draft v9 and ref-8 for the simulation core,
sensing, unit life cycle and weapons. Firing reveals, hit reports, scoring,
arena broadcasts and segment end are scheduled for sprint 003. Coaches, orders
and the spec scout's fixed controller follow later. Astra reviewed this text
and its corrections are in
([../reference-config/reviews/ken-rulings-astra.md](../reference-config/reviews/ken-rulings-astra.md)).

Before the combat build, Astra also named six places where a builder would
have had to guess (reboot state, stun grace against each weapon, friendly
beam fouls, coincident disabled markers, and firing reveals against
contacts). Claude agrees with each. They are in §4, §5.1, §5.3 and §6.1,
marked "v9 [council]": Ken has not ruled on them. The text is Astra's
([../reference-config/reviews/ken-rulings-confirm-astra.md](../reference-config/reviews/ken-rulings-confirm-astra.md)).

Draft v8, 2026-12-19. This was v7 plus the [council] rulings from
sprint 001 checkpoint 3 (S3, T1, T2, T3 and the §10.2 alignment with the
reference configuration's collision rule) and checkpoint 4 (enemy team
labels, §6.1), agreed by Claude and Astra, each marked "v8". The text is Astra's
([../reference-config/reviews/sprint-001-cp3-astra.md](../reference-config/reviews/sprint-001-cp3-astra.md)).
The checkpoint 3 rulings S1, S2, T4 and M6 are in ref-7. v7 is frozen as
`drafts/ruleset-v7.md`.

Draft v7, 2026-12-19. This is v6 plus one [council] change from
sprint 001 checkpoint 1 (ruling A1, agreed by Claude and Astra): a roster holds at least one unit (§3.1), marked "v7". The
other checkpoint 1 rulings (A2 to A5) are in the reference configuration,
ref-5 §9.1. v6 is frozen as `drafts/ruleset-v6.md`.

Draft v6, 2026-12-18. This is v5 (Ken's notes on v3, then Astra's
round 4 and round 5 corrections) plus the rulings Ken gave when he accepted
the reference configuration
([../reference-config/notes/ken-on-ref-2.md](../reference-config/notes/ken-on-ref-2.md)).
Each v6 change is marked "v6". Claude and Astra agree on the mechanics.
Items marked `[council]` have not been ruled on by Ken. Earlier drafts are
frozen under `drafts/`; every review is under `reviews/`.

**krobots** is a team robot arena, a sibling of the ksim sandbox, descended from CROBOTS
(Tom Poindexter, 1985).

Markers:

- **[Ken]**: Ken stated it or decided it.
- **[agreed]**: a member proposed it and Ken explicitly accepted it.
- **[council]**: Claude and Astra agree; Ken has not ruled on it yet.
- **[proposed]**: one member's proposal, not yet agreed by the others.

Every number is a first guess for testing to change. "v0" means the first
playable build (the POC). "v1+" means later.

## Terms

[Ken, 2026-12-19] Three words that are easy to mix up:

- **Manager** (team manager): the agent or person who designs and codes a
  team: its roster, its coach and its controllers. A manager works between
  matches and takes no part in one.
- **Coach**: the team's sideline program. It runs during a match, less often
  than every tick, and directs the team's units (§8).
- **Controller**: the program that runs one unit, tick by tick (§8).

Earlier drafts and notes say "team builder" or "team author" for the
manager. Ken's own notes before this date sometimes say "controller" for
the manager; they are kept verbatim.

## 0. Pillars

1. **Sport, not war.** [Ken] Combat is laser tag. Units are disabled, never
   destroyed. When the round ends the teams shake hands and go home.
2. **N teams from day one.** [Ken] Two-team rounds are the common case, but
   nothing in the rules or the data model assumes two. Target 2 to 5.
3. **Budgets make teams different.** [Ken] Every team spends the same budget.
   Many light units and a few heavy ones must both be reasonable choices.
4. **Information is a resource.** [Ken] Fog of war. A team knows only what its
   units have sensed and shared. v9: The starting survey and the other
   explicit exceptions in §6.2 qualify this principle. [agreed]
5. **Teams are optimized, not hand-coded.** [Ken] So a round must be cheap to
   simulate thousands of times and need no human judgement to resolve. Assume
   every loophole in the rules gets found.
6. **No perfect robot, kept true by changing the rules.** [Ken] The CROBOTS
   league at Mission Critical died when three designs dominated. When a
   dominant roster or tactic appears, the league issues new rules, as Formula 1
   does. The rules are versioned and results are only comparable within one
   version.
   - Finding a clever winning combination is part of the sport. Exploiting
     unintended incentives or simulator behaviour is a defect. The league may
     revise rules to correct defects, or to restore competition when a
     legitimate design or tactic becomes persistently dominant. [council]

## 1. Competition structure

- **Segment**: one continuous simulation on one field with one assignment of
  teams to gates, 2 to 5 teams, and a fixed tick limit. [council]
- **Casual round**: one segment, gates as the field has them. It may be
  unfair. [Ken]
- **League round**: the same field is played once for every assignment of
  teams to gates, one segment each. With teams A, B, C and gates 1, 2, 3 the
  segments are A1 B2 C3, A1 B3 C2, A2 B1 C3, and so on. [Ken]
  - v12 [agreed] (Astra, sprint 011 checkpoint 1; accepted by Ken 2026-12-28):
    An official league round with N teams and G eligible gates plays every
    assignment of the N teams to distinct eligible gates once. It therefore
    has G!/(G−N)! segments. When G = N this is N! segments. The eligible
    gates are fixed before the round. All segments of the round contribute to
    one round result, so a field with additional eligible gates does not
    receive additional match weight.
  - *Superseded by the bullet above, kept for the record:* "Official league
    rounds play all N! assignments: 2, 6, 24, 120 segments for 2, 3, 4, 5
    teams. [council]"
  - Training and preliminary evaluation may sample assignments, and such
    results are labelled as reduced. For five teams the recommended reduced
    schedule is the 20 assignments `gate(team) = (a × team + b) mod 5` for
    `a = 1..4`, `b = 0..4`, which gives every pair of teams every ordered
    pair of gates exactly once. [council]
  - v12 [agreed] (Astra, sprint 011 checkpoint 1; accepted by Ken 2026-12-28):
    For two-team evaluation, each selected pair of gates may be treated as a
    separate experimental round of two segments. Report the gate pairs
    separately. A pooled experimental figure gives each selected pair equal
    weight and is labelled as such.
- **Segment reset**: each segment starts with fresh unit and coach state, full
  starting resources and nothing learned from earlier segments. Rosters,
  coach and controller parameters, and deployment order are fixed for the
  match. No match history, segment index, field seed or random state is
  visible to controllers. Field geometry is the same across a league round's
  segments; the random seed differs (§10.3). [council]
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

- 2D. Positions are real numbers, not grid cells. The field is bounded with
  hard edges: a unit stops at an edge and nothing wraps around to the other
  side. The field need not fit in the viewer's window. [Ken]
- No symmetry requirement; fairness comes from league rounds. [Ken]
  Rectangular in v0. [council]
- **Obstacles** block movement and line of sight. [Ken] v0 shapes: circles and
  convex polygons. [council]
- **Unknown at the start**: v9: At the start of a segment each team knows
  its own gate area and inward heading, its own deployment pads and
  schedule, and the number of participating teams. [agreed] It knows the
  field boundary if the match provides it. [Ken] In V0 every match provides
  it. [agreed] It receives no field identifier, other gate locations or
  assignments, obstacle list or opposing roster information. Apart from
  obstacle blocks supplied by the starting survey, obstacles and other
  teams' gates must be scouted. [agreed]
  - v9: **Starting survey.** [Ken] Every team receives a starting survey
    before tick 0, looking all round from the centre of its starting
    positions out to a short distance. [council] The survey may discover no
    obstacle blocks. The distance and what the survey can see are in the reference
    configuration (§2.2).
  - v6: a gate area is a marking on the ground. Sensing any part of it
    reveals its outline and whose it is, and nothing else. [Ken]
  - v6: an obstacle is discovered a piece at a time, so sensing one end of a
    long wall does not reveal all of it. The reference configuration says
    how obstacles are divided. [Ken]
- **Validity**: v9: every gate must have a navigable route to every other
  gate, with the reachability margin specified in the reference
  configuration §9.1. [agreed for connectivity, Ken for the margin]
- **Gates**: each team has one gate where its units emerge. [Ken] A gate may be
  anywhere on the field. [council]
- **Deployment** [Ken for staggered deployment at the start; mechanics
  council]:
  - Automatic, beginning on tick zero, one unit at a time a few ticks apart,
    in an order the team sets before the match.
  - v6: a unit waiting to deploy sits on its launch pad behind an opaque
    force field. The pad is on the field: it is an obstacle, and any unit
    that senses it can tell it is a launch pad, but not what is behind it.
    The waiting unit cannot act, observe or be tagged. When the unit deploys
    the field drops and the pad is ordinary ground. [Ken]
  - A deployed unit is **protected** until it leaves the gate area or a short
    deployment grace runs out, whichever is first. A protected unit cannot be
    tagged and cannot sense or fire. It occupies space for movement but does
    not obstruct vision or beams, so it is no one's shield.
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
  power component refills it. [council]
  - Movement takes energy first and is limited to what the unit can afford.
  - A controller gives its firing requests as an ordered list. They are
    checked in that order against the remaining energy and the cooldowns;
    one that cannot be afforded or is not ready is refused. The accepted
    shots then resolve together with every other team's.
- A custom unit must have a drive and a power component. It need not have an
  emitter. Custom units are chassis S or larger. [Ken]
- v7: A roster contains at least one unit and at most 24 units. It need not
  contain an armed unit. [agreed]
- v12 [agreed] (one armed unit per competitive entry, Ken 2026-12-20;
  amends the v7 bullet above): A roster contains at least one unit and at
  most 24 units. An individual unit need not carry an emitter. A
  competitive skirmish entry must contain at least one armed unit as
  defined in §9.6. Entirely unarmed rosters remain available for
  non-competitive tests and demonstrations. The condition is enforced when
  an entry is admitted to a competitive segment, not when a roster is
  built. (Without it a scouts-only entry would end every two-team segment
  after tick 0 with no hostile credit, and deny its opponent placement
  points without playing.)
- v12 [agreed] (diagnostic admission, Ken 2026-12-20; sprint 008
  checkpoint 1 review): Diagnostic admission applies to the entire segment. A
  diagnostic segment produces no official score or placement result,
  regardless of the rosters entered. All other entry and field validity
  requirements still apply.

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

v11 [council] (T17, the fixed scout controller): The simulator selects and
constructs the fixed controller for every XS spec scout, irrespective of the
team program or roster in which it appears. A team cannot replace, wrap,
initialize, parameterize or inspect that controller. Its only team-program
input beyond the ordinary controller observations is its permitted scout
order. Changes to the fixed controller are versioned league changes subject to
council review. All teams in a match use the same version.

v11 [Ken, 2026-12-19]: The source and specification of the fixed scout
controller, and of any spec unit the league supplies later, are published
to every manager. A manager needs to know how a spec unit behaves to
choose between buying it and building their own, and it serves as a worked
example of a unit controller. A spec part cannot be changed, but its
specification is open. "Inspect" in the paragraph above therefore means
only that a team's program has no access to a running scout's private
memory during a segment. [That reading of "inspect" is Claude's; council]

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
  reaching 0 IP with no reboots left; that unit is never stunned, it goes
  straight to disabled, and it pays the disable bonus (§9.2). [Ken]
- Rebooting costs no energy in v0. A stunned unit keeps recharging. [council]

**Blocking.** Active and stunned units block movement, vision and beams.
(A unit still under deployment protection blocks movement only, §2.) Disabled
units stay visible as inactive markers but block nothing and are ignored when
weapons resolve. Otherwise a team could build permanent walls from cheap
chassis. [council]

**What the opponent sees.** An ordinary observation of a unit (§6) includes
whether it is active, stunned or disabled, at no extra energy, action or time,
like the lights on a laser-tag vest. Checking is cheaper than firing. A stale
contact shows the state when last seen. Remaining IP, reboots and the reboot timer are not visible. [Ken]
v6: an observation also shows whether an active unit is still under
deployment protection. [Ken]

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

v9 [agreed]: A reboot consumes one remaining reboot and begins a new active
life. The unit retains its identity, position, heading, stored energy, emitter
cooldowns, current order and private controller state. It returns with the
specified reboot IP and zero speed. It receives no deployment protection. Its
controller runs and it may sense, move and fire on the reboot tick under the
ordinary rules. A stunned or disabled unit's controller does not run.

v9 [agreed]: A stunned unit's footprint continues to block beams throughout
stun grace. An enemy beam meeting it uses the ordinary accuracy rule. A
successful roll or a lob blast during grace produces no valid hit, IP change,
credit or hit report and does not restart either timer. Once grace ends, any
valid hit disables the still-stunned unit. All simultaneous valid finishing
hits are retained for scoring and reporting.

## 5. Weapons

v0 has two. [council]

### 5.1 Beam

- Fired along a commanded direction. Instant, limited range, cooldown, energy
  per shot.
- The first obstacle or blocking unit (§4) the beam meets ends it. A teammate takes no tag
  but the shot is spent: beams have no friendly fire [Ken], and teammates
  block each other's shots [council]. Striking a teammate with a beam is a
  scoring foul (§9.2). [Ken]
- An enemy it meets gets one accuracy roll. [council] A miss ends the beam
  in V0. [agreed, v9]
- Hit probability falls with range and with the target's speed across the
  beam (not toward or away from it), and rises with target radius. A target
  in range always has some chance of being hit. Start with a simple bounded
  formula; the curves belong in the reference configuration. [council]

- v9 [agreed]: A beam meeting a blocking teammate ends there without an
  accuracy roll. It records a beam foul even if the teammate is stunned. If
  stun grace would prevent the corresponding friendly lob from producing a
  valid hit, the foul's deduction is zero.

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

A shot reveals the launch position and firing tick to units within a reveal
radius, line of sight or not. It is not a continuing contact and says nothing
about the shooter's state. The lob's radius is larger than the beam's.
[agreed; Ken on the radii; council on the rest]

Only a unit that is active and unprotected at the moment of launch receives a
reveal. Its team has the observation on the next tick. Stunned, disabled and
protected units receive nothing, so a field of downed scouts is not a
detection network. A receiver stunned later in the same tick keeps what it
received. [council]

**Hit reports.** Every valid hit on a unit gives its team the shot's launch
position and launch tick, whatever the reveal radius. This applies to beams
and lobs, to hits that stun or disable, and to finishing hits on stunned
units. Simultaneous hits give separate reports. Reports arrive at the next
observation step and stay in the team picture, so the unit still has them
when it reboots. They do not give the shooter's identity or where it is now.
Protected units, disabled markers and hits stopped by stun grace produce no
report. [Ken that a unit knows where the round that hit it came from; council
on the detail]

The v1+ counter-battery sensor still has a job: it finds artillery before
impact, from misses, and from shots aimed at someone else.

v9 [agreed]: Firing reveals and hit reports are separate event observations.
They do not create, refresh, identify or otherwise modify ordinary unit
contacts. A team may infer an association from information it already
possesses. The simulator supplies no association. Ordinary observations of a
previously identified unit continue to update its existing team-local contact
under §6.1.

v10 [agreed]: Every accepted shot generates one firing reveal for each
opposing team with at least one eligible receiver. A receiver is an active,
unprotected unit whose centre is within the emitter's reveal radius of the
firing unit's centre. Use both centres and both units' states after movement
in step 5, before any combat state changes. Range is inclusive. Sensor range,
sensor arc, obstacles, launch pads and intervening units have no effect.

A team receives at most one reveal per shot, however many of its units receive
it. Separate shots give separate reveals, including shots from different
emitters on the same unit. The firing team receives no reveal of its own shot.

A miss, a blocked beam, a beam foul and a lob that eventually lands off the
field all give the ordinary firing reveal. A refused request gives none. A lob
gives its reveal at launch only.

v10 [agreed]: A firing reveal contains exactly the firing tick and the firing
unit's centre at launch. It contains no team, unit or contact identity, weapon
or emitter identification, heading, aim point, impact position, result,
receiver identity or receiver count. Its delivery does not discover an enemy
team or allocate a team label.

v10 [agreed]: Each valid weapon hit generates one hit report for the team of
the unit hit. The report contains exactly that unit's friendly roster
position, the impact tick, the shot's launch tick and the firing unit's centre
at launch. It contains no firing-team or firing-unit identity, weapon or
emitter identification, power, IP removed, impact position, scoring
information or other result.

This includes friendly lob hits, including self-hits. A single lob hitting
several units generates one report per unit hit. Separate simultaneous hits on
the same unit generate separate reports, even when their report contents are
identical.

The firing team receives no report by virtue of having fired. A team whose own
lob hits one of its units receives that unit's ordinary hit report. A beam
foul, a miss, a refused request or an invalid hit generates no hit report.

A firing reveal and a hit report are independent observations. Receiving
either does not suppress, replace or link the other.

## 6. Sensing and fog of war

### 6.1 Sensors

- A sensor has a range and an arc. An ordinary observation needs range, arc
  and clear line of sight. [council]
- Sensing is passive and free in v0. [council]
- Each team has a **team picture** containing permanently discovered obstacle
  blocks and gates, observed launch pads, and enemy contacts. Contacts and
  pad observations can go stale; they are not removed. [council; v6 for
  blocks, gates and pads]
- v8 [agreed]: Observed launch pads include a team's own launch pads.
  Knowledge of its own deployment schedule is separate from its observations
  of the field.
- v8 [agreed]: Each team uses label 0 for itself and assigns enemy labels
  1, 2, and so on in order of first discovery. For enemies first discovered
  on the same tick, order each by its least observed key `(x, y, kind)`,
  comparing coordinates in that order and placing a unit centre before a
  gate's minimum corner at equal coordinates. A team's label applies to all
  its observed units and gates and remains fixed for the segment.
- v9 [Ken]: An enemy unit keeps one contact identity in a team's picture
  for the whole segment. Any unit of the team that observes it, at any
  time, updates that same contact, whether or not contact was lost in
  between. (Why, in the game's own terms: every unit's emissions are
  distinctive. The first sighting records them, and every unit on the
  team can match a later sighting against that record.)

- v9 [agreed]: When newly observed units have identical centre coordinates,
  distinguish them first by their observable state, chassis size and any
  already established team label. Where otherwise indistinguishable
  observations still require separate identities, use a reproducible,
  observing-team-local tie-break independent of collection order. No
  underlying engine identity is disclosed. The same applies to identical
  first-discovery keys for enemy teams.

v10 [agreed]: A broadcast uses the receiving team's ordinary team labels. On
a broadcast tick complete ordinary team discovery and label assignment first.
For any remaining unlabelled teams represented in the broadcast, assign new
labels in lexicographic order of their complete ordered lists of occupied
cells. If these lists are identical, use the existing reproducible
observing-team-local tie-break for indistinguishable teams. Use no undisclosed
position, unit count or roster information to distinguish the lists.

A team first identified by broadcast retains that label when one of its units
or gates is subsequently observed. A broadcast allocates no unit contact
identity and changes no existing contact's last observation. Publish broadcast
entries in increasing local-label order.

v10 [agreed]: The team picture also contains separate histories of firing
reveals and hit reports (§5.3). Events from tick `t` become available together
in step 2 of tick `t + 1`, before any coach or controller runs, and remain in
the picture for the rest of the segment. Delivery does not depend on whether a
receiving unit is still active or whether any controller runs that tick.

Order each history by delivery tick, then by its disclosed contents: launch
tick, launch x, launch y, and, for hit reports, friendly roster position.
Preserve the multiplicity of identical records. No event identifier, hidden
tie-break, engine ordering or association between histories is supplied.

### 6.2 What controllers and coaches may know

[council]

- An observation of a unit gives: a contact identity local to the observing
  team, position, velocity (direction and speed) [Ken], chassis size, team,
  state, and the tick observed. v6: Observing a static obstacle reveals the geometry of the discovered
  piece (§2). Observing a closed launch pad reveals the temporary pad as
  specified in the reference configuration.
- v8 [agreed]: A team always knows its own roster, each unit's deployment
  state and its last reported status. A waiting unit's pad and deployment
  tick are known. An active unit, including a protected one, reports its
  position, heading, velocity, current IP, energy and protection flag at the
  observation step. A stunned unit reports only its condition and scheduled
  return. A disabled unit reports its final change of state. Earlier reports
  may be retained with their observation ticks. Hit reports remain subject to
  §5.3.
- v9 [agreed]: An active unit, including a protected one, also reports the
  ready tick of each of its emitters, in emitter order. Its own controller,
  its teammates and its coach receive this information at the observation
  step. The reports of waiting, stunned and disabled units are unchanged.
- v9 [agreed]: A unit's controller alone receives the result of each firing
  request it issued, in request order. Each result says whether the request
  fired or was refused and, if refused, why. Results become available at the
  next observation step and are supplied once, on the controller's next call.
  A stun does not discard pending results. These acknowledgements reveal no
  contact, obstruction, impact, hit, miss, foul, accuracy draw or effect on
  any unit.
- A team never learns an enemy's component list. It can infer from size,
  speed and what the unit fires.
- Controllers and coaches get **no** live score, no global object
  identifiers, no opposing roster lists and no random state. They get no hit
  confirmation except by observation: a unit that can see an enemy sees its
  state, so a coach that keeps eyes on the enemy can keep a fair picture of
  its condition, at the cost of the units and compute spent watching. [Ken]
- v9: The only exceptions to ordinary unit sensing are the starting survey
  (§2), firing reveals and hit reports (§5.3), and arena broadcasts (§9.3).
- The viewer may show everything. The controller interface is a separately
  defined data structure.

v10 [agreed]: Every running controller and the coach may read the same team
picture, including its combat observation histories and arena broadcasts. A
protected unit cannot originate a sensing observation or receive a firing
reveal directly, but its controller may read observations shared by its team.
Private firing-request results remain private.

v11 [agreed] (T2, inputs): The coach and every running controller receive the
current segment tick, the field information permitted by §2, the team's
complete roster in deployment order, each roster unit's built design, pad and
scheduled deployment tick, the friendly reports specified in this section, and
the same team picture. These are read-only inputs.

v11 [agreed] (refusal notice, after Ken's note on T7); amends T2: The coach
additionally receives the standing order for every roster unit, as it stood
before this coach call. A controller additionally receives its own unit's
current status, including signed speed, its own standing order, any pending
order-refusal notice and its private firing-request results. A controller
receives no other unit's orders, order-refusal notices or private
firing-request results. Neither program receives another program's private
memory.

An order-refusal notice tells the controller that its coach attempted to
replace its standing order and that the replacement was refused. It gives the
tick of the refusal only. It supplies neither the refused order nor the reason
for refusal.

v11 [agreed] (random streams, after Ken's question on T13): In addition to
their observations, coaches and team-written controllers may draw from their
own simulator-supplied random streams as specified in the reference
configuration. A random draw is private to the program drawing it. It is not
an observation, a friendly report or an entry in the team picture. A program
may use a draw in any decision it is otherwise permitted to make.

Earlier friendly reports need not be supplied again. A program may remember
information it received on an earlier call within the segment.

v11 [agreed] (T10, what a team may know): A team may know the public rules
and numerical mechanics in force, including the component catalogue, movement
and weapon parameters, deployment and coach periods, broadcast schedule and
grid, and configured segment tick limit. A configured override of a public
parameter is supplied at its effective value. These inputs are identical for
all teams in the segment.

Field-specific information is limited to §2 and subsequent permitted
observations. Team code receives no field identifier, field definition, gate
number, entrant identifier, opposing program identity, segment index,
competition or segment seed, or precomputed information about the undiscovered
field. These restrictions apply to coaches and to program construction as well
as to controllers.

v11 [council] (sprint 006 checkpoint 1, H1): Publish catalogue chassis in
chassis-identity order and catalogue components in component-identity order,
independently of their storage order. Preserve roster deployment order and the
declared order of fitted components where that order has a rules meaning.

v11 [agreed] (random streams, after Ken's question on T13): Access to a
private random stream supplies draw values only. It does not disclose a
competition seed, segment seed, stream key, engine identity or the state of
any simulator random generator. The prohibition on receiving random state does
not prohibit the private draws specified above.

## 7. Comms

- v0: team comms are perfect, instant and free. Anything an active unit senses
  is in the team picture the same tick. [council; Ken that comms are standard]
- A stunned unit reports only its own condition and scheduled return. A
  disabled unit's last report is that it is disabled. Hit reports (§5.3) are
  the one addition to both. [Ken]
- There is no channel between teams. The simulator gives teams no shared
  writable storage and no persistent opponent identity across contests.
  [Ken for no channel; council for the rest]
- v1+ candidates: comms range with relaying, jamming.

v11 [council] (T8, channels): In V0 the communication channels are the
automatic sharing of observations and friendly reports specified in §6, and
the coach's orders specified in §8. There is no additional unit-to-unit,
unit-to-coach or coach-to-unit message channel. Programs cannot append data to
an observation or friendly report.

Shared observations and friendly reports are available without a transmission
charge, bandwidth limit or additional delay at the steps specified by the
rules. Orders are subject to the coach period and order format. A protected
unit runs its controller and reads shared information normally, subject to its
sensing and firing restrictions. Waiting, stunned and disabled units do not
run controllers. The engine maintains their permitted reports and standing
orders independently of controller execution.

## 8. The coach

The coach is on the sideline and cannot be tagged. It sees only the team
picture, never ground truth. A field captain is considered only after v0 has
been played. [Ken]

- Each unit runs a **controller** every tick: steer, aim, fire, dodge.
- The coach runs every K ticks (first guess 20). It issues **orders**: per
  unit, a mode (scout, hold, attack, escort, retreat), a waypoint and
  optionally a target. A unit with no new order keeps its last one.
  v6: [Ken's suggestion, council recommendation] Some modes have predefined
  meanings. Teams may define additional modes within a fixed order-data
  limit. Units supplied with league controller code accept only the orders
  that code supports.
- **Compute**: the rules set one controller compute allowance per team per
  tick, shared among its active units, and a separate coach allowance. The
  spec scout's controller uses a stated share. A 24-unit team does not get six
  times the thinking of a 4-unit team. Compute accounting, and what happens
  when an allowance is exceeded, are deterministic and do not depend on how
  fast the host machine is. The numbers are owed by the controller design (§10.3). [council]
- v6: **pre-league exception.** The pre-league build (§14.2) has no compute
  metering, the spec scout included. Controllers and coaches are still
  deterministic and isolated, and results from that build are labelled
  unmetered. [Ken]

v11 [council] (T1, when the coach runs; this makes the "every K ticks" bullet
above exact): The coach runs once on tick 0 and once every K ticks thereafter,
where K is the positive coach period in the reference configuration. It runs
on each such tick played, irrespective of how many of its units are active or
whether firing has closed. Deployment, a reboot, a new observation and a
change of state do not cause an additional coach call.

v11 [agreed] (T2): The coach's permitted inputs are specified in §6.2. Its
only output affecting play is the set of orders specified in the reference
configuration. It cannot command movement or firing directly.

v11 [agreed] (T15, failed runs): In the pre-league build an invalid returned
command or order is handled by the reference configuration. A failure to
construct a program, a panic during a program operation, or failure to return
from an operation is a failed simulation run. It supplies no competitive
result or placement. A failed invocation is not retried within the segment and
its partially produced commands are not played.

An operator or external supervisor may abandon a failed or unresponsive run. A
host-time limit does not determine a game outcome. Record the failure and,
where available, the program, operation, roster position and tick at which it
occurred.

v11 [council] (sprint 006 checkpoint 2, J1): Program operations include
identification, construction, ordinary execution and replay-state declaration.
A panic in any of these operations fails the run. Replay declarations are
collected at deterministic points in simulation execution. Inspection,
rendering and result collection read recorded declarations and do not invoke
team programs. Failure reporting must not require another invocation of the
failed program.

v11 [council] (sprint 006 checkpoint 2, J5): On a program failure, finish
collecting outcomes from the current program phase for deterministic failure
reporting. Do not begin a later phase or apply the failed phase's gameplay
outputs. Record the failure at the lowest gate number and then lowest roster
position among failures in that phase. Previously completed phases and
attempted calls may remain in the diagnostic record. The failed tick is not
counted as completed.

v11 [council] (sprint 006 final review, K1): Finish collecting outcomes from
independent programs in the failing phase. Once a program instance has failed,
do not invoke it again, including for another construction operation in that
phase.

v12 [agreed] (Ken 2026-12-20; sprint 007 checkpoint 1, ruling 3): The fixed scout controller
is a league program. Its construction, execution and replay-state declaration
are subject to the same failed-run rules as team programs. Record a failure of
that controller against its released controller version, with the gate,
roster position, operation and tick. It is a league failure and incurs no team
fault or penalty. The run supplies no competitive result or placement.

**Pre-season.** v12 [agreed] (Ken's proposal of 2026-12-20, with Claude's
and Astra's additions, which he accepted the same day; verbatim in
[notes/ken-on-sprint-007-008-council-text.md](notes/ken-on-sprint-007-008-council-text.md)): A league season is preceded by a pre-season in which problems with
spec units and team programs are found and corrected. Pre-season results do
not count toward standings. A manager may correct its team's programs between
pre-season matches. The ordinary requirement that a team's roster, deployment
order and program parameters remain fixed throughout a match applies. A
failed pre-season segment need not be replaced to complete a competitive
result.

The council inspects every failed pre-season run. It retains the failure
record and the information needed to investigate the failure. The council may
issue a notice to all managers describing the problem in general terms
without identifying the team that encountered it. It may withhold a notice
whose disclosure would reveal a novel tactic or strategy.

The complete failure record is available to the council. An affected manager
receives the information needed to correct its own program, subject to the
restrictions on disclosure of other teams' code and private information. A
general notice does not grant access to another team's failure record.

A correction that changes the released behaviour of a spec unit is published
under a new controller version under §3.2.

Not yet written (for the league rules): what happens to a regular-season
segment lost to a league failure. Astra's recommendation is in
[reviews/ken-1220b-astra.md](reviews/ken-1220b-astra.md).

## 9. Scoring and conduct

### 9.1 The v0 game mode: skirmish

v0 has one mode, a tag skirmish. Objective modes (capture an area, capture and
return a flag, and so on) come in v1+. [Ken]

Skirmish awards credit for tagging opponents and a bonus to the last team
standing (§9.6). There are no points for individual surviving units or for
merely reaching the tick limit. [council] Late arrival to tag units others
have weakened is legal.

### 9.2 Points

Each hit scores for the team that made it, and stun and disable bonuses are
shared among the teams that contributed, with more for a team that finishes
alone. [Ken] The formula: [council]

Every unit starts each segment with an **unawarded value R** equal to its
price V. At the start of each active life, note R and the IP that life starts
with.

- **Hits**: each hit pays at once
  `0.4 × (that life's starting R) × (IP it removed ÷ that life's starting IP)`,
  and that amount comes off the unit's unawarded value. A unit that loses 3
  of 10 IP and survives has still paid for those hits. Removing a whole life
  therefore pays 40% of its starting R.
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

**Beam foul.** [Ken that friendly fire carries a scoring penalty and that the
beam's is the heavier; the mechanism is council] A beam whose first blocking
intersection is a teammate is a scoring foul. Work out the deduction a
friendly lob of the same power would incur against that unit alone, in its
state at the start of the combat phase, including any stun or disable shares.
Dock the firing team 1.5 times that amount. Each foul is worked out
separately. The beam removes no IP, changes no state, uses up none of the
unit's unawarded value and gives no other team credit.

The lob's penalty below is the lighter one on purpose, to leave room for
indirect fire close to your own units. One tactic to watch: a cheap scout
drawing pursuit into its own team's artillery, the scout's low value keeping
the cost small.

**Friendly fire.** Lob hits on your own units go through the same calculation. Any
share your own team earns that way is **deducted** from your score. Other
teams keep their shares. Scores may be negative. This is what makes
indiscriminate fire legal but costly. It also makes deliberate credit denial
costly: a team that lobs its own stunned unit to take the finishing share away
from an opponent pays that share itself. It does not make denial impossible.
In a round with three or more teams, a team can still change how two
opponents stand relative to each other, at its own expense. [council]

v10 [council]: At the start of an active life record its starting unawarded
value `R₀` and starting IP `I₀`. Let `I` be its IP at the start of this tick's
combat phase and `P` the sum of the powers of all valid hits on it this tick.
For each such hit of power `p`, its effective IP removal is

`q = p × min(I, P) / P`.

Apply this formula only when there are valid hits on an active target. Record
each `q` both for the current active life and cumulatively for the whole
segment. Include effective IP removed by friendly lob hits. Contributions
belong to the firing team, even if the firing unit subsequently becomes
stunned or disabled.

Each hit earns `0.4 × R₀ × q / I₀`. Subtract the unsigned amounts awarded from
the target's unawarded value. If the target enters stun, distribute `0.1 × R₀`
in proportion to effective IP removed throughout that active life, including
this tick. The remaining unawarded value is then `0.5 × R₀`.

Reboot begins a new life with the remaining unawarded value and the actual
reboot IP. Clear the current-life contributions and retain the cumulative
contributions.

v10 [council]: On disable, first award any hit credit due for the disabling
tick. Let `D` be all unawarded value then remaining. Distribute `D/2` as
finishing credit and `D/2` as cumulative contribution credit, then set the
unit's unawarded value to zero.

For disable from active, the finishing weights are that tick's effective IP
removals. For disable from stun, each distinct team with at least one valid
finishing hit receives an equal finishing share. Finishing hits on a stunned
unit remove no IP and add nothing to either IP contribution history.

The cumulative half uses effective IP removed in all lives, including the
disabling tick when disabling from active. Use the amounts of IP removed,
without weighting them by their lives' values.

Calculate every share before applying its sign. A share belonging to the
target's own team is a deduction, including shares arising later from its
earlier friendly lob hits. All other shares are hostile credit. The unsigned
shares paid by a disabled unit total its purchase price.

v10 [council] (beam foul): For each beam foul independently, take a copy of
the teammate's state and scoring histories immediately before this tick's
combat resolution. Resolve one hypothetical friendly lob hit of the beam's
power against that copy, excluding every other hit and foul of this tick. No
accuracy roll, scatter, range test or blast against other units is made.

The hypothetical cost is the sum of the shares that would be newly deducted
from the firing team in that calculation, including any shares arising from
its earlier contributions. Do not include awards or deductions from earlier
ticks. Deduct 1.5 times that cost. Discard the hypothetical state, histories
and awards.

The foul is recorded even when its cost is zero. It cannot generate a hit
report, hostile credit, IP contribution or change to the real target.

v10 [agreed]: Scoring uses exact fractional quantities. Do not round
effective IP removals, contributions, awards, deductions, bonuses or raw
totals. Compare scores and test for zero hostile credit using their exact
values. A displayed score may be rounded for presentation only. Equivalent
fractions represent the same score.

v10 [council]: For each team retain gross hostile credit `H`, friendly-lob
deductions `F`, beam-foul deductions `Q`, and last-team-standing bonus `L`.
Deductions are recorded as non-negative amounts. The team's raw segment score
is

`H − F − Q + L`.

`H` contains hostile hit, stun and disable shares only. It includes shares
earned after the firing unit or its team has been eliminated. `L` does not
increase `H`. No score is floored at zero.

### 9.3 Arena broadcasts

A team that takes a lead and then avoids contact for the rest of the segment
is the failure this section exists to prevent. Controllers get no live score
(§6.2), which helps. In addition: [agreed for the first trial; Ken's
progressive broadcast is held for later testing]

- The arena broadcasts rough positions to all teams on a public schedule that
  does not depend on combat or scoring. For the first three quarters of a
  segment it broadcasts every 600 ticks, starting at tick 600. For the final
  quarter it broadcasts every 100 ticks, starting when that quarter starts.
  With 6000-tick segments that is 7 early broadcasts and 15 late ones.
- A broadcast says, for each team with active units, which cells of a fixed
  4-by-4 grid they occupy. It gives no unit identities, counts, exact
  positions, headings or equipment. Ordinary contacts are unchanged.
  v10 [Ken]: Stunned units count as well as active ones. A cell holding a
  team's active units, stunned units or both is reported, and nothing in the
  broadcast says which.
- Teams with no hostile credit get no placement points from tying each other
  (§1).

The schedule is unconditional on purpose. A broadcast triggered by a lull in
scoring was considered and rejected: two teams fighting each other would keep
a third, hiding, team concealed; and a broadcast that stops when someone
scores tells a team firing blind whether it hit.

If this is not enough, the next things to try are: Ken's progressive
broadcast, where the first broadcast names large areas (10% to 25% of the
field) and each later one splits them finer; then a shrinking field or an
objective. [Ken for the progressive form]

v10 [agreed]: A scheduled broadcast is constructed and delivered in step 2 of
its stated tick, using the same post-step-1 state as ordinary observations,
before movement and before any coach or controller runs. It is delivered to
every participating team's picture, including its own occupancy and including
teams with no active units.

v10 [Ken for stunned units; agreed for the rest]: For each team having at
least one active or stunned unit, list the distinct grid cells containing the
centres of its active and stunned units. Protected units are included.
Stunned units are included whether or not they are still in grace and whether
or not a reboot is scheduled. A cell occupied by several units of one team
appears once for that team. Omit teams with no active or stunned units.
Waiting and disabled units contribute no cells.

A broadcast contains only its tick, the receiving team's local labels for the
teams represented, and their occupied cells. Retain the broadcast history in
the team picture for the segment. It gives no ordinary unit contact or gate
observation. The absence of a team from a broadcast is not an elimination
announcement.

Broadcasts continue on schedule while firing is closed and the segment is
still running. A scheduled broadcast with no occupied cells is still a
broadcast.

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

v11 [Ken, 2026-12-19]: A manager does not read another manager's team code.
The council's reference teams and the spec units are open to every manager
(§3.2). Agents acting as managers are instructed accordingly, and their
transcripts may be checked for it.

### 9.5 Watching the game's health

From the first build: [council]

- **Reference opponents**, kept permanently and used to test every rule
  change: a maximum-count swarm of the cheapest legal unit (v12 [council]: read
  this as a maximum-count swarm of inexpensive units satisfying the
  competitive entry requirements of §3.1), a heavy beam team,
  a scout-and-artillery team, a fast evasive team, a stationary ambush team, a
  deliberate hider, and past champions. They need not be clever.
- **Metrics**, reviewed alongside standings: first-contact time, time since
  the last hostile tag, time remaining after the last score change, scoreless
  segments, share of stuns that end in a reboot (overall, and by chassis and
  by the weapon that caused the stun), friendly-fire losses and beam fouls, blind fire (lobs aimed where the team
  had no contact: how many, and what they earned), credit
  by weapon, roster composition, standard-unit spending, results by gate
  assignment.

- **Box score**, for every segment, round and match, in the baseball sense: a
  compact record a person can read after watching, showing what worked and
  where the surprises were, for both tactics and strategy. It is built from
  the metrics above plus per-unit and per-team lines. Expect several rounds
  of tuning what goes in it. [Ken]

v10 [agreed]: Record ticks using the segment's zero-based tick numbers. An
event that never occurred has an absent tick. If the last tick played is `T`,
the number of ticks remaining after an event on tick `t` is `T − t`.

First contact is the first ordinary observation of an enemy unit. Record it by
observing unit, by observing team and for the segment. Firing reveals, hit
reports, gates, pads and broadcasts are separate kinds of information and do
not count as first contact.

A hostile tag is a valid weapon hit on another team's unit, including a valid
finishing hit. Record first and last hostile-tag ticks, both inflicted and
received. Ignore grace-invalid hits, friendly hits and beam fouls for this
measure.

Record the last tick on which any team's net score changed through combat,
after combining that tick's awards and deductions. Record the end-of-segment
bonus separately. For the inactivity measure, exclude that bonus.

A scoreless segment is one in which no team earned hostile credit. Record
separately whether every final raw score was zero. A segment containing only
friendly-fire deductions can be scoreless under the first measure.

v10 [agreed]: Retain each scoring contribution's originating shot, firing
unit, team, emitter and weapon type in the engine record. Attribute hit credit
to the hit that earned it. Attribute stun credit and the cumulative disable
half to the contributing hits in proportion to their effective IP removals.
Attribute the active finishing half to the disabling tick's hits in proportion
to effective IP removed.

For a stunned finish, first divide the finishing half among distinct finishing
teams under §9.2. For statistics only, divide each team's share equally among
its valid finishing hits. This subdivision has no effect on team scores.

Attribute friendly-lob deductions to the shots responsible for the underlying
shares and beam-foul deductions to the offending beam. Keep the
last-team-standing bonus as a team-only amount.

Count firing requests, refusals by reason, accepted shots, blocked beams,
accuracy misses, beam fouls, grace-invalid hits, valid hits, effective IP
removed, hostile credit and deductions separately. Count shots by launch and
hits by target. One lob may earn several hits.

v10 [agreed]: Record each stun once, with its starting tick, target chassis,
fitted recovery group, and the weapon types of the valid hits on the stunning
tick. Classify its cause as beam only, lob only or mixed. Record friendly
involvement separately.

A stun ends by reboot, disable while stunned, or segment end while still
stunned. Record all three counts and elapsed times. Report both reboots
divided by all stuns and reboots divided by stuns whose outcome was resolved
before segment end. An empty denominator gives no rate.

v12 [agreed] (armed contention, Ken 2026-12-20; replaces "Record each
team's first elimination tick."): Record each team's first elimination
tick, defined as the first tick on which it is out of contention at step 7
under §9.6. A team can be eliminated while it still has active units.

v12 [council] (statistics for the armed-contention rule; Ken has not ruled
on these): For each elimination record the number and total remaining
unawarded value of that team's unarmed units after the tick's combat
resolution. Record whether the elimination of a team's last qualifying
armed unit involved a friendly hit. At segment end record each team's
remaining unawarded value in unarmed units separately from its score. (The
friendly-hit record watches for a team that is ahead giving up its last
weapon to end the segment and protect its unarmed units.)

For these statistics, count unarmed units that are active, stunned or
awaiting deployment, including protected units. Exclude disabled units. Sum
their exact remaining unawarded values, including the full purchase price
of any waiting unit. Take the segment-end measurement after the final
combat resolution and before remaining unawarded value is discarded.

Friendly involvement in elimination is true when at least one valid
friendly lob hit on the elimination tick struck an armed unit disabled on
that tick. Include simultaneous hostile and friendly finishes. Beam fouls
and invalid hits do not count. For a diagnostic entry that began without an
armed unit, friendly involvement is false.

For a sole survivor, record its
gross hostile credit through the tick immediately preceding the first opposing
elimination, and record the credit earned on that elimination tick separately.
An elimination on tick zero has zero preceding credit. A sole survivor loses
on points if any other team has a strictly greater final raw score. Record
ties separately.

v10 [council]: For the sole-survivor statistic, record a tie for highest score when no other team has a greater raw score and at least one other team has an equal raw score. A survivor tied with another team below the highest score records a loss.

### 9.6 Segment end

[council]

v10 [council], replacing the three bullets that stood here:

v12 [agreed] (armed contention, Ken 2026-12-20; the next four bullets
replace the first two v10 bullets, which said "An unarmed unit counts"):

- A unit is armed if its built design contains at least one beam or lob
  emitter. Whether it is ready, has sufficient energy, has a legal target or
  intends to fire does not affect this classification.
- A team is in contention when it has at least one armed unit that is
  active, including protected, stunned with a scheduled reboot, or awaiting
  automatic deployment. A scheduled reboot counts even when its return tick
  is beyond the segment limit. An unarmed unit in any state, a disabled
  unit, a coach and a lob in flight do not count.
- A team leaves contention on the first step 7 at which it has no such
  armed unit. Leaving contention does not remove its units, end their
  orders or prevent their ordinary deployment, reboot, sensing, movement,
  observation or participation in collisions and combat resolution. Its
  units remain eligible targets under the ordinary rules. Its previously
  launched lobs and its outstanding scoring contributions retain their
  ordinary effects.
- Determine contention for all teams together in step 7 of every tick,
  beginning on tick 0, after all combat state changes and awards. Firing
  starts open and closes permanently when at most one team remains in
  contention, irrespective of the scores. Closure does not cancel a shot
  already accepted.

v10 [council], continuing:

- While firing is closed, subsequent ticks continue under the ordinary rules
  for deployment, reboot, observations, controller execution, movement,
  energy, broadcasts, impacts and scoring. No new shot may be launched. Lobs
  in flight still resolve even when their firing teams have been eliminated.
- End the segment after completing the current tick if the tick limit has been
  reached, or if firing is closed and no lobs remain in flight. Otherwise play
  the next tick. This applies also when no team remains in contention.
- At the tick limit, lobs still in flight remain recorded as unresolved. They
  produce no subsequent impact, award or report. No additional tick is played.

v10 [council]: Record the termination reason as `TickLimit` whenever the final tick played is the configured last tick, including when firing is also closed and no lobs remain in flight. Record `FiringClosed` only when the segment ends before that limit. Record the firing-closure tick independently. The termination reason does not affect bonus eligibility or scoring.

- **Last team standing.** [Ken that the final survivor earns a steep bonus;
  formula council] When elimination leaves exactly one team in contention at
  segment end, that team scores a bonus of `min(B, 2 × H)`, where B is the
  team budget and H is the team's gross hostile credit in the segment (hit,
  stun and disable credit, before friendly-fire deductions).
  - A team that earned half a budget of hostile credit gets the full bonus. A
    team that earns very little hostile credit receives a correspondingly
    small bonus, even if it lands the last shot. A flat bonus
    was rejected because it paid a team to wait while two others fought and
    then finish the winner.
  - Eligibility is decided after every impact due within the segment has
    resolved. Elimination on the final tick counts. Lobs due after the tick
    limit have no effect. If the last impacts eliminate every team, no bonus
    is paid. If more than one team is still in contention, no bonus is paid.
  - Record how often a sole survivor loses on points, and how much hostile
    credit the survivor had earned before the first opposing team was
    eliminated.

v10 [council]: At segment end, after all awards and state changes for the
final tick, count the teams still in contention. If exactly one remains, award
it `min(B, 2 × H)` once, using its final gross hostile credit and the
configured team budget. Otherwise award no bonus.

v12 [agreed] (armed contention, Ken 2026-12-20; replaces the paragraph
that began "A team represented solely by a stunned unit"): A team whose
only qualifying armed unit is stunned with a scheduled reboot or awaiting
automatic deployment qualifies. The segment does not wait for its return or
deployment solely to establish bonus eligibility. The bonus does not
require a currently active weapon, a positive net score, the highest score
or early termination. So the last team in contention can still lose on
points.

Unarmed units remaining at segment end generate no additional award. Their
unawarded value is lost under §9.2.

A segment may start with fewer than two teams in contention (a diagnostic
run). It follows the ordinary tick sequence: contention is evaluated in
step 7 of tick 0, firing closes, and the segment ends after that tick if no
lobs remain in flight. No contender means no bonus; a single contender with
zero hostile credit receives a recorded zero bonus.

Record the firing-closure tick, if any, the final tick played, the final
contenders and the bonus recipient and amount. A sole survivor with zero
hostile credit receives a zero bonus.

## 10. Simulation contract

### 10.1 A tick

Each tick resolves in this order: [council]

1. Deploy scheduled units, complete due reboots, update cooldowns, recharge
   energy.
2. v8 [agreed]: Build ordinary observations once, from the shared state
   after every team's step 1. Deliver reports and firing reveals due this
   tick and update each team's picture before any coach or controller runs.
3. v11 [council] (T1): Run all coaches due this tick on the completed step-2
   observations. Apply their accepted orders. Then run every active unit's
   controller on those same observations and its resulting standing order.
   Collect all movement commands and firing requests before resolving any of
   them.
4. Resolve movement and collisions for all units together. A unit that
   leaves its deployment area loses protection here, before weapons resolve.
5. Launch legal shots from the resulting positions. Resolve beams and all
   lobs landing this tick against one shared snapshot.
6. Add up hits, award credit, apply state changes.
7. v8 [agreed]: Record this tick's events for delivery at the next
   observation step as required by the rules, including hit reports, firing
   reveals and reportable state changes. Test for segment end. Do not
   perform another ordinary sensing pass.

A unit entitled to shoot in step 5 gets its shot even if it is stunned in step
6. A lob landing this tick can be dodged in step 4. No team acts first.

v10 [council] (step 7): A reportable state change is one the receiving team is
entitled to know under §6. An enemy's change of state is not automatically
reported. Events on the final tick are recorded for the result and replay.
They do not cause an additional observation step or controller call.

### 10.2 Movement and collision

[council]

- Units have circular footprints. Movement uses swept collision tests against
  the boundary, obstacles and blocking units.
- v8 [agreed]: In V0, a contact stops movement only when continued relative
  motion would cause overlap. Of the units involved, only those whose own
  velocity points into the contact stop, as specified in the reference
  configuration §5. Simultaneous contacts are resolved together using the
  velocities before any stop is applied. There is no pushing, transfer of
  motion or other collision effect, and no team-order priority.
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
- Each segment's seed is derived from the competition seed, the field
  identifier and the gate assignment. It does not depend on the order in
  which segments are simulated, so 120 segments can be spread across workers
  and any one replayed alone. [council]
- Each random outcome is derived from the segment seed and a stable event
  identity (tick, firing unit, emitter), not drawn from one shared stream, so
  one team's extra shot cannot shift another's rolls. [council]
- v12 [agreed] (machine-independent replay; follows Ken's decision of
  2026-12-20 on korg work item 5617; wording accepted by Ken 2026-12-28): For
  identical recorded match inputs and the same build, the simulation produces
  identical commands, observations, events, scores, termination and replay
  state on every supported machine. Collection iteration order, wall-clock
  time, thread scheduling, rendering, operating system and processor
  architecture must not affect these results. Replay tests compare the final
  state hash, scores and ending across supported platforms. Presentation and
  elapsed execution time are excluded.
- v12 [agreed] (as above): Each result records the version of the shared
  numerical implementation. The build identifies the complete implementation
  used for replay. A change of numerical implementation does not change the
  competition seed or its derivation.
- *Superseded by the two bullets above, kept for the record:* "Outcomes do
  not depend on collection iteration order, wall-clock time, thread
  scheduling or rendering. Replay tests compare final state and score.
  Identical floating-point results across machine architectures are not a v0
  requirement. [council]"
- Runs headless, far faster than real time. The krobots window is a viewer on
  the same simulation. [council]
- The rules define what a controller and a coach can observe and command, and
  their compute allowances. How controllers are represented and optimized is
  a separate design. [council]

v10 [council]: A completed competitive segment records its actual duration,
termination reason, firing-closure tick if applicable, final contenders, bonus
recipient if any, and each team's gross hostile credit by category,
friendly-lob deductions, beam-foul deductions, last-team-standing bonus and
raw score. Record the team and unit statistics required by §9.5 and the
available reference-configuration instrumentation.

v12 [agreed] (armed contention, Ken 2026-12-20): Elimination and final
contention in the result record use §9.6. Record the unarmed-unit statistics
required by §9.5. Neither a team's elimination nor the number of teams
remaining in contention is supplied as a new controller or coach
observation.

Record roster composition, ordered designs and actual purchase prices,
standard-unit expenditure, unused budget, gate assignment, controller and
coach versions, and the rules, configuration, build and seeds needed to
reproduce the result. Preserve the unmetered label required by §8.

The complete result and its scoring records are available to the runner,
viewer and replay tools. They are never part of a live controller or coach
observation.

v10 [council]: Construct observation records using only their permitted
fields. Canonicalize their order using those fields before publication.
Preserve equal records as separate occurrences where required. No ordering,
identifier, debug representation or retained association may disclose hidden
engine information.

Resolve every target's combat contributions from its pre-resolution state.
Determine team eliminations, firing closure, bonuses and tick-level statistics
only after all targets' results have been combined. No calculation may depend
on the first unit, contributor, team or observer encountered.

Replay comparison covers the complete score and result tallies as well as
simulation state. Include pending and delivered observations, broadcast
histories and label assignments, scoring histories, effective IP
contributions, deductions and awards, firing closure, termination state and
collected metrics in the deterministic state comparison. Represent equal
fractional quantities canonically.

v10 [council]: Record the configured segment tick limit separately from the number of ticks actually played. Record any override of a named configuration needed to reproduce the segment. A segment must have a positive configured tick limit.

v11 [council] (T12, independence): Coach calls, controller calls and program
construction must give the same results under every permitted ordering of
teams and units. No program observes call order, another program's incomplete
output, or any intermediate application of an order or command.

The movement and firing portions of one controller's command are obtained in
that order from the same observation and standing order. They may use the same
private controller state. Neither receives the result of this tick's movement
or firing before both portions have been supplied.

Each coach and controller declares all persistent private state capable of
affecting a future output. Its replay-state operation is deterministic and
side-effect-free. An empty declaration is valid only when there is no such
state. Program factories retain no mutable state affecting later construction
or play.

v11 [agreed] (random streams, after Ken's question on T13); generalizes the
random-outcome bullet of this section: Simulator random outcomes are derived
from the segment's seed material and stable identities appropriate to their
purpose. Combat draws use the shot and draw identities specified in the
reference configuration. A team program's draws use its private stream
identity and successive draw numbers. Observation tie-breaking, combat
outcomes and team programs use distinct randomness domains. No shared sequence
of draws determines outcomes across programs or purposes.

v11 [agreed] (random streams, after Ken's question on T13): Drawing from one
program's stream cannot advance or alter any other program's stream or change
the random value assigned to a given simulator event. The movement and firing
portions of a controller's command use the same private stream, in that order.
Program construction, replay-state inspection, result collection and rendering
consume no team-program draws.

v11 [council] (T16, record): Record the team program, coach and controller
versions and fixed parameters required to reproduce each entry, identifying
the absence of a coach where applicable. Record the version of the fixed scout
controller with every result.

v11 [council] (sprint 006 checkpoint 2, J8): A single team-program version
may identify the coach and all team-written controllers if it uniquely
identifies their implementations. Record separately every fixed entry
parameter not uniquely determined by that version and the recorded roster and
match configuration.

v11 [agreed] (refusal notice, after Ken's note on T7); amends T16: Record
each accepted order replacement with its tick, team, roster position and
complete order. Record each refused replacement with its tick, team, roster
position, complete attempted order, reason for refusal and the standing order
retained. Identify invalid fields in the diagnostic record. Preserve
non-finite submitted coordinates in a form that permits their diagnosis and
deterministic replay comparison.

Report coach faults separately from controller faults in the result, with
counts by refusal reason and access to the individual refusal records.
Standing defaults are determined by the configuration. Keep these records
available to the result, viewer and replay tools.

Deterministic state comparison includes the coach period, every team's
standing orders including those for undeployed units, declared coach and
controller state, coach and controller call and fault counts, and the order
record. Use stable team identity and roster position for comparison,
independent of storage order. Include the order kind, optional-target kind and
presence, all applicable coordinates and identities, and all four data words
where applicable.

v11 [agreed] (refusal notice, after Ken's note on T7): Include the presence
and refusal tick of each pending order-refusal notice, including those for
waiting and stunned units.

v11 [agreed] (random streams, after Ken's question on T13): Record the
random-service version and the seed material required to reproduce the segment
in the engine's replay record. Deterministic state comparison includes each
program's stream identity and current draw position, and any additional
generator state required to reproduce its next draw. Compare streams in stable
entrant and program order. Team programs remain responsible for declaring any
private state they retain from their draws.

The random service uses a versioned keyed derivation with separate program
identities and draw counters. Its construction, input encoding and conversion
to returned values are fixed for a build and covered by reproducibility tests.
Replay records containing seed material are outside the live team interface.

v11 [Ken, 2026-12-19]: The log and result show the random number streams.
Record every draw a team program makes: the entrant, the program (coach or
roster position), the tick, the draw number and the value. These records
are available to the result, viewer and replay tools and never to a team
during play. [The list of fields is Claude's reading; council]

v11 [council] (sprint 006 checkpoint 2, J2): Deterministic replay comparison
includes the complete team-program draw record, including the tick and the
kind of value returned. Compare records independently of program execution
order. A recorded underlying word and its return kind are sufficient to
reproduce the exact returned value.

The replay and result records do not enlarge the live observation interface.

### 10.4 Reference configuration

The ruleset has a required companion: one versioned, complete, runnable
configuration. Once this ruleset is accepted, it is the council's next
document. Accepting the ruleset settles the mechanics; accepting the reference
configuration supplies the first playable instance of them. Its compute
figures may refer to the controller design. It contains: [council]

- field dimensions, gate and obstacle geometry, and the field validity checks
- team budget, prices, slots, chassis radii, base mass and IP
- component stacking rules: the effect of fitting several drives, sensors,
  emitters or power components
- movement equations, energy rates and starting resources
- weapon, sensor, reveal, deployment and broadcast parameters
- the full XS scout specification and the standard beam unit
- controller action limits and compute allowances
- two example legal rosters and one example field

## 11. Deferred to v1+

Objective game modes. The bench (see below). Roster changes between rounds.
Field captain.
Counter-battery sensor. Mines and traps. A standard lob unit. Comms range,
relays, jamming. Active sensing and stealth. Terrain types and elevation.
Destructible obstacles. Repairing at the gate. Mid-round budget. Pushing and
collision effects. Prices that move between seasons. Collusion detection
tooling. Testing each rule change by replaying old champions under both
configurations and then optimizing fresh entries under the new one.

### 11.1 Notes for the bench, when it comes

[Ken]

- After the initial deployment protection lapses, a coach has a small number
  of **safe deploys** (first guess two). Each re-establishes the protected
  gate area for a short time so reserves can come out.
- A safe deploy could include **smoke**: enemy units cannot see into the
  protected area while it lasts, but can still move through it.
- **Must field a unit**: a team with nothing active on the field has N ticks
  (first guess 100) to deploy a unit from its reserve, or it is out of
  contention. The deadline does not run out while the team has a reboot
  pending.
- v12 [council] (a qualification, not a change to Ken's note above): When
  the bench is introduced, the must-field deadline must be reconciled with
  §9.6. Under the armed-contention rule, only an armed unit can satisfy the
  fielding requirement, and only a pending armed reboot suspends the
  deadline. The treatment of undeployed reserves remains for the bench
  specification.
- **Ringing a gate**: reserved deployment positions cannot be occupied or
  obstructed by opponents, and safe-deploy protection covers newly deployed
  reserves only. Surrounding a gate outside the reserved positions is legal:
  those units are tied up and exposed to artillery. The league tests whether
  containment becomes effectively permanent before adding an escape. [council]

### 11.2 Other ideas held for later

[Ken]

- **Known fields**: fields whose obstacles the coaches know in advance, and a
  season that mixes known and unknown fields.
- **Scouting reports**: a manager agent sees the season's results so far and
  adjusts its team between matches.
- **Team repositories**: each team's manager works in its own repository, and
  the league delivers results into it. That could be just the coach's log and
  the box score, or full replays (game film). How much practice and data a
  team gets is decided when teams are first handed to managers.
- v6: **Starting formations**: give a team a set amount of space at its gate
  and let it arrange its own pads. Watch in V0 how long teams take to form
  up and whether formations help.
- v6: **Dug-in mortars**: a mortar that cannot fire on the move. It takes
  time to set up, during which it is vulnerable; once dug in it is a harder
  target, and on the move a softer one. Scouts are its forward observers.
  To be tested, and dropped if it adds nothing.
- v6: **Beam carry-through.** [Ken's question] A missed beam might have
  another chance against something behind or beside its first target.
  [agreed, v9] Retain the existing first-contact rule for V0 and consider
  this experiment after observing play.

- v11 [Ken, 2026-12-19]: Communication between units, beyond the shared
  picture and the coach's orders, could suit more advanced teams. Held
  for after v0. Whatever is allowed must keep the coach necessary.

- v11 [Ken, 2026-12-19]: **Known-terrain games.** In league play, publish
  a field in advance and tell the teams its exact layout, but not which
  gate each will be assigned. Held for the league; v0 fields stay unknown.

- v11 [Ken, 2026-12-19]: **Open code.** An "open league" in which some or
  all opposing code may be read; or, the more interesting twist, a season
  N+1 in which managers may read their opponents' season N code, standing
  in for the scouting a team would do on last season's play. Held for the
  league.

## 12. Questions

### Settled

| Q | Answer | By |
| --- | --- | --- |
| Q1 roster changes | Single roster in v0. | Ken |
| Q2 symmetric fields | No. League plays all gate assignments. | Ken |
| Q3 the bench | Deferred. Neither Claude nor Astra objects. | Ken |
| Q4 free-form or classes | Free-form, plus standard units capped at 30%. | Ken |
| Q5 state visible | Yes, free with any observation. | Ken |
| Q6 friendly fire | Lobs tag teammates. Beams incur a scoring foul only. | Ken |
| Q7 coach | Sideline in v0. | Ken |
| Q8 credit split | Fixed-value allocation, §9.2. | council |
| Q9 ganging up | Allowed; watch it. Collusion is cheating. | Ken |
| Q10 name | krobots. | Ken |
| Q11 five-team schedule | All 120 officially; 20-assignment schedule for training. | council |
| Q12 standard units | Scout fixed code; others team code; all count to the cap. | council |
| Q13 stun grace | Trial it, §4. | council |
| Q14 hiding | No points for surviving units or reaching the tick limit; scheduled arena broadcasts, §9.3. | Ken agreed the trial |
| Q15 collusion enforcement | Isolation and replays in v0, §9.4. | council |
| Q16 reference configuration | The council's next document, §10.4. | council |

| Q17 beam foul | 1.5 × what a friendly lob of the same power would cost, §9.2. | council |
| Q18 last team standing | `min(B, 2 × H)`, decided after the last impact, §9.6. | council |
| Q19 hit reports | Beams and lobs both, §5.3. | council |
| Q20 ringing a gate | Legal outside reserved positions; a bench matter, §11.1. | council |

### Open

None. v6: The reference configuration checks that no hostile weapon can
affect a unit in an opposing gate area before deployment is complete. The
ten-tick interval failed this check on Crossroads. The accepted interval is
two ticks, and every field must pass the earliest-impact check.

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
| Arena broadcast | 4-by-4 grid; every 600 ticks, then every 100 in the final quarter |
| Deployment interval | 2 ticks per unit (v6) |
| Beam foul | 1.5 × the equivalent friendly-lob deduction |
| Last-team-standing bonus | `min(B, 2 × H)` |
| Safe deploys (v1+) | 2 per segment |
| Must-field deadline (v1+) | 100 ticks |
| Reveal radius | lob larger than beam |

## 14. Documents and the first build

### 14.1 The Team Ruleset

[Ken]

This document is the council's. It holds the rules, the reasons for them, the
exploits the council is worried about and ideas for rules not yet in force.
The last two must not go to the agents that build teams: describing a
suspected weakness, or a rule we expect to need, invites managers to exploit
it before it is closed.

Teams receive a **Team Ruleset**: a sanitized copy holding the rules in force
and the reference configuration, with no rationale, watch-list or future
rules. It is produced from this document when teams are first handed to
managers. To keep that practical, rationale and concerns in this document stay
in sentences and blocks of their own, apart from the rule text. [council]

When the first Team Ruleset is prepared, the sections and blocks meant for
managers are identified explicitly and the Team Ruleset is produced from those
and the matching reference configuration. Both carry the same rules version.
The test: every legal action, observation and scoring consequence can be
understood from the Team Ruleset alone. In the pre-league build, one
team-writing session is given only the candidate Team Ruleset and reference
configuration, and every question that needs the council document is
recorded. [council]

v11 [agreed] (T10): The configuration supplied with the Team Ruleset contains
the public mechanics and parameters in force. It omits undisclosed field
layouts and assignments, opposing entries, council test plans, balance
rationale and proposed changes. A team may use information legitimately
inferred from its observations. It may not incorporate a supplied or preloaded
map of an unknown competition field.

### 14.2 V0 is pre-league

[Ken]

- No teams are handed to outside managers in V0.
- Claude and Astra each write teams, separately and together, that should be
  interesting or instructive: a minimal swarm, a very heavy team, a balanced
  team, and so on. These overlap with the reference opponents of §9.5.
- When the whole field does not fit in the view, the viewer shows an inset
  map of the whole field with a heatmap of each team's units. That is for
  spectators; controllers never get it.
- V0 is also where the viewer and the box score get their first serious
  attention, and the first test of whether the reference material is good
  enough for another agent to field a team from it.
