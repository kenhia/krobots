# krobots reference configuration — ref-2

Status: **agreed by Claude and Astra, 2026-12-18; waiting for Ken.** Astra
reviewed it three times ([reviews/](reviews/)) and answered AGREED on this
text. Ken has not given notes or ruled on anything, so every number and
definition here is **[council]**: none is **[Ken]** or **[agreed]**. Earlier
drafts are in [drafts/](drafts/).

**Three things here go past ruleset v5 and need Ken's ruling:**

1. No compute metering in the pre-league build (§6), an exception to ruleset
   §8.
2. An observation shows whether an active unit is still under deployment
   protection (§2.1). Ruleset §4 lists what an observation shows and does not
   include it.
3. An enemy gate is discovered by sensing any part of its ground marking,
   which reveals the rectangle and whose it is (§4.4). Ruleset §2 says gates
   must be scouted without saying how.

Claude and Astra both recommend accepting all three. The six design
questions in §11 are also his to overrule.

This is the companion the ruleset requires
([ruleset §10.4](../ruleset/ruleset.md)): one complete, runnable set of
numbers and the definitions a simulator needs to use them. The ruleset says
how the game works; this says how big everything is. Rules version: draft-5.
Configuration version: ref-2.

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

### 2.1 Deployment

- A gate area holds 24 **pads** (§9.1). A roster's units take pads in the
  gate's pad order, in the deployment order the team set.
- A unit appears on its pad stationary, heading along the gate's inward
  direction, with full energy and every emitter ready.
- **Reserved pads.** Until its unit appears, each pad a roster is scheduled
  to use keeps a reserved disc of radius 12 m. No unit of any team may move
  into a reserved disc; a unit that would is stopped at its edge, as at an
  obstacle. The disc is released when the unit appears. Pads a roster does
  not use are never reserved. Reserved discs appear in no observation.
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
- An ordinary observation reports active, stunned or disabled, and also
  reports whether an active unit is protected. Protected units block movement
  only, as in ruleset §2. The protected flag in an observation is new here;
  ruleset §4 does not mention it.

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
- An **obstacle** is discovered when any point of it passes the same three
  tests for some sensor. Discovery reveals its whole geometry (ruleset §6.2)
  and is permanent.
- A **gate area** is a non-blocking ground marking. An enemy gate is
  discovered when any point of its rectangle satisfies a sensor's range, arc
  and visibility tests. Discovery permanently reveals its rectangle and
  owning team. It reveals no roster, deployment schedule, occupied pads or
  reservations beyond what the team's other observations establish. This is
  new here; ruleset §2 says gates must be scouted without saying how.
- **Visibility** tests ignore the observer's own footprint and the object
  being observed. Other vision-blocking footprints and obstacles occlude the
  sight line.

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

```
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

  ```
  ρ = 0.03 × launch_distance × sqrt(u)
  φ = 2π × v
  impact = aim + ρ × (cos φ, sin φ)
  ```

  That is uniform over a disc: 12 m radius at 400 m, 18 m at 600 m.
- The impact point may fall outside the field. It is not clamped or redrawn;
  the blast tags whatever units it covers.
- Every unit whose centre is within the blast radius of the impact point
  takes the full power. There is no roll.

### 4.7 Recovery

| Recovery | Price | Mass | Slots | Effect | Limit |
| --- | ---: | ---: | ---: | --- | --- |
| R1 spare boot | 15 | 5 | 1 | +1 reboot | 2 per unit |
| R2 fast boot | 15 | 5 | 1 | reboot time × 0.6 (90 ticks; grace 36) | 1 per unit |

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
   edge, an obstacle, a reserved pad or a blocking unit stops there and its
   speed becomes zero.
5. The velocity after this step is the one beam accuracy uses (§4.5).

Turning costs nothing, moving or not. Reverse costs the same as forward.

**Units colliding with each other.** All units move together. The engine
advances to the earliest contact in the tick, stops every unit taking part in
that contact where it is with speed zero, and continues with the rest until
the tick's movement is used up. No team or array order is involved.

A contact stops movement only when the proposed motion would carry the
participants into overlap. Units already touching may move apart or move
tangentially without penetrating. Stationary contacts are not new collision
events. Every simultaneous earliest contact is resolved together, then
contacts are recomputed for the remaining movement time. A unit stopped by a
collision remains stationary for the rest of that tick. The same holds for a
unit touching an obstacle, a reserved pad or the field edge.

Entering stun or becoming disabled sets speed to zero. A reboot keeps the
unit's heading and starts at zero speed.

Top speed and energy pull against each other for a fast design with a small
power plant: it can sprint faster than it can sustain, and then has to slow
down. A design that buys enough power can run indefinitely (§10, intent 6).

## 6. Controllers, coaches and orders

- **Coach.** Runs on tick 0 and every 20 ticks after. It may give an order to
  any unit on its roster, deployed or not; an order to a unit still waiting
  takes effect when it deploys. An order stands until replaced.
- **Order for a custom or Trooper unit:** a mode (scout, hold, attack,
  escort, retreat), a waypoint, and optionally a target contact or point.
  What a mode means is up to the team's own controller.
- **Default order.** A unit that has never been given one holds: mode `hold`,
  waypoint its own pad.
- **Unit controller.** Each tick it gives one movement command (target speed
  and turn) and an ordered list of firing requests, at most one per emitter.
- **Compute: pre-league exception.** Ruleset §8 requires a team compute
  allowance, a coach allowance and a stated share for the spec scout. For the
  pre-league build (ruleset §14.2) there is **no compute metering**, the
  scout included. Controllers and coaches are deterministic and isolated
  from other teams and from simulator internals. Within a team they
  communicate only through the permitted team picture and coach orders. Results from this build are labelled
  unmetered. This exception needs Ken's ruling; it was one of the open calls
  in the first-steps document.

## 7. Prices and rounding

A custom unit's price is the sum of its parts, a whole number. The Trooper's
catalogue price is fixed at **137 cr** (95% of 144 is 136.8, rounded to the
nearest credit). A future discounted design rounds the same way, halves up.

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

**Orders.** The scout takes its own two orders, not the modes in §6:

- `GoTo(point)`: travel to the point and stay there.
- `Recall`: return to the centre of its own gate area and stay there.

Its default order is `GoTo` its own pad.

**Fixed behaviour.**

- It routes around obstacles it has discovered and stops for ones it has not.
- Under `GoTo`, the scout attempts to maintain at least 160 m
  centre-to-centre separation from active enemy contacts observed within the
  last 20 ticks, using their last observed positions. Avoidance takes
  priority over reaching the destination and remains subject to the ordinary
  movement and collision rules. The versioned scout controller defines how
  competing threats and obstructed escape routes are handled. 160 m is
  outside B1 range and inside its own 200 m sensor.
- Under `Recall`, it does not keep away. It takes its route home, subject to
  the same movement and collision rules.
- The exact navigation and keep-away algorithm is a versioned part of the
  build (the scout controller specification), written and reviewed before
  any team is built against it. A team buys that behaviour with the unit, so
  its version is recorded with every result.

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

**Validity checks** for any field:

1. Every gate has a route to every other gate wide enough for an L chassis
   (24 m).
2. No obstacle overlaps a gate area, and gate areas do not overlap.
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
| Unarmed wall | 24 Minimum units | 912 | whether bodies alone are worth anything |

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

Ken has not ruled on any of these.

## 12. Notes for the viewer

From C5 and C6; these belong to [docs/look.md](../../../docs/look.md) once
accepted.

- A whole-field overview plus a zoomed view at about 2 to 3 pixels a metre,
  with the inset map. At one pixel a metre a scout is 6 pixels across, enough
  for a coloured moving mark and not for a silhouette.
- State lights and shot flashes are drawn at screen size, not field size.
- Nothing drawn for the spectator may suggest a larger footprint than the
  unit has.
- Playback: pause, single step, half speed, double speed, faster.

## 13. Changes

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
