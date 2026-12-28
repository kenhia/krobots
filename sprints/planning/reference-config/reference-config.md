# krobots reference configuration — ref-12

Status: ref-12, 2026-12-20, is ref-11 plus one change Ken proposed after
reading the council text added during sprints 007 and 008
([../ruleset/notes/ken-on-sprint-007-008-council-text.md](../ruleset/notes/ken-on-sprint-007-008-council-text.md),
on clarification 4), concurred by Claude and Astra, whose text this is
([../ruleset/reviews/ken-1220b-astra.md](../ruleset/reviews/ken-1220b-astra.md),
section B): with keep-away enabled, the XS spec scout does not avoid active
XS contacts, that is enemy scouts (§8.1, the enabled *Fixed behaviour*
bullet and T18's enabled paragraph, each marked "ref-12 [Ken]": Ken
confirmed it as released behaviour the same day, "Confirm scout-2"). The
exclusion is to be reviewed before another XS design is admitted or custom
XS designs are permitted. No number changes. The scout controller that
implements it is `scout-2`. ref-11 is frozen as
`drafts/reference-config-v11.md`. The ruleset side stays draft v12. **The
simulator implements draft v12 and ref-12** (`RULES_VERSION` `draft-12`,
`CONFIG_VERSION` `ref-12`, scout controller `scout-2`; sprint 009).

Added 2026-12-28 with sprint 010, still ref-12: a manager's duty of portable
arithmetic (§6, after *Isolation*, marked "ref-12 [agreed]"), which goes with
machine-independent replay in ruleset §10.3. The text is Astra's
([../ruleset/reviews/s010-cp1-astra.md](../ruleset/reviews/s010-cp1-astra.md),
section 7); Ken accepted the wording on 2026-12-28
([../ruleset/notes/ken-on-sprint-009-011-council-text.md](../ruleset/notes/ken-on-sprint-009-011-council-text.md)).
No number changes.

ref-11, as it stood:

Status: ref-11, 2026-12-20, is ref-10 plus three rulings Ken made after
reading the scout controller specification
([../ruleset/notes/ken-on-scout-spec.md](../ruleset/notes/ken-on-scout-spec.md),
verbatim; the council's text is in
[../scout-controller/reviews/ken-notes-1-astra.md](../scout-controller/reviews/ken-notes-1-astra.md)).
Keep-away becomes a setting on the scout's `GoTo` order (§6, §8.1), only an
armed unit keeps its team in contention (§2.1; ruleset §9.6), and a
competitive entry needs at least one armed unit (§9.5; ruleset §3.1). Each
of those three decisions is marked "ref-11 [agreed]". No number changes. One
stale bullet in §8.1 is replaced, marked [council]. ref-10 is frozen as `drafts/reference-config-v10.md`. The
ruleset side is draft v12. **The simulator implements draft v12 and
ref-11** (`RULES_VERSION` `draft-12`, `CONFIG_VERSION` `ref-11`), armed
contention included (sprint 008).

Ref-10, as it stood:

Status: ref-10 is ref-9 plus the text Astra and Claude agreed before the
coach and orders build ([reviews/coach-orders-pre-astra.md](reviews/coach-orders-pre-astra.md),
T1 to T20), mostly in §6, with helpers in §1 and §2, the scout in §8.1 and
instrumentation in §9.5 and §9.6. Each addition is marked "ref-10 [council]"
with its T number. Ken's rulings on the coach and orders text are recorded in `ken-on-coach-orders-text.md`. Sprint 006 implements draft v11 and ref-10, with the fixed XS spec scout controller deferred to sprint 007. Nothing is deleted and no
number changes. Where a ref-10 passage restates an older bullet of §6 more
exactly (the default order), the older bullet is left in place and the
ref-10 passage governs the build. ref-9 is frozen as
`drafts/reference-config-v9.md`. The ruleset side is draft v11.

ref-9, markers updated 2026-12-19 after Ken reviewed the council text
added for the combat build and for sprint 003
([../ruleset/notes/ken-on-combat-council-text.md](../ruleset/notes/ken-on-combat-council-text.md)).
The passages he accepted now read "ref-8 [agreed]" and "ref-9 [agreed]"; he
added that a gate is a vector (§9). Still "ref-9 [council]": the
firing-closed refusal and the reveal-radius tolerance (§4.9) and the
stale-contact flag (§9.6). No number changed. The simulator follows ref-9 as
of sprint 003.

As first written, ref-9 was ref-8 plus the text Astra and Claude agreed before sprint
003 (broadcast schedule and grid in §2, the firing-closed refusal and the
reveal-radius tolerance in §4.9, scoring and pricing in §7, instrumentation
in §9.6). Each addition is marked "ref-9 [council]"; Ken has not ruled on
them, and no number changes
([reviews/sprint-003-pre-astra.md](reviews/sprint-003-pre-astra.md)). ref-8
is frozen as `drafts/reference-config-v8.md`. The ruleset side is draft v10.

ref-8 was ref-7 after Ken reviewed every rule change sprint 001 made
([../ruleset/notes/ken-on-sprint-001-rulings.md](../ruleset/notes/ken-on-sprint-001-rulings.md),
verbatim). He accepted all of them, so the passages that were marked
[council] from ref-5, ref-6 and ref-7 are now [agreed], along with C7 and C8
(§11). He added two things, each marked "ref-8": reachability is checked for
a disc 10% larger than the largest chassis (§9.1), and a starting survey
(§2.2, one new match parameter). ref-7 is frozen as
`drafts/reference-config-v7.md`. As of sprint 002, the simulator follows draft
v9 and ref-8 for the simulation core, sensing, unit life cycle and weapons.
Firing reveals, hit reports, scoring, arena broadcasts and segment end are
scheduled for sprint 003. Coaches, orders and the spec scout's fixed
controller follow later. Astra reviewed this text; its
corrections are in ([reviews/ken-rulings-astra.md](reviews/ken-rulings-astra.md)).

Before the combat build Astra also settled three things a builder would have
had to guess: how a beam meets what it meets (§4.5), and firing requests and
random draws (§4.9). Each is marked "ref-8 [council]"; Ken has not ruled on
them ([reviews/ken-rulings-confirm-astra.md](reviews/ken-rulings-confirm-astra.md)).

ref-7 was ref-6 plus the [council] rulings from sprint 001
checkpoint 3: S1 tangential sight (§4.4), S2 when a pad is recorded open
(§2.1), T4 controller isolation and M6 invalid commands (§6), and one
well-formedness sentence on overlapping obstacles (§9.1). Each is marked
"ref-7 [council]"; none changes a number. The ruleset side of the same
checkpoint (S3, T1, T2, T3, §10.2) is ruleset draft v8. ref-6 was ref-5 plus
one [council] ruling from sprint 001 checkpoint 2 (O1): which units a
collision stops (§5). ref-5 was ref-4 plus
five [council] rulings from checkpoint 1 (A1 to A5): §9.1 field
well-formedness, validity checks 1 and 2, and V0 gate headings; the roster
minimum is in ruleset v7 §3.1. All six were agreed by Claude and Astra (§14),
and so were the checkpoint 3 rulings.

**ref-2 was accepted by Ken as the V0 configuration on 2026-12-18**
("Accept all as recommended"), together with the three points that went past
ruleset v5. He gave notes with it
([notes/ken-on-ref-2.md](notes/ken-on-ref-2.md), verbatim). Ref-3 took them in, Astra corrected it
([reviews/round-4-astra.md](reviews/round-4-astra.md)), and Astra answered
AGREED on this text, ref-4
([reviews/round-5-astra.md](reviews/round-5-astra.md)).

How to read the markers here:

- Unmarked text is **[agreed]**: written by Claude, agreed by Astra over three
  reviews ([reviews/](reviews/)), accepted by Ken.
- **[Ken]** is a decision from his notes.
- **[council]** is how Claude and Astra worked out one of his notes, or a
  recommendation of theirs he has not ruled on.

Earlier drafts are in [drafts/](drafts/).

This is the companion the ruleset requires
([ruleset §10.4](../ruleset/ruleset.md)): one complete, runnable set of
numbers and the definitions a simulator needs to use them. The ruleset says
how the game works; this says how big everything is. Rules version: draft-12.
Configuration version: ref-12.

None of these numbers is balanced. They are chosen so that the trade-offs
point the right way and a first build has something to run. Section 10 lists
what each number was meant to achieve, so testing can tell a wrong number
from a wrong idea.

## 1. Units of measure and conventions

| Quantity | Unit |
| --- | --- |
| Distance | metre (m) |
| Time | tick. The viewer plays 20 ticks a second at normal speed. |
| Speed | metres per tick |
| Angle | radian |
| Money | credit (cr), whole numbers only |

- The field origin is its top-left corner; x grows to the right and y grows
  downward.
- Heading 0 points along +x and angles grow anticlockwise as seen on screen.
  The forward vector for heading `θ` is `(cos θ, −sin θ)`.
- Every range, arc and radius boundary is inclusive: a target exactly at a
  sensor's range is in range.
- A 6000-tick segment is five minutes of viewing at normal speed.

ref-10 [council] (T11, headings): The heading from point A to a distinct point
B is `wrap_heading(atan2(−(By − Ay), Bx − Ax))`, in `[−π, π)`. Coincident
points have no direction. The heading helper returns no heading for that case.
The signed turn from heading a to heading b is `wrap_heading(b − a)`.

## 2. Match parameters

| Parameter | Value |
| --- | --- |
| Team budget | 1000 cr |
| Standard-unit cap | 300 cr (30%) |
| Max units per roster | 24 |
| Segment length | 6000 ticks |
| Coach period | every 20 ticks, first on tick 0 |
| Deployment interval | 2 ticks between units (unit `k`, counting from 0, deploys on tick `2k`; the last of 24 on tick 46) |
| Deployment protection | 60 ticks, or until the unit leaves its gate area, whichever is first |
| Reboot time | 150 ticks |
| Stun grace | 60 ticks (`ceil(0.4 × reboot time)`) |
| IP on reboot | `max(1, ceil(full IP ÷ 2))` |
| Hit / stun share of a life's value | 40% / 10% |
| Beam foul multiplier | 1.5 |
| Last-team-standing bonus | `min(1000, 2 × H)` |
| Arena broadcast | 4 × 4 grid; ticks 600, 1200 … 4200; then every 100 from tick 4500 |
| Starting survey radius | 200 m (§2.2) ref-8 |

ref-9 [agreed]: For a segment of `N` ticks, let `Q = ceil(3N/4)`. Broadcast
at positive multiples of 600 strictly before `Q`, then at `Q + 100k` for
integers `k ≥ 0`, while the tick is less than `N`. A segment that ends early
has no later broadcasts.

ref-9 [agreed]: The broadcast grid divides field width `W` and height `H`
into four equal columns and four equal rows. Number both from zero, increasing
rightward and downward. A centre `(x,y)` occupies

`column = min(3, floor(4x/W))`

`row = min(3, floor(4y/H))`.

An internal grid line belongs to the cell on its right or below it. The outer
right and bottom edges belong to the last column and row. Use the centre
alone, without footprint, rounding or geometric tolerance. Report cells in
row-major order.

ref-10 [council] (T11, cell bounds): For cell `(row, column)` the field bounds
are `column × W/4` to `(column + 1) × W/4` in x and `row × H/4` to `(row + 1)
× H/4` in y. Its centre is the midpoint of those bounds. Cell membership
follows the grid-line convention above.

ref-10 [council] (sprint 006 checkpoint 1, H5): For floating-point
evaluation, calculate each internal division once as the corresponding cell
boundary. A coordinate equal to that calculated boundary belongs to the cell
on its right or below it. Use the same boundaries for cell membership and cell
bounds, without a geometric tolerance.

### 2.1 Deployment

- A gate area holds 24 **pads** (§9.1). A roster's units take pads in the
  gate's pad order, in the deployment order the team set.
- A unit appears on its pad stationary, heading along the gate's inward
  direction, with full energy and every emitter ready.
- **Launch pads.** [Ken] Until its unit appears, each pad a roster is
  scheduled to use is a launch pad: a disc of radius 12 m closed by an opaque
  force field, with the unit waiting behind it. [council for the detail]
  - A closed launch pad blocks movement, vision and beams for every team,
    the owner included. It behaves as an obstacle for those purposes. It is
    excluded from the static obstacle list, obstacle discovery grid and
    obstacle-placement validity checks.
  - A unit that senses any point of a closed pad learns its centre, radius
    and that it is a closed launch pad. This is a temporary observation. The
    team picture retains the last observation and its tick. ref-7
    [agreed]: A previously observed launch pad is recorded as open on the
    first observation step in which it is no longer closed and a sensing
    unit can see any point of its former disc within a single sensor's range
    and arc. Until then, its last closed observation remains in the team
    picture.
  - A pad observation supplies no information about the waiting unit or its
    scheduled deployment tick. Its own team already knows both.
  - A waiting unit cannot act, observe, block independently of its pad or be
    tagged. A lob landing on a closed pad has no effect on the pad or waiting
    unit. Its blast still affects eligible units nearby under the ordinary
    rules.
  - The force field drops and its unit deploys together in step 1 of the
    deployment tick, before observations. The unit is then subject to
    ordinary deployment protection. There is no interval in which the field
    is down and the unit is visible but not yet deployed; Ken judged that
    not worth the code.
  - Pads a roster does not use are bare ground from the start.
  - The gap between two closed pads is 6 m, too narrow for anything but a
    scout. That does not trap anyone: units deploy front first, and from
    every pad the straight path along the inward heading clears every pad
    still closed by at least 6 m, even for an L chassis.
  - On Crossroads an enemy is at least 349 m from any closed pad at the last
    observation step before deployment finishes, beyond the longest sensor's
    260 m range. The current field validity check prevents enemy observation
    of closed pads on any valid V0 field. Friendly units can observe them
    after leaving protection. Enemy observation remains relevant to possible
    future deployment rules, including the bench.
- **Protection.** A unit deployed on tick `D` is protected until the start of
  tick `D + 60`, or until the movement step of the tick in which its centre
  leaves the gate rectangle, whichever is first. Protection is never
  regained.
- **Protection is a flag on an active unit,** not a state of its own. A
  protected unit counts as active for contention, orders and controller
  execution. It may move and submit firing requests. While protected it
  cannot sense, receive firing reveals, be tagged or fire. Firing
  eligibility is checked after movement, so a unit that leaves its gate area
  may fire on that tick.
- ref-11 [agreed] (armed contention, Ken 2026-12-20; this governs over
  "counts as active for contention" above): A protected unit counts as
  active for orders and controller execution. A protected armed unit also
  keeps its team in contention under ruleset §9.6. A protected unarmed unit
  does not.
- An ordinary observation reports active, stunned or disabled, and also
  reports whether an active unit is protected. Protected units block movement
  only, as in ruleset §2. The protected flag in an observation was accepted by Ken, 2026-12-18.

### 2.2 Starting survey

ref-8. [Ken] Every team receives a starting survey before tick 0, looking all
round from the centre of its starting positions out to a short distance. The
distance is a starting value to tune in testing.

[agreed] The survey may discover no obstacle blocks.

- The survey is one observation by a notional sensor at the gate area's
  centre with a 360° arc and a range of 200 m (the XS scout's sensor range,
  §8.1), so it reads as what a scout standing there would see. [agreed for
  200 m and for the gate area's centre as the origin]
- The survey discovers static obstacle blocks only, using the ordinary
  discovery and visibility rules in §4.4. Static obstacles occlude its
  sight lines. It ignores all units, launch pads and gate markings, both as
  observations and as occluders. [agreed for static obstacles only and for
  ignoring the team's own pads and waiting units, and for the rest]
- A discovered block supplies exactly the geometry an ordinary observation
  would reveal. No other block is supplied merely because it belongs to the
  same obstacle. [agreed]
- The survey is not a unit: it cannot be seen, tagged or blocked, and it
  happens once. Nothing is surveyed after tick 0. [agreed]
- The survey initializes the team's permanent obstacle discoveries before
  step 1 of tick 0. Its discoveries have observation tick 0. Allocate
  team-local obstacle identities using the same ordering and identity store
  as ordinary discovery. Later observations of the same obstacle retain its
  identity and add newly discovered blocks without duplicating existing
  ones. The survey does not repeat or count as an ordinary sensing pass
  under ruleset §10.1. [agreed]
- The simulator never manufactures a discovery or enlarges the radius to
  fill a picture. The result does not depend on the roster, on the other
  teams' gate assignments or on the order of the field's arrays. [agreed]
- Every team gets the same kind of survey whatever its roster, so a team
  with no long sensors still starts knowing its own doorstep. A protected
  unit cannot sense (§2.1), so without the survey a team's picture would be
  empty until its first unit left protection.
- On Crossroads at 200 m: gates 1 and 2 each learn three blocks of the
  nearer round obstacle (its nearest surface is 163.49 m away), and gate 3
  learns five blocks of the wall 100 m in front of it, the fifth by
  tangential sight along the wall's east edge. These are test values.

## 3. Chassis

| Chassis | Price | Radius | Mass | Base IP | Slots |
| --- | ---: | ---: | ---: | ---: | ---: |
| XS | spec scout only (§8.1) | 3 m | 30 complete | 1 | — |
| S | 20 | 5 m | 40 | 2 | 4 |
| M | 45 | 8 m | 90 | 4 | 7 |
| L | 80 | 12 m | 180 | 7 | 11 |

Every component takes slots. A custom unit must fit one drive and one power
component at least.

## 4. Components

### 4.1 Drive

| Drive | Price | Mass | Slots | Thrust |
| --- | ---: | ---: | ---: | ---: |
| D1 | 10 | 10 | 1 | 60 |
| D2 | 22 | 20 | 1 | 140 |
| D3 | 40 | 40 | 2 | 300 |

### 4.2 Armor

| Armor | Price | Mass | Slots | IP |
| --- | ---: | ---: | ---: | ---: |
| Plate | 12 | 15 | 1 | +2 |

### 4.3 Power

| Power | Price | Mass | Slots | Capacity | Recharge per tick |
| --- | ---: | ---: | ---: | ---: | ---: |
| P1 | 8 | 8 | 1 | 100 | 0.5 |
| P2 | 20 | 16 | 2 | 250 | 1.2 |
| P3 | 40 | 30 | 3 | 600 | 2.5 |

Units start a segment full. Energy never exceeds capacity.

### 4.4 Sensors

| Sensor | Price | Mass | Slots | Range | Arc |
| --- | ---: | ---: | ---: | ---: | ---: |
| Proximity (standard package) | free | 0 | 0 | 40 m | 360° |
| S1 | 10 | 6 | 1 | 160 m | 120° |
| S2 | 25 | 12 | 2 | 260 m | 120° |
| S3 mast | 45 | 20 | 3 | 220 m | 360° |

- A sensor is fixed to the hull. Its arc is centred on a mount bearing chosen
  when the unit is built: front, left, right or rear, which are heading
  offsets of `0`, `+π/2`, `−π/2` and `π`.
- **Each sensor is tested alone.** A unit is sensed if, for at least one
  sensor, the unit's centre is within that sensor's range, inside that
  sensor's arc, and in clear line of sight from the sensing unit's centre.
  A long sensor does not lend its range to a shorter sensor's arc.
- **Obstacles are discovered a piece at a time.** [Ken] Sensing one end of a
  long wall must not reveal the whole wall. [council for the detail]
  - Static obstacles are discovered a block at a time. A block is the
    positive-area intersection of one obstacle with one square of the 40 m
    discovery grid, anchored at the field origin. A block is discovered when
    a point on the original obstacle's exterior boundary belonging to that
    block passes a sensor's range and arc tests and is visible from the
    sensor. The open sight segment to that point must cross no
    vision-blocking footprint or obstacle, including any earlier part of the
    obstacle being discovered.
  - Discovery reveals the clipped geometry of that block permanently.
    Artificial edges introduced by the grid are not physical surfaces and
    cannot themselves trigger discovery. The grid has no effect on movement,
    beams or ordinary line of sight.
  - A visible exterior boundary point belonging to several positive-area
    blocks reveals all of them.
  - Discovered blocks belonging to the same obstacle share a stable,
    team-local obstacle identity. No observation supplies the parent
    obstacle's undiscovered extent, full geometry, global identifier or
    total block count.
  - Every static shape is cut this way, circles and triangles included. A
    team may infer the rest of a circle from an arc; it is not told.
  - 40 m is one proximity range and a quarter of S1 range. If it proves too
    generous, try 32 m.
- A **gate area** is a non-blocking ground marking. An enemy gate is
  discovered when any point of its rectangle satisfies a sensor's range, arc
  and visibility tests. Discovery permanently reveals its rectangle and
  owning team. It reveals no roster, deployment schedule, occupied pads or
  reservations beyond what the team's other observations establish. Accepted by Ken, 2026-12-18.
- **Visibility** tests ignore the observer's own footprint and, when
  observing a unit, the observed unit's footprint. Other vision-blocking
  footprints and obstacles occlude the sight line. Static obstacle discovery
  uses the exterior-boundary rule above.
- ref-7 [agreed]: A sight line is blocked when its open segment passes
  through the interior of a vision-blocking footprint or obstacle. Touching
  a boundary at a point, or running along it without entering the interior,
  does not block sight.

### 4.5 Beam emitters

| Beam | Price | Mass | Slots | Power | Range | Cooldown | Energy | Reveal radius |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| B1 | 15 | 8 | 1 | 1 | 150 m | 20 | 8 | 200 m |
| B2 | 35 | 20 | 2 | 2 | 220 m | 30 | 18 | 250 m |
| B3 | 65 | 40 | 3 | 3 | 300 m | 45 | 35 | 300 m |

A beam may be fired in any direction; there is no turret arc or turning time
in this configuration.

**Geometry.** A beam is a ray from the firing unit's centre along the
commanded direction, ignoring the firing unit's own footprint. It ends at the
first thing it meets within range: an obstacle, the field edge or a blocking
unit's footprint. `d` is the distance from the firing unit's centre to that
first point of contact, and the beam reaches a unit only if `d` is within
range. Ties at exactly the same distance: an obstacle or the field edge takes
precedence over a unit; between two footprints, the one whose centre is nearer
the firing unit's centre is met first; if that is also equal, the beam ends
without a hit or a foul. Otherwise the selected footprint alone decides the
accuracy roll or the friendly foul. Team and array order never decide it.

**Hit probability** against an enemy unit of radius `r`:

```text
vt = | target_velocity × beam_direction |      (2D cross product with the
                                                unit vector along the beam;
                                                the target's own speed across
                                                the beam, after this tick's
                                                movement; the shooter's
                                                motion does not count)
p  = 0.9 × (r ÷ 8) × (1 − 0.6 × d ÷ range) ÷ (1 + vt ÷ 2)
p is then held between 0.05 and 0.95
```

| Target at half range | Chance |
| --- | ---: |
| M chassis, standing still | 63% |
| L chassis, standing still | 94.5% |
| S chassis, standing still | 39.4% |
| S chassis, crossing at 3 m/tick | 15.8% |
| XS scout, crossing at 3.5 m/tick | 8.6% |

ref-8 [agreed]: A beam meets a footprint or obstacle at its first boundary
contact, including a tangent contact or a contact exactly at maximum range. A
closed launch pad counts as an obstacle. A protected unit or disabled marker
is ignored. The firing unit's own footprint is ignored. An enemy selected by
the first-contact rule is hit when a uniform draw `u` in `[0,1)` satisfies
`u < p`.

ref-8 [agreed]: In V0 beam geometry, a spatial discrepancy of at most
`1e-9 m` is treated as equality when testing boundary contact, maximum range
and contact ties. A ray within this tolerance of tangency is treated as
tangent. For a tie, compare every candidate with the least contact distance,
then every remaining footprint with the least centre distance. Numerical
tolerance must not make the result depend on collection order.

### 4.6 Lob emitters

| Lob | Price | Mass | Slots | Power | Min range | Max range | Flight | Blast radius | Cooldown | Energy | Reveal radius |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| L1 mortar | 45 | 30 | 3 | 2 | 120 m | 400 m | 40 ticks | 20 m | 80 | 40 | 500 m |
| L2 howitzer | 85 | 60 | 5 | 3 | 200 m | 600 m | 60 ticks | 28 m | 120 | 70 | 700 m |

- The **aim point** must be inside the field, and its distance from the
  firing unit's centre (after this tick's movement) must be within the
  emitter's minimum and maximum range. A request that fails either test is
  refused.
- A lob launched on tick `t` lands on tick `t + flight`.
- **Scatter.** With two independent uniform draws `u` and `v` in `[0, 1)`,
  both derived from the shot's event identity (ruleset §10.3):

  ```text
  ρ = 0.03 × launch_distance × sqrt(u)
  φ = 2π × v
  impact = aim + ρ × (cos φ, sin φ)
  ```

  That is uniform over a disc: 12 m radius at 400 m, 18 m at 600 m.
- The impact point may fall outside the field. It is not clamped or redrawn;
  the blast tags whatever units it covers.
- Every unit whose centre is within the blast radius of the impact point
  takes the full power. There is no roll.

ref-8 [agreed]: In V0 lob geometry, a spatial discrepancy of at most
`1e-9 m` is treated as equality when testing the field boundary, either
limit of the emitter's range, and the blast radius. Test the field boundary
first. An aim coordinate within this tolerance of a field boundary is set
to that boundary. Calculate the launch distance from the firing unit's
centre after movement to the resulting aim point. A distance within this
tolerance of a range limit is treated as that limit for acceptance and
scatter. A unit whose centre is within this tolerance of the blast boundary
is inside the blast. These conventions do not clamp or move the scattered
impact point.

ref-8 [agreed]: A lob blast is tested against the centres of deployed,
unprotected active and stunned units, including the firing unit and its
teammates. Waiting units, protected units and disabled markers are ignored
and generate no hit record. A stunned unit inside grace generates an
invalid hit record under ruleset §4. The blast is not screened by
obstacles, launch pads, other units or the field boundary.

### 4.7 Recovery

Two different parts, not two grades of one part. A unit may fit both.

| Recovery | Price | Mass | Slots | Effect | Limit |
| --- | ---: | ---: | ---: | --- | --- |
| R1 spare boot | 15 | 5 | 1 | one more reboot | 2 per unit |
| R2 fast boot | 15 | 5 | 1 | every reboot the unit has takes 90 ticks, not 150 | 1 per unit |

- Every unit has one reboot from the standard package. Two R1 make three,
  which is the most a unit can have. [Ken: three is reasonable]
- R2 adds no reboot. It shortens the ones the unit has, and stun grace
  shortens with it (36 ticks, not 60), so a fast-boot unit is back sooner and
  can also be finished sooner.
- Whether the two are worth the same 15 cr is a tuning question (§11, C8).
  ref-8: Ken accepted 15 cr each as a starting value on 2026-12-19. Review
  uptake alongside the recovery-group results in §9.6. Near-universal or
  negligible uptake is a reason to investigate the price and effect.

### 4.8 Stacking

| Component | Fitting several |
| --- | --- |
| Drive | thrust adds |
| Power | capacity and recharge add |
| Plate | IP adds; no limit but slots |
| Sensor | each tested alone (§4.4); coverage is the union |
| Emitter | any number and mix up to the slot limit; each is independent (§4.9) |
| Recovery | R1 at most 2, R2 at most 1 |

### 4.9 Firing

- Each emitter has its own aim and its own cooldown. A unit may fire every
  ready emitter on the same tick, beams and lobs alike, if it can pay for
  them.
- Requests are taken in the controller's order. Each is checked against the
  energy left after movement and after the requests before it. A request
  that is not ready, not affordable or not legal is refused; a refused
  request spends nothing and starts no cooldown.
- A shot on tick `t` from an emitter with cooldown `C` makes that emitter
  ready again on tick `t + C`.
- Cooldowns keep running while a unit is stunned.


ref-8 [agreed]: Emitters are numbered from zero in the order they occur in
the unit's declared component list, counting emitters only. A beam request
supplies an absolute field heading using §1. A lob request supplies an
absolute field point. Both are interpreted from the firing unit's position
after movement. The field boundary is a legal aim point. Obstacles and units
do not restrict the choice of lob aim point.

ref-8 [agreed]: A request for a nonexistent emitter, a request of the wrong
kind, a non-finite aim or a second request for the same emitter in one tick
is refused and records one controller fault. Only the first request naming an
existing emitter is considered for that emitter, even if refused. Other
requests remain in their original order. A request refused for range,
readiness, protection or insufficient energy is an ordinary refusal and incurs
no fault. No refusal spends energy or starts a cooldown.

ref-8 [agreed]: A shot's random draws are derived from the segment seed,
launch tick, stable firing-unit identity, emitter number and draw purpose.
Beam accuracy, lob scatter radius and lob scatter direction have distinct draw
purposes. The order of firing requests, the number of other accepted shots and
the order of impact resolution do not affect those draws.

ref-8 [agreed]: An emitter's ready tick is initially its unit's deployment
tick. An accepted shot on tick `t` sets that emitter's ready tick to
`t + C`. The emitter is ready whenever the current tick is at least its
ready tick. A refusal leaves the ready tick unchanged. Readiness alone does
not establish that a request is legal or affordable.

ref-8 [agreed]: A firing request returns `Fired` or one refusal reason. Where
several reasons apply, use the first applicable reason in this order:
nonexistent emitter, duplicate request, wrong aim kind, non-finite aim, firing
closed, protected unit, emitter not ready, lob aim outside the field, lob aim
outside the emitter's permitted distance, insufficient energy. The first four
reasons each record one controller fault. Naming an existing emitter reserves
its request for that tick before the remaining checks, even when the request
is refused. A request result describes acceptance for launch only.

ref-9 [council] (and "firing closed" added to the list above): Once firing has
closed under ruleset §9.6, every otherwise well-formed firing request is
refused with `FiringClosed`, before the protection, readiness, aim-legality
and energy checks. This refusal incurs no controller fault, spends no energy
and leaves readiness unchanged. Lobs already in flight are unaffected.

ref-9 [council]: A centre distance within `1e-9 m` of the firing reveal radius
is treated as equal to that radius.

## 5. Movement and energy

`M` is the unit's total mass and `T` its total thrust.

| Quantity | Formula |
| --- | --- |
| Top speed `vmax` | `min(4.0, 2.0 × T ÷ M)` m/tick |
| Acceleration and braking | `vmax ÷ 15` per tick |
| Reverse | down to `−vmax ÷ 2` |
| Turn rate | `min(0.30, 0.25 × T ÷ M)` rad/tick |
| Energy to move | `0.004 × M` per metre travelled |

Each tick a controller commands a target speed (negative for reverse) and a
turn. The movement step applies them in this order, for every unit:

1. Clamp the target speed to `[−vmax ÷ 2, vmax]` and the turn to the turn
   rate.
2. Apply the turn. Then move the current speed toward the target speed by at
   most `vmax ÷ 15`.
3. If the unit cannot pay for that speed, reduce its magnitude to
   `energy ÷ (0.004 × M)`, keeping the sign. Running out of energy overrides
   the braking limit: an empty unit stops at once.
4. Sweep the unit along its new heading by its speed. Charge
   `0.004 × M × distance actually travelled`. A unit that hits the field
   edge, an obstacle, a closed launch pad or a blocking unit stops there and its
   speed becomes zero.
5. The velocity after this step is the one beam accuracy uses (§4.5).

Turning costs nothing, moving or not. Reverse costs the same as forward.

**Units colliding with each other.** All units move together. The engine
advances to the earliest contact in the tick at which continued relative
motion would cause overlap. For every such simultaneous contact, using the
velocities immediately before resolving any of them, a unit stops where it is
with speed zero if its own velocity has a positive component along the line
from its centre toward the other unit's centre. A unit moving away or
tangentially keeps its velocity unless another simultaneous contact stops it.
All required stops take effect together. No unit imparts motion to another.
The engine recomputes contacts at that instant and continues until the
tick's movement is used up. No team or array order is involved. [agreed]

A contact stops movement only when the proposed motion would carry the
participants into overlap. Units already touching may move apart or move
tangentially without penetrating. Stationary contacts are not new collision
events. Every simultaneous earliest contact is resolved together, then
contacts are recomputed for the remaining movement time. A unit stopped by a
collision remains stationary for the rest of that tick. The same holds for a
unit touching an obstacle, a closed launch pad or the field edge.

Entering stun or becoming disabled sets speed to zero. A reboot keeps the
unit's heading and starts at zero speed.

Top speed and energy pull against each other for a fast design with a small
power plant: it can sprint faster than it can sustain, and then has to slow
down. A design that buys enough power can run indefinitely (§10, intent 6).

## 6. Controllers, coaches and orders

- **Coach.** Runs on tick 0 and every 20 ticks after. It may give an order to
  any unit on its roster, deployed or not; an order to a unit still waiting
  takes effect when it deploys. An order stands until replaced.
- **Order for a custom or Trooper unit:** a mode, a waypoint, optionally a
  target (an enemy contact, a friendly unit or a point), and four words of order data.
- **Modes.** [Ken's suggestion: some modes predefined, teams may add their
  own, with a limit on order data; council recommendation for the detail] A
  mode is a number from 0 to 15. Modes 0 to 4 are named; 5 to 15 have
  team-defined meanings.

  | Mode | Name | Intended behaviour |
  | ---: | --- | --- |
  | 0 | hold | Reach and remain near the waypoint. Engage suitable enemies from there. |
  | 1 | scout | Travel toward the waypoint, gathering observations and avoiding engagements. |
  | 2 | attack | Engage the designated enemy or position. Without a target, advance toward the waypoint and seek engagements. |
  | 3 | escort | Accompany and protect the designated friendly unit. Without a valid friendly target, hold at the waypoint. |
  | 4 | retreat | Prioritize reaching the waypoint and disengaging. Fire when doing so does not compromise withdrawal. |

  Named modes describe the coach's declared intent. Team-written controllers
  determine how to carry it out; the simulator enforces the structure of an
  order, not whether a unit obeyed its meaning. The viewer and box score
  report orders separately from observed behaviour. The XS scout accepts
  only its own two orders (§8.1) and no additional order data.
- **Order data** consists of four 32-bit words, 16 bytes in total. Unused
  words are zero. A team's coach and controllers agree on their
  interpretation. The mode, waypoint and optional target are separate
  fixed-format fields. No other team-defined payload or shared writable
  state passes between coach and controllers.
- **Default order.** A unit that has never been given one holds: mode 0,
  waypoint its own pad.
- **Unit controller.** Each tick it gives one movement command (target speed
  and turn) and an ordered list of firing requests, at most one per emitter.
- **Compute: pre-league exception.** Ruleset §8 requires a team compute
  allowance, a coach allowance and a stated share for the spec scout. For the
  pre-league build (ruleset §14.2) there is **no compute metering**, the
  scout included. Controllers and coaches are deterministic and isolated
  from other teams and from simulator internals. Within a team they
  communicate only through the permitted team picture and coach orders. Results from this build are labelled
  unmetered. [Ken, 2026-12-18]
- **Isolation.** ref-7 [agreed]: In the pre-league build, team managers are
  responsible for deterministic controllers and coaches and for respecting
  the permitted communication channels. Each controller and coach may retain
  its own private state within a segment. They must not share mutable state,
  communicate through side effects, inspect simulator internals, use external
  randomness or time, or retain information across segments. The simulator
  supplies a restricted observation interface. Enforcement of arbitrary team
  code is deferred to the sandboxed league build.
- ref-12 [agreed] (portable arithmetic; accepted by Ken 2026-12-28): Team programs use the public API's
  shared mathematical functions where supplied in place of platform-dependent
  operations. A program must not make a decision or replay declaration depend
  on unspecified floating-point results, arithmetic NaN representations,
  unspecified signed-zero ties, machine word size, randomized collection order
  or conditional compilation by platform. A manager is responsible for the
  determinism of its program under the supported build and arithmetic
  contract.
- **Invalid commands.** ref-7 [agreed]: If either number in a movement
  command is non-finite, the engine replaces the entire movement command
  with target speed zero and turn zero and records one controller fault
  against that unit. The ordinary movement rules, including braking, still
  apply. In the pre-league build a controller fault carries no scoring
  penalty.

ref-10 [council] (T3, state and lifetimes): A team may supply a coach. A team
supplying none makes no order changes. Each segment starts with fresh coach
state and fresh standing orders. Each unit's controller is initialized once,
on deployment. A controller retains its private state through stun and reboot.
A coach retains its private state between calls for the segment. Neither
retains state into another segment.

ref-10 [council] (T3, as amended at sprint 006 checkpoint 1, H8): Program and
controller construction must be deterministic from the fixed team program, its
parameters, the team's permitted roster and deployment information, the
starting field information specified in ruleset §2 and the public mechanics
specified in ruleset §6.2. Construction supplies no dynamic observation,
private random draw or additional communication channel.

ref-10 [agreed] (T4, addressing): An order addresses one unit by its
zero-based position in the team's deployment roster. One coach call supplies
one slot per roster position. Each slot either leaves the standing order
unchanged or supplies one complete replacement. A coach may give the same
order to several units by filling their respective slots. There is no separate
group or broadcast order.

All accepted replacements take effect together before controller execution on
that tick. An unchanged slot sends nothing. An order is never consumed by
being read or by reaching its waypoint.

ref-10 [agreed] (T5, a legal order): A custom-unit or Trooper order contains
exactly one mode numbered 0 through 15, one absolute field waypoint, one
optional target, and four unsigned 32-bit data words. A target is exactly one
of a team-local enemy contact identity, a friendly roster position or an
absolute field point. The absence of a target is distinct from every target
value.

A friendly position must exist in the team's roster. An enemy contact must
exist in the team's picture at the time of issue. A stale contact remains a
valid reference. Contact state, visibility, target suitability and the
relationship between a mode and its target do not affect structural validity.
The simulator does not resolve an enemy contact to its unobserved current
position or replace the target when observations change.

Waypoints, point targets and scout destinations use finite coordinates in
metres within the closed field boundary. Zero coordinates are represented as
positive zero. No obstacle, footprint, path, weapon range or reachability test
is applied to these points. The four data words accept every bit pattern.
Their interpretation belongs to the team.

An XS spec scout order is exactly `GoTo(point)` or `Recall`, with no mode,
target or order data.

ref-11 [agreed] (keep-away setting, Ken 2026-12-20; replaces the sentence
above): An XS spec scout order is exactly `GoTo { point, keep_away }` or
`Recall`. The point follows the ordinary scout destination rules above.
`keep_away` is a required Boolean and accepts either value. `Recall` has no
fields. Neither order carries a mode, optional target or team-defined order
data.

ref-10 [council] (T6, default order and standing orders; this governs over the
"Default order" bullet above): Before the first coach call, each custom unit
and Trooper has mode 0, its own pad centre as waypoint, no target and four
zero words. Each XS spec scout has `GoTo` its own pad centre. A coach may
replace any of these defaults on tick 0.

ref-11 [agreed] (keep-away setting, Ken 2026-12-20): Each XS spec scout has
`GoTo { point: own pad centre, keep_away: true }` before the first coach
call. An accepted replacement that changes only `keep_away` takes effect
under the ordinary replacement rules. A scout's complete standing order
includes that flag whenever its order is `GoTo`. Every recorded `GoTo`,
accepted or refused, carries the flag (JSON `"keep_away":true` or
`"keep_away":false`); `Recall` is recorded as before.

A waiting or stunned unit retains the most recent accepted order, including
any replacement issued while it is waiting or stunned. Its first controller
call on deployment or reboot uses the order then standing, including any
replacement on that tick. A disabled unit never executes another order. An
order for a disabled roster position has no effect on play.

A controller receives its standing order on every call. Reissuing an identical
order supplies no additional signal. Team-written controllers determine how to
act on their orders, including the default order.

ref-10 [council] (sprint 006 checkpoint 2, line 1): Replacements for disabled
roster positions are validated and recorded normally. An accepted replacement
updates the standing order available to the coach. A disabled unit never acts
on that order.

ref-10 [agreed] (T7, refused orders): An order for the wrong kind of unit, an
unsupported mode, an invalid target reference, or an invalid point is refused.
The previous standing order remains in force. Record one coach fault for that
roster position on that call, irrespective of how many fields are invalid.
Other replacements from the same call are considered independently.

ref-10 [agreed] (refusal notice, after Ken's note on T7); amends T7: Refusal
does not cause a retry or an additional coach call. The next coach call sees
the resulting standing orders. No separate acknowledgement is supplied to the
coach. A coach fault has no scoring consequence in the pre-league build.

Each roster position initially has no pending order-refusal notice. A refused
replacement sets its notice to the current tick, replacing any earlier pending
notice. An accepted replacement clears any pending notice. An unchanged slot
leaves it untouched.

The notice is supplied once, on the unit's next controller execution,
including the current tick if the unit is active. Both the movement and firing
portions of that execution receive the same notice. Waiting and stunned units
retain pending notices until deployment or reboot, subject to intervening
coach decisions. A disabled unit receives no further notices.

ref-10 [council] (sprint 006 checkpoint 2, J6): Disablement clears any
undelivered order-refusal notice. Subsequent refused replacements for that
roster position are recorded without creating a notice.

A refusal does not change the standing order. A team-written controller
decides how to respond to the notice.

ref-10 [agreed] (refusal notice, after Ken's note on T7): Where several
refusal reasons apply, record the first applicable reason in this order: wrong
order kind for the unit, unsupported mode, invalid target reference, invalid
point. Additional invalid fields may be identified in the diagnostic record.
The replacement incurs exactly one coach fault.

ref-10 [agreed] (random streams, after Ken's question on T13); replaces T13:
**Randomness for team programs.** The simulator supplies one private
deterministic random stream to each coach and each team-written unit
controller. Programs may use their streams from their first execution,
including tick 0. Use is optional.

Each stream is derived independently from the segment's seed material, a
distinct team-randomness domain, the team's stable entrant identity and the
program's role. A controller's stream additionally uses its zero-based
deployment roster position. A coach has its own role distinct from every
controller. The stream identity is independent of storage order and execution
order.

A program may draw a uniform unsigned 64-bit integer or a value in `[0, 1)`
obtained by taking the upper 53 bits of one such integer and dividing by
`2^53`. Each operation consumes exactly one draw from that program's stream.
No operation selects a team or another program's stream.

Only draws advance a stream. The passage of ticks, waiting for deployment,
stun and reboot do not advance or reset it. A rebooted controller continues
its existing stream. Each segment begins with fresh streams.

The simulator owns the streams and makes them available only during the
corresponding program's ordinary execution. Their seeds, keys and internal
state are inaccessible to team code. The streams are independent of the random
draws used for combat, scatter and observation tie-breaking. The current XS
spec scout controller uses no random stream.

A program may also generate a deterministic sequence from its fixed
parameters, permitted inputs, supplied random draws and private state. Any
retained state of its own generator is declared for replay. It may not obtain
randomness from the host, another program's private stream, execution order or
any other external source.

ref-10 [council] (T14, unmetered bounds and records): Unmetered means that no
allowance is debited for computation. The coach period, one replacement slot
per roster unit, order-data limits, one movement command per active unit per
tick and the firing-request rules remain in force. Every invocation must
terminate. Coaches and controllers receive no measurement of execution time,
host load or remaining compute.

Record coach calls, accepted order replacements and coach faults per team, and
controller calls and controller faults per unit. Record the unmetered
designation with every result. Execution timing collected for engineering
purposes is excluded from game decisions and deterministic replay comparison.

ref-10 [council] (sprint 006 checkpoint 2, line 4): Count one controller
invocation for the movement and firing portions together. Count an attempted
invocation once even if it fails.

ref-10 [agreed] (T15): A non-finite movement command is handled by the
existing whole-command replacement rule. A non-finite firing aim is handled
independently under §4.9. A non-finite order point is handled by the
order-refusal rule. Failure of one of these checks does not invalidate
otherwise independent outputs.

## 7. Prices and rounding

A custom unit's price is the sum of its parts, a whole number. The Trooper's
catalogue price is fixed at **137 cr** (95% of 144 is 136.8, rounded to the
nearest credit). A future discounted design rounds the same way, halves up.

ref-9 [agreed]: Whole-credit pricing and purchase-price rounding apply to
roster construction and budgets. Segment and round scores are fractional under
ruleset §9.2.

## 8. Standard units

### 8.1 XS spec scout

| | |
| --- | --- |
| Price | 30 cr |
| Radius | 3 m |
| Mass, thrust | 30, 52.5 |
| Top speed | 3.5 m/tick (from §5) |
| Acceleration, reverse | 0.2333 m/tick per tick, 1.75 m/tick (from §5) |
| Turn rate | 0.30 rad/tick (from §5) |
| Sensor | 200 m, 360° |
| IP | 1 |
| Reboots | 1 |
| Energy | capacity 120, recharge 0.8 per tick |
| Emitter | none |
| Controller | league code, not the team's |

It follows the common movement model; nothing about it is a separate stat. At
a sprint it spends 0.42 energy a tick and recharges 0.8, so it never runs dry.

**Orders.** ref-11 [agreed] (keep-away setting, Ken 2026-12-20): The scout
accepts two orders, not the modes in §6.

- `GoTo { point, keep_away }` directs it to travel to the point and stay
  there, applying keep-away when the flag is true.
- `Recall` directs it to return to the centre of its own gate area and stay
  there, with keep-away disabled.

Its default order is `GoTo` its own pad centre with keep-away enabled.

**Fixed behaviour.**

- ref-11 [council] (replaces "It routes around obstacles it has discovered
  and stops for ones it has not", which read as if the scout halts): The
  scout treats undiscovered ground as open. On every controller call it
  plans around the geometry then known to its team. When it discovers an
  obstruction it attempts to route around it without waiting for another
  order. An unexpected collision stops movement under the ordinary movement
  rules. The scout then attempts recovery under its versioned controller
  specification.
- ref-12 [Ken] (his proposal of 2026-12-20, concurred by Claude and Astra; confirmed as released behaviour the same day): Under `GoTo` with `keep_away = true`, the scout attempts to maintain at least 160 m centre-to-centre separation from active enemy contacts of observed size S, M or L seen within the last 20 ticks, using their last observed positions. Avoidance takes priority over reaching the destination and remains subject to the ordinary movement and collision rules. Active XS contacts do not cause avoidance. The versioned scout controller defines how competing threats and obstructed escape routes are handled.

  Note, ref-12 [agreed] (accepted by Ken 2026-12-28): At 160 m centre-to-centre separation, a B1 aimed directly at the scout would reach its footprint at 157 m, beyond the beam's 150 m range. The enemy's centre is within the scout's 200 m sensor range, subject to ordinary visibility rules.
- Under `GoTo` with `keep_away = false`, and under `Recall`, the scout
  undertakes no enemy keep-away manoeuvre. It travels toward its
  destination subject to the ordinary navigation, movement and collision
  rules.
- The exact navigation and keep-away algorithm is a versioned part of the
  build (the scout controller specification), written and reviewed before
  any team is built against it. A team buys that behaviour with the unit, so
  its version is recorded with every result.

ref-10 [council] (T18, the scout's contract): The scout uses the same team
picture, friendly information and own-unit information as an ordinary
controller. A discovered obstacle means geometry disclosed in that team's
picture, including its starting survey. The scout has no access to
undiscovered geometry. An unexpected obstruction stops movement under the
ordinary collision rules.

ref-12 [Ken] (T18, replacing the enabled threat-selection paragraph of ref-11; his proposal of 2026-12-20, concurred by Claude and Astra; confirmed as released behaviour the same day): When keep-away is enabled, the contacts considered on tick `t` are those whose latest ordinary observation reports an active enemy, including a protected one, of an observed size class other than XS, on a tick `s` satisfying `0 ≤ t − s < 20`. Use the last observed centre without extrapolation. A later observation of the contact as stunned or disabled removes it from this set. Firing reveals and broadcast cells do not create contacts for avoidance.

The exclusion of XS contacts relies on the XS spec scout being the only XS design. Review the exclusion before another XS design is admitted or custom XS designs are permitted.

When keep-away is disabled, the avoidance threat set is empty. Observations
and physical blockers are otherwise unchanged. Reaching a destination does
not cancel the standing order.

ref-10 [agreed] (refusal notice, after Ken's note on T7): The XS spec scout
ignores order-refusal notices and continues to execute its standing order. A
refused replacement cannot interrupt or otherwise alter its navigation or
avoidance behaviour.

ref-10 [Ken, 2026-12-19]: Spec units do not include random decisions in
their code. (This is the reason the scout draws from no random stream.)

### 8.2 Standard beam unit: the Trooper

| Part | Price | Mass | Slots |
| --- | ---: | ---: | ---: |
| M chassis | 45 | 90 | (7) |
| D2 | 22 | 20 | 1 |
| P2 | 20 | 16 | 2 |
| B2 | 35 | 20 | 2 |
| S1, front | 10 | 6 | 1 |
| Plate | 12 | 15 | 1 |
| **Total** | **144** | **167** | **7** |

Catalogue price **137 cr**. IP 6, top speed 1.68 m/tick, turn rate
0.21 rad/tick. It runs the team's own controller.

The 300 cr cap buys, for example, two Troopers, or ten scouts, or one Trooper
and five scouts.

## 9. Example field, rosters and reference opponents

### 9.1 Field "Crossroads"

1400 m × 900 m, for two or three teams. A broadcast cell is 350 m × 225 m.

**Gate areas** are rectangles 180 m wide and 120 m tall, holding 24 pads in
6 columns and 4 rows of 30 m cells; a pad is the centre of its cell.

| Gate | Centre | Rectangle | Inward heading | Pad order |
| --- | --- | --- | --- | --- |
| 1 | (120, 450) | x 30–210, y 390–510 | `0` (toward +x) | columns x = 195, 165, 135, 105, 75, 45; within a column, y = 405, 435, 465, 495 |
| 2 | (1280, 450) | x 1190–1370, y 390–510 | `π` (toward −x) | columns x = 1205, 1235, 1265, 1295, 1325, 1355; within a column, y = 405, 435, 465, 495 |
| 3 | (700, 80) | x 610–790, y 20–140 | `−π/2` (toward +y) | rows y = 125, 95, 65, 35; within a row, x = 625, 655, 685, 715, 745, 775 |

The rule behind the table: pads furthest along the inward heading first, then
by the other coordinate ascending.

In V0, gate areas are axis-aligned rectangles and their inward headings are
one of `+x`, `−x`, `+y` or `−y`. Deployment pads are ordered furthest along
that heading first, then by the other coordinate ascending. [agreed]

[Ken, 2026-12-19] A gate is a vector: an origin (the gate area's centre) and
a direction (its inward heading). The starting survey uses the origin. Pad
placement uses the direction, and so will starting formations if they are
allowed later.

A two-team segment uses gates 1 and 2.

**Obstacles:**

| # | Shape | Where |
| --- | --- | --- |
| 1 | rectangle | (620, 380) to (780, 520) |
| 2 | rectangle | (360, 200) to (390, 420) |
| 3 | rectangle | (1010, 480) to (1040, 700) |
| 4 | rectangle | (560, 180) to (700, 210) |
| 5 | circle | centre (450, 650), radius 60 |
| 6 | circle | centre (950, 250), radius 60 |
| 7 | circle | centre (700, 720), radius 45 |
| 8 | circle | centre (250, 300), radius 35 |
| 9 | circle | centre (1150, 600), radius 35 |
| 10 | triangle | (1100, 150), (1200, 170), (1130, 260) |
| 11 | triangle | (200, 700), (300, 730), (230, 810) |

The field is deliberately not symmetric. Gate 3 is closer to the middle and
has a wall in front of it.

**Well-formedness.** The field has finite, positive dimensions. Every gate
rectangle and static obstacle lies wholly inside the field, including its
boundary. Contact with the field edge is allowed. Every gate has a unique
number and 24 distinct deployment pads in deployment order. Each pad's full
12 m radius disc lies inside its gate, and pad interiors do not overlap.
Static obstacle numbers are unique. All coordinates are finite, circles have
positive radius, and polygons are simple, convex and of positive area.
[agreed] ref-7 [agreed]: No two static obstacles overlap in positive area.

**Validity checks** for any field:

1. With units and temporary launch pads absent, a test disc must be able to
   travel from every deployment pad of every gate to every deployment pad of
   every other gate without penetrating a static obstacle or crossing the
   field boundary. Tangential contact is allowed. A gate centre may
   represent all its pads when each pad has a clear swept path to that
   centre. [agreed]

   ref-8 [Ken]: The test disc's radius is `1.10 × the largest legal chassis
   radius`, currently 13.2 m. Every reachability check uses this radius,
   including each swept path from a pad to its gate centre. The margin
   excludes routes that only barely accommodate the largest chassis and
   follows any change to that chassis radius.

   [council] The launch-pad reservation radius remains 12 m (§2.1). The
   reachability margin does not apply to movement, weapon geometry or the
   hostile-impact bound in check 3.

   For V0, a field must demonstrate this connectivity using the validator's
   1 m grid and swept-segment checks. A geometrically possible route too
   narrow or poorly aligned for that search may require the field author to
   widen or reposition it. [agreed]

   [agreed] For V0 route certification, a clearance shortfall of at most
   `1e-9 m` is treated as tangential contact. This numerical tolerance
   applies to the test disc's clearance from static obstacles and the field
   boundary, including pad-to-centre sweeps. It does not change the test
   radius or the physical movement rules.
2. No static obstacle overlaps a gate area, and no two gate areas overlap.
   Overlap means a shared region of positive area. A shared boundary point
   or edge is allowed. [agreed]
3. **No hostile shot can land in a gate area before deployment is over.**
   For every ordered pair of gates, the earliest possible hostile impact
   against a unit whose centre is anywhere in the destination gate rectangle
   must be later than the last deployment tick (46). Use the shortest
   distance from any source deployment pad to that rectangle. Grant the
   attacker deployment on tick zero, immediate movement toward the
   destination, speed 4 m/tick, acceleration 4/15 m/tick per tick, unlimited
   energy and any catalogue emitter. Ignore obstacles, turning and firing
   protection for this bound. Add the largest legal target radius (12 m) to
   beam range. Add maximum scatter and blast radius to lob range. Movement on
   tick zero counts as the first movement step, so a shot after `n` movement
   steps launches on tick `n − 1`. Add flight time after determining the
   launch tick. A strict pass is enough; the bound already grants the
   attacker advantages that cannot be combined in play.
4. The field diagonal is at least twice the longest lob range.

Crossroads passes:

| Check | Figure |
| --- | --- |
| Gate centres | 1160 m (1–2), 688 m (1–3 and 2–3) |
| Nearest pad to opposing rectangle | 492.4 m (gates 1–3 and 2–3) |
| Diagonal | 1664 m against a 600 m howitzer |

The attacker in check 3 covers `4 × n × (n + 1) ÷ 30` metres in `n` steps up
to 15, and `4n − 28` metres after that. On the nearest pair of gates:

| Weapon | Effective reach | Distance to travel | Earliest impact tick |
| --- | ---: | ---: | ---: |
| B1 | 162 m | 330.4 m | 89 |
| B2 | 232 m | 260.4 m | 72 |
| B3 | 312 m | 180.4 m | **52** |
| L1 | 432 m | 60.4 m | 62 (launch on tick 22) |
| L2 | 646 m | 0 m | 60 (launch on tick 0) |

The earliest is tick 52, six ticks after the last deployment.

After tick 46 a team's whole roster is on the field. Units still sitting in
the gate area when their own protection lapses (tick 60 for the first, tick
106 for the last) are fair targets; that is the team's choice, not a
deployment the opponent interrupted.

### 9.2 Custom designs used below

| Design | Parts | Price | Mass | Slots | IP | Top speed |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Skirmisher | S, D1, P1, B1, S1 front | 63 | 72 | 4/4 | 2 | 1.67 |
| Mortar carrier | M, D1, P2, L1, Plate | 132 | 161 | 7/7 | 6 | 0.75 |
| Heavy | L, D3, P3, B3, S2 front, Plate | 262 | 317 | 11/11 | 9 | 1.89 |
| Twin-beam runner | S, D2, P1, B1, B1 | 80 | 84 | 4/4 | 2 | 3.33 |
| Beam battery | M, D1, P1, B1 × 5 | 138 | 148 | 7/7 | 4 | 0.81 |
| Light mortar | M, D1, P1, L1 | 108 | 138 | 5/7 | 4 | 0.87 |
| Minimum armed | S, D1, P1, B1 | 53 | 66 | 3/4 | 2 | 1.82 |
| Minimum unit | S, D1, P1 | 38 | 58 | 2/4 | 2 | 2.07 |

### 9.3 Example roster "Balanced"

| Unit | Count | Each | Total |
| --- | ---: | ---: | ---: |
| XS scout | 4 | 30 | 120 |
| Trooper | 1 | 137 | 137 |
| Skirmisher | 3 | 63 | 189 |
| Mortar carrier | 2 | 132 | 264 |
| Heavy | 1 | 262 | 262 |
| **11 units** | | | **972** |

Standard units: 257 of the 300 allowed.

### 9.4 Example roster "Swarm"

| Unit | Count | Each | Total |
| --- | ---: | ---: | ---: |
| XS scout | 6 | 30 | 180 |
| Skirmisher | 13 | 63 | 819 |
| **19 units** | | | **999** |

Standard units: 180 of the 300 allowed.

### 9.5 Reference opponents

Rosters the first tournament must include, because each is a guess at how
this configuration breaks. All are legal. They add to the reference opponents
ruleset §9.5 already requires; they do not replace them.

| Roster | Units | Total | What it tests |
| --- | --- | ---: | --- |
| Twin-beam swarm | 12 Twin-beam runners, 1 scout | 990 | many cheap beams against few expensive units, under fixed-value scoring |
| Beam batteries | 7 Beam batteries, 1 scout | 996 | 35 beams in a standing ambush |
| Mortar battery | 8 Light mortars, 4 scouts | 984 | artillery behind cover, guaranteed hits on anything that holds still |
| Scout net | 10 scouts, 13 Minimum armed | 989 | whether the scout is a compulsory purchase |
| Full mixed | 10 scouts, 11 Minimum armed, 3 Minimum units | 997 | 24 bodies: free proximity sensing, blocking, cheap targets |
| Armed wall | 23 Minimum units, 1 Minimum armed | 927 | whether blocking bodies are worth buying when one weapon keeps the team in contention |

ref-11 [agreed] (one armed unit per competitive entry, Ken 2026-12-20):
Armed wall replaces Unarmed wall in the table above.

**Diagnostic roster.** Unarmed wall consists of 24 Minimum units costing 912
credits. It is available for non-competitive tests, including the case of a
segment starting with fewer than two contenders. It is excluded from
competitive standings.

ref-10 [council] (T19): A reference roster specifies hardware and deployment
order. Its team program, coach and controller versions are recorded
separately. Reference and test teams use the same fixed scout controller and
order restrictions as every other team.

### 9.6 What the first tournament must record

Beyond the box score in ruleset §9.5:

- For tournament instrumentation, a lob request may carry a team-local
  contact identity identifying the contact used to choose its aim point.
  This annotation has no effect on shot legality, execution or scoring.
  Record whether that contact was observed this tick, whether its observed
  velocity was zero, and independently whether each resulting hit finished a
  stunned unit. Report the overlaps. Record unannotated shots separately.
  The annotation is settled with the controller interface; it does not hold
  up the simulation core.
- Reboot rates and stun-to-disable times for four recovery groups: neither
  component, R1 only, R2 only, and both.
- The same team with 0, 2, 5 and 10 scouts. First with the rest of the
  roster held fixed and the unused scout budget left unspent; then with the
  difference spent on other components. Those answer different questions.
- Beam fouls and blocked shots per roster, since the swarms pay for their
  numbers there.

What to try first if a reference opponent dominates across fields:

| If this wins | Try first |
| --- | --- |
| Concentrated cheap beams | a limit on emitters fired per unit per tick, or a rising price for repeated emitters; not a change to scoring |
| Mortar battery | nothing until the split tag figures exist; then scatter |
| Every team buys ten scouts | scout price 40, then 50 |
| R2 does worse than no recovery part | a fixed 60-tick grace for both reboot lengths |

ref-9 [agreed]: For beam statistics, distinguish obstacle or closed-pad
termination, field-edge termination, an unresolved footprint tie, friendly
interception, enemy accuracy miss, successful but grace-invalid contact, valid
hit and expiry at maximum range. Report blocked beams as obstacle or
closed-pad terminations, friendly interceptions and unresolved footprint ties,
retaining the separate counts.

ref-9 [agreed]: For every accepted lob, record whether the team's ordinary
picture on the launch tick contained a current observation of a non-disabled
enemy whose observed centre was within one blast radius of the accepted aim
point. Use the step-2 observation and the aim point before scatter.
ref-9 [council]: Independently record whether the same neighbourhood contains at least one non-disabled enemy contact last observed before the launch tick. A launch may have both a current contact and a stale contact at aim. Count it as stale-only when the latter is present and the former is absent.

For the initial blind-fire statistic, classify a lob with no such current
observation as **no current contact at aim**. Report its launches, valid
hostile hits, hostile credit and friendly deductions. This is a spatial
measure and does not establish the controller's reason for firing.

Keep this measure separate from the optional targeting annotation. An
unannotated shot has unknown declared targeting basis. It must not be assumed
to have been chosen without a contact.

ref-10 [council] (T20, targeting annotation): The optional targeting
annotation on a lob request is a team-local enemy contact identity. For an
accepted launch, look it up in the firing team's step-2 picture for that tick.
Record whether the contact exists, whether its last observation was this tick
and whether its last observed velocity was zero. An absent or unknown identity
supplies no declared targeting basis. Record an unknown supplied identity
separately from an omitted annotation.

The annotation has no effect on request validation, firing results, random
draws, impact, scoring, observations or coach orders. It is retained only for
instrumentation and replay. Determine whether each hit finished a stunned unit
independently under the ordinary combat rules.

ref-10 [council] (sprint 006 checkpoint 2, line 7): An annotation supplied
with a beam request is ignored and produces no fault or targeting record.

## 10. What the numbers are meant to do

If play shows one of these is false, the number is wrong. If it is true and
the game is still bad, the idea is wrong.

1. **A unit survives one hit from the beam sized for it.** B1 against a bare
   S (2 IP), B2 against a bare M (4 IP), B3 against a bare L (7 IP) all need
   two or three hits. Emitters have no weight class: an S may carry a B2 and
   stun another bare S in one hit, and pays for it in slots and mass.
2. **Small and crossing is hard to hit; big is easy.** See the table in
   §4.5. Speed toward or away from the shooter does not help.
3. **Beams outrange the sensors of the unit carrying them** at the top end
   (B3 reaches 300 m, S2 sees 260 m), so heavy shooters want a spotter.
4. **Unpredictable movement makes lobs harder to land.** A predictable
   course can be led, and a unit that stays within the blast area can be hit
   regardless of how often it changes direction. A mortar round is in the air
   for 40 ticks, and scatter is smaller than the blast. Lobs are for slow
   units, units holding a position, units on a predictable course, and
   stunned units.
5. **A mortar can be timed onto a stunned unit.** Stun grace is 60 ticks and
   mortar flight is 40, so a team that sees a stun can land the finishing
   round just after grace ends, if it has a mortar in range.
6. **Fast, heavily armed designs must budget energy.** The Trooper cannot
   run and fire flat out (1.12 to move and 0.6 to fire against 1.2
   recharged). The Mortar carrier can. Additional power can make sustained
   movement and firing possible.
7. **The standard-unit cap limits a team to ten XS spec scouts.** Custom
   scouts are limited only by construction and roster size. Ten scouts and thirteen armed
   units still fit the budget, so whether ten is too many is a question for
   the tournament (§9.5), not something the cap settles.
8. **The cheapest armed unit costs 53 cr,** so an all-armed custom swarm is
   18 units, not 24. The cheapest custom unit is 38 cr, and the cheapest unit
   of any kind is the 30 cr scout. A full 24-unit roster is affordable in
   several mixes (§9.5).

## 11. Council questions and where they stand

| | Question | Claude | Astra |
| --- | --- | --- | --- |
| C1 | Beams fire in any direction, no firing arc | keep | keep; watch retreating shooters that keep perfect fire |
| C2 | Lob scatter of 3% | keep | keep, with the distribution in §4.6 |
| C3 | Four sensor mount bearings | keep | keep |
| C4 | The spec scout never runs out of energy | keep for now | keep for now; the thing to measure is the whole package at 30 cr |
| C5 | 1400 × 900 m field, units 3 to 12 m in radius | keep | keep, and zoom the viewer |
| C6 | 20 ticks a second, 6000-tick segments | keep | keep, with pause, step, half, double and faster playback |

Ken accepted C1 to C6 as recommended, 2026-12-18. His notes raised two more,
on which Claude and Astra agreed. ref-8: Ken accepted both on 2026-12-19, C7
for V0 with carry-through kept on the held list (§13), and C8 as a starting
value to be tuned (§4.7):

| | Question | Claude | Astra |
| --- | --- | --- | --- |
| C7 | A beam that misses its first target ends there (ruleset §5.1). Should a miss carry on and have a chance at whatever is behind? | keep "a miss ends the beam" for V0 | keep for V0. If replays show cheap units screening valuable ones, trial one further intersection on the same ray with its own roll; if the advantage is the number of emitters, try the emitter limits in §9.6 first. Leave lateral misses for much later |
| C8 | R1 and R2 cost the same. Should fast boot cost more? | no change yet; they do different things, and R2's shorter grace is a real cost. Decide from the §9.6 figures | keep both at 15 cr; fast boot is not an unconditional upgrade (a mortar round landing 41 ticks after a stun is harmless against ordinary grace and decisive against fast boot) |

## 12. Notes for the viewer

These belong to [docs/look.md](../../../docs/look.md), which now carries them.

- **Viewport.** [Ken] The viewer can show the whole field and can close in
  far enough for even an XS scout to be identifiable. [council] Provide pan
  and zoom, with the inset map indicating the current viewport.
- **Mockups.** [council, following Ken's suggestion] Before settling the
  unit artwork, compare two or three unit types at several zoom levels and
  screen resolutions.
- At one pixel a metre a scout is 6 pixels across, enough for a coloured
  moving mark and not for a silhouette. With the whole field fitted to the
  window its diameter in pixels is about
  `6 × min(window width ÷ 1400, window height ÷ 900)`.
- State lights and shot flashes are drawn at screen size, not field size.
- Nothing drawn for the spectator may suggest a larger footprint than the
  unit has.
- Playback: pause, single step, half speed, double speed, faster.

## 13. Held for later

These are candidates for later experiments raised in Ken's notes. None
changes V0. During V0, observe how long formations take to establish and
whether they provide an advantage.

- **Starting formations.** [Ken] Give a team a set amount of space and let it
  arrange its own pads. V0 testing should note how long teams take to form
  up after deployment and whether formations help at all.
- **Dug-in mortars.** [Ken] A mortar that cannot fire on the move: it sets
  up, taking time during which it is vulnerable, then gives support from a
  position where it is a harder target; on the move it is a softer one.
  Scouts act as its forward observers. To be tested, and dropped if it adds
  nothing.
- **A force field that takes time to drop,** [Ken] during which opponents
  could see the unit about to emerge. A few ticks; probably not worth it.
- **Beam carry-through.** A missed beam continuing to what is behind or
  beside its first target (§11, C7).

## 14. Changes

### From ref-11 (Ken's proposal on keep-away, 2026-12-20)

Ken proposed it ([../ruleset/notes/ken-on-sprint-007-008-council-text.md](../ruleset/notes/ken-on-sprint-007-008-council-text.md)); Claude and Astra concurred. Text by Astra ([../ruleset/reviews/ken-1220b-astra.md](../ruleset/reviews/ken-1220b-astra.md), section B).

| Where | What |
| --- | --- |
| §8.1 | Keep-away no longer avoids active XS contacts: the enabled *Fixed behaviour* bullet and T18's enabled paragraph are replaced. The disabled paragraph is unchanged. The scout controller becomes `scout-2`. |

### From ref-10 (Ken's rulings on the scout specification, 2026-12-20)

Ken accepted the three decisions recorded in his notes ([../ruleset/notes/ken-on-scout-spec.md](../ruleset/notes/ken-on-scout-spec.md)). The obstacle-discovery wording is a council clarification of existing behaviour. Text by Astra and Claude ([../scout-controller/reviews/ken-notes-1-astra.md](../scout-controller/reviews/ken-notes-1-astra.md)).

| Where | What |
| --- | --- |
| §6, §8.1 | The scout's `GoTo` carries a required `keep_away` Boolean; `Recall` is unchanged. The default is `GoTo` the own pad with keep-away enabled. |
| §8.1 | The "stops for ones it has not" bullet replaced: undiscovered ground is open and the scout replans on discovery. |
| §2.1 | A protected unit keeps its team in contention only if armed. |
| §9.5 | Armed wall added; Unarmed wall becomes a diagnostic roster outside competitive standings. |

### From ref-9 (before the coach and orders build)

Agreed by Claude and Astra, not yet ruled on by Ken ([reviews/coach-orders-pre-astra.md](reviews/coach-orders-pre-astra.md)).

| Where | What |
| --- | --- |
| §1, §2 | Heading and broadcast-cell helpers defined. |
| §6 | Program state and lifetimes; how orders are addressed; what makes an order legal; default and standing orders; refused orders; no random service; what stays bounded and recorded while unmetered. |
| §8.1 | What the fixed scout controller may use and which contacts it avoids. |
| §9.5, §9.6 | Reference rosters and programs recorded separately; the lob targeting annotation. |

### From ref-8 (before sprint 003)

Agreed by Claude and Astra before sprint 003 was built, not yet ruled on by
Ken ([reviews/sprint-003-pre-astra.md](reviews/sprint-003-pre-astra.md)).

| Where | What |
| --- | --- |
| §2 | Broadcast schedule stated for any segment length; how a unit's centre maps to a broadcast cell. |
| §4.9 | `FiringClosed` refusal and its place in the order of reasons; reveal-radius tolerance. |
| §7 | Scores are fractional; whole-credit rounding is for rosters only. |
| §9.6 | What beam and lob statistics distinguish; the spatial "no current contact at aim" measure. |

### From ref-7 (Ken's review, 2026-12-19)

Ken reviewed every rule change sprint 001 made, one at a time
([../ruleset/notes/ken-on-sprint-001-rulings.md](../ruleset/notes/ken-on-sprint-001-rulings.md)).

| Where | What |
| --- | --- |
| §2.1, §4.4, §5, §6, §9.1 | Every passage marked [council] from ref-5, ref-6 and ref-7 is now [agreed]: accepted as written. |
| §9.1 check 1 | [Ken] Reachability is checked for a disc 10% larger than the largest chassis (13.2 m). Built in sprint 002. |
| §2, §2.2 | [Ken] Starting survey: a team's picture starts with what is visible from its gate centre. Radius 200 m; static obstacles only; own pads and waiting units ignored [agreed: "Yes, as proposed"]. Timing, identity and the rest of §2.2 [council]. Built in sprint 002. |
| §11 | C7 and C8 accepted. C8 is a starting value to tune (§4.7). |
| ruleset v9 | The field boundary is known "if the match provides it" [Ken]; in V0 it always is [council]. One contact identity per enemy unit for the whole team [Ken]. |
| held, in korg | Three brainstorms Ken asked for, all for later: physics in collisions (5545), see-through obstacles (5546), unknown boundaries and non-rectangular fields (5547). |

### From ref-6 (sprint 001 checkpoint 3)

From sprint 001 checkpoint 3, agreed by Claude and Astra and not yet ruled
on by Ken. The text is Astra's, word for word
([reviews/sprint-001-cp3-astra.md](reviews/sprint-001-cp3-astra.md), brief
[reviews/sprint-001-cp3-brief.md](reviews/sprint-001-cp3-brief.md)), except
the §9.1 sentence, which is the overseer's. No number changed. ref-6 is
frozen as `drafts/reference-config-v6.md`; ruleset v7 as
`../ruleset/drafts/ruleset-v7.md`.

| Ruling | Where | Change |
| --- | --- | --- |
| S1 | ref §4.4 | Tangential sight is clear: only passing through an interior blocks a sight line. |
| S2 | ref §2.1 | A pad is recorded open only when it is seen open (any point of its former disc in one sensor's range and arc); the last closed observation stands until then. Replaces "Seeing the pad open or its location subsequently clear establishes that the obstacle is gone." |
| S3 | ruleset §6.1 | Observed launch pads include the team's own. |
| T1 | ruleset §10.1 | One ordinary sensing pass per tick, in step 2; step 7 records events for the next observation step and senses nothing. |
| T2 | ruleset §6.2 | The friendly report: an active unit reports position, heading, velocity, IP, energy and protection. The stunned-unit restriction (§7, [Ken]) is unchanged. |
| T3 | ruleset §2 | A team knows the number of participating teams, its gate's inward heading and its pads and schedule, and nothing that identifies the field. |
| T4 | ref §6 | Isolation is an manager obligation in pre-league. |
| M6 | ref §6 | A non-finite movement command becomes target speed zero, turn zero, one fault, ordinary braking; no scoring penalty in pre-league. |
| §10.2 | ruleset §10.2 | Aligned with O1 (ref §5). |
| Overlap | ref §9.1 | No two static obstacles overlap in positive area; the validator checks it. |
| Team labels | ruleset §6.1 | Checkpoint 4 ([reviews/sprint-001-cp4-astra.md](reviews/sprint-001-cp4-astra.md), brief [reviews/sprint-001-cp4-brief.md](reviews/sprint-001-cp4-brief.md)): a team is label 0 to itself; enemies are numbered in order of first discovery, same-tick ties by least observed `(x, y, kind)`, a unit centre before a gate corner. Still ruleset draft v8. Astra's controller replay-state contract went into the `Controller` trait's documentation, not the rules. |

### From ref-5 (sprint 001 checkpoint 2)

From sprint 001 checkpoint 2, ruling O1, agreed by Claude and Astra and not
yet ruled on by Ken. The text is Astra's
([reviews/sprint-001-cp2-astra.md](reviews/sprint-001-cp2-astra.md), brief
[reviews/sprint-001-cp2-brief.md](reviews/sprint-001-cp2-brief.md)). No
number changed. ref-5 is frozen as `drafts/reference-config-v5.md`.

| Ruling | Change |
| --- | --- |
| O1 | In a collision, only a unit whose own velocity points toward the other unit stops; a unit moving away or tangentially keeps its velocity, and no unit imparts motion to another. A rear-end contact stops the rear unit only; head-on stops both (§5). |

### From ref-4 (sprint 001 checkpoint 1)

From sprint 001 checkpoint 1, rulings A1 to A5, agreed by Claude and Astra
and not yet ruled on by Ken. The text is Astra's
([reviews/sprint-001-cp1-astra.md](reviews/sprint-001-cp1-astra.md), brief
[reviews/sprint-001-cp1-brief.md](reviews/sprint-001-cp1-brief.md)). No
number changed.

| Ruling | Change |
| --- | --- |
| A1 | A roster holds at least one unit (ruleset v7 §3.1). |
| A2 | Check 1 is every pad to every pad for the largest chassis disc, tangential contact allowed, a gate centre standing for its pads; V0 demonstrates it on the validator's 1 m grid (§9.1). |
| A3 | Check 2: overlap means positive shared area (§9.1). |
| A4 | V0 gate areas are axis-aligned with one of four inward headings (§9.1). |
| A5 | Well-formedness paragraph before the four checks (§9.1). |

### From ref-3 (Astra round 4)

| Astra point | Change |
| --- | --- |
| H1, H2 | A closed launch pad acts as an obstacle but is not a static obstacle: no discovery grid, no validity check, a temporary observation. Lob and timing cases stated (§2.1, §9.1). |
| H3, H4 | A block is discovered only through a visible point on the obstacle's real outer boundary, so a wall cannot be seen through from one side. Blocks carry a team-local obstacle identity and nothing about the rest (§4.4). |
| H5 | Recovery wording confirmed. No change required. |
| H6, H7 | Mode table reworded as intended behaviour; order data is four 32-bit words (§6). |
| H8, H9 | Markers in §12 and §13 separate what Ken required from what the council recommends. |
| C7, C8 | Astra's positions recorded (§11). |
| H10 | Ruleset v6 distinguishes permanent obstacle blocks from temporary launch-pad observations, clarifies the mode recommendation and deferred beam experiment, and records the deployment validity result (§§6, 8, 11.2, 12). |
| J1 to J3 (round 5) | Wording only: the closed-pad observation bound stated for every valid field, the shared-boundary rule generalised, this table completed. Astra answered AGREED on ref-4. |

### From ref-2 (Ken's notes)

| Note | Change |
| --- | --- |
| §2.1 pads | Reserved pads become launch pads: visible, recognisable obstacles with an opaque force field (§2.1). |
| §2.1 formations | Held for later (§13). |
| §4.4 obstacles | Discovered a block at a time on a 40 m grid (§4.4). |
| §4.5 beam miss | Unchanged for V0; question C7 (§11), lever held (§13). |
| §4.6 dug-in mortars | Held for later (§13). |
| §4.7 recovery | Reworded: R1 and R2 are different parts; three reboots at most, stated. Price question C8 (§11). |
| §6 modes | Five named modes with stated meanings, eleven team-defined, four numbers of order data (§6). |
| Viewer | Viewport with pan and zoom; mockups first (§12, docs/look.md). |
| Code blocks | Tagged `text`. |
| Rulings | Compute exception, protected flag and gate discovery marked accepted. |

### From draft v2 (Astra round 3)

G1: the lob measurement in §9.6 uses an optional annotation on the request,
since the simulator cannot infer what a controller was aiming at. G2: the F9
row below. No mechanic or number changed, and Astra's AGREED covers both.

### From draft v1 (Astra round 2)

| Astra point | Change |
| --- | --- |
| F1, F2 | Validity check 3 restated and its figures corrected: measured from the nearest pad, target radius and lob scatter and blast added to reach, tick zero counted as a movement step. Earliest impact is tick 52. The claim about the fastest B3 design is removed. |
| F3 | Touching units can separate; stun and reboot set speed to zero (§5). |
| F4 | Protection is a flag on an active unit, not a fourth state (§2.1). |
| F5 | Beam ties: obstacles first, and an unresolved tie is no hit and no foul (§4.5). |
| F6 | Gate discovery reveals nothing but the rectangle and team; visibility rule (§4.4). |
| F7 | The scout's 160 m is something it attempts, not a guarantee (§8.1). |
| F8 | Isolation wording; pad orders written out (§6, §9.1). |
| F9 | The example designs and roster totals were verified unchanged. The additional reference opponents supplement those required by ruleset §9.5. |
| F10 | Intents 4, 6 and 7 reworded (§10). |
| F11 | Tournament measurements made unambiguous (§9.6). |

### From draft v0 (Astra round 1)

| Astra point | Change |
| --- | --- |
| E1 | Deployment interval 10 → 2 ticks. The 650 m gate-spacing check is replaced by an earliest-impact check (§9.1). |
| E2 | Reserved pads, pad order, spawn state and the exact protection rule (§2.1, §9.1). |
| E3 | Movement is one ordered procedure, with collision and out-of-energy outcomes (§5). |
| E4 | Beam, sensor, obstacle and gate geometry defined; boundaries inclusive; protected units observable (§1, §2.1, §4.4, §4.5). |
| E5 | Scatter distribution and aim-point legality (§4.6). |
| E6 | The scout has mass and thrust like anything else, its own two orders and a stated fixed behaviour (§8.1). |
| E7 | Pre-league compute exception stated; coach timing and default orders (§6). |
| E8 | Emitters independent, same-tick fire allowed, cooldown timing (§4.8, §4.9). |
| E9 | Rounding rule; table shows 94.5% (§4.5, §7). |
| E10–E12, E15 | Reference opponents and what to record (§9.5, §9.6). |
| E13, intents | Intents 1, 4, 6, 7 and 8 reworded to what the numbers deliver (§10). |
| E14 | Timers unchanged; reboot figures recorded (§9.6). |
| E16 | Scale unchanged; viewer notes (§12). |
