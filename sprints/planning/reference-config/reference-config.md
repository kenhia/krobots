# krobots reference configuration — draft v0

Status: rough draft by Claude, 2026-12-18. Ken has not seen it and Astra has
not reviewed it. Everything here is **[proposed]**.

This is the companion the ruleset requires
([ruleset §10.4](../ruleset/ruleset.md)): one complete, runnable set of
numbers. The ruleset says how the game works; this says how big everything
is. Rules version: draft-5. Configuration version: ref-0.

None of these numbers is balanced. They are chosen so that the trade-offs
point the right way and a first build has something to run. Section 9 lists
what each number was meant to achieve, so testing can tell a wrong number
from a wrong idea.

## 1. Units of measure

| Quantity | Unit |
| --- | --- |
| Distance | metre (m) |
| Time | tick. The viewer plays 20 ticks a second at normal speed. |
| Speed | metres per tick |
| Angle | radian; 0 points along +x, angles grow anticlockwise |
| Money | credit (cr) |

A 6000-tick segment is five minutes of viewing at normal speed.

## 2. Match parameters

| Parameter | Value |
| --- | --- |
| Team budget | 1000 cr |
| Standard-unit cap | 300 cr (30%) |
| Max units per roster | 24 |
| Segment length | 6000 ticks |
| Coach period | every 20 ticks |
| Deployment interval | 10 ticks between units |
| Deployment protection | until the unit leaves the gate area, or 60 ticks, whichever is first |
| Reboot time | 150 ticks |
| Stun grace | 60 ticks (`ceil(0.4 × reboot time)`) |
| IP on reboot | `max(1, ceil(full IP ÷ 2))` |
| Hit / stun share of a life's value | 40% / 10% |
| Beam foul multiplier | 1.5 |
| Last-team-standing bonus | `min(1000, 2 × H)` |
| Arena broadcast | 4 × 4 grid; ticks 600, 1200 … 4200; then every 100 from tick 4500 |

## 3. Chassis

| Chassis | Price | Radius | Mass | Base IP | Slots |
| --- | ---: | ---: | ---: | ---: | ---: |
| XS | spec scout only (§7.1) | 3 m | — | 1 | — |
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

Several drives add their thrust.

### 4.2 Armor

| Armor | Price | Mass | Slots | IP |
| --- | ---: | ---: | ---: | ---: |
| Plate | 12 | 15 | 1 | +2 |

Plates stack without limit other than slots.

### 4.3 Power

| Power | Price | Mass | Slots | Capacity | Recharge per tick |
| --- | ---: | ---: | ---: | ---: | ---: |
| P1 | 8 | 8 | 1 | 100 | 0.5 |
| P2 | 20 | 16 | 2 | 250 | 1.2 |
| P3 | 40 | 30 | 3 | 600 | 2.5 |

Several power components add capacity and recharge. Units start a segment
full.

### 4.4 Sensors

| Sensor | Price | Mass | Slots | Range | Arc |
| --- | ---: | ---: | ---: | ---: | ---: |
| Proximity (standard package) | free | 0 | 0 | 40 m | 360° |
| S1 | 10 | 6 | 1 | 160 m | 120° |
| S2 | 25 | 12 | 2 | 260 m | 120° |
| S3 mast | 45 | 20 | 3 | 220 m | 360° |

A sensor is fixed to the hull. Its arc is centred on a mount bearing chosen
when the unit is built: front, left, right or rear. Several sensors cover the
union of their arcs.

### 4.5 Beam emitters

| Beam | Price | Mass | Slots | Power | Range | Cooldown | Energy | Reveal radius |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| B1 | 15 | 8 | 1 | 1 | 150 m | 20 | 8 | 200 m |
| B2 | 35 | 20 | 2 | 2 | 220 m | 30 | 18 | 250 m |
| B3 | 65 | 40 | 3 | 3 | 300 m | 45 | 35 | 300 m |

A beam may be fired in any direction; there is no turret arc or turning time
in this configuration.

**Hit probability** against the first enemy the beam meets, at distance `d`,
with radius `r` and speed across the beam `vt`:

```
p = 0.9 × (r ÷ 8) × (1 − 0.6 × d ÷ range) ÷ (1 + vt ÷ 2)
p is then held between 0.05 and 0.95
```

| Target | At half range | Chance |
| --- | --- | ---: |
| M chassis, standing still | | 63% |
| L chassis, standing still | | 94% |
| S chassis, standing still | | 39% |
| S chassis, crossing at 3 m/tick | | 16% |
| XS scout, crossing at 3.5 m/tick | | 9% |

### 4.6 Lob emitters

| Lob | Price | Mass | Slots | Power | Min range | Max range | Flight | Blast radius | Cooldown | Energy | Reveal radius |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| L1 mortar | 45 | 30 | 3 | 2 | 120 m | 400 m | 40 ticks | 20 m | 80 | 40 | 500 m |
| L2 howitzer | 85 | 60 | 5 | 3 | 200 m | 600 m | 60 ticks | 28 m | 120 | 70 | 700 m |

- A lob lands at its aim point plus a random scatter of up to 3% of the
  distance fired (12 m at 400 m).
- Every unit whose centre is inside the blast radius takes the full power.
  There is no roll.

### 4.7 Recovery

| Recovery | Price | Mass | Slots | Effect | Limit |
| --- | ---: | ---: | ---: | --- | --- |
| R1 spare boot | 15 | 5 | 1 | +1 reboot | 2 per unit |
| R2 fast boot | 15 | 5 | 1 | reboot time × 0.6 (90 ticks; grace 36) | 1 per unit |

## 5. Movement and energy

`M` is the unit's total mass and `T` its total thrust.

| Quantity | Formula |
| --- | --- |
| Top speed | `min(4.0, 2.0 × T ÷ M)` m/tick |
| Acceleration and braking | top speed ÷ 15, per tick |
| Reverse | up to half top speed |
| Turn rate | `min(0.30, 0.25 × T ÷ M)` rad/tick |
| Energy to move | `0.004 × M × speed` per tick |

A unit commands a target speed and a turn rate each tick. When it cannot
afford the energy for the speed it asked for, it gets the fastest speed it can
afford.

Top speed and energy pull against each other on purpose. A light scout can
sprint at twice the speed its power plant can sustain, and then has to slow
down.

## 6. Controller limits

- Each tick a unit controller gives one movement command and an ordered list
  of firing requests, at most one per emitter.
- A coach order per unit is: a mode (scout, hold, attack, escort, retreat), a
  waypoint, and optionally a target contact or point.
- Compute allowances are not set here. They depend on the controller design
  (ruleset §8). The proposal on the table for the pre-league build is no
  metering at all, since every team is written in-house.

## 7. Standard units

### 7.1 XS spec scout

| | |
| --- | --- |
| Price | 30 cr |
| Radius, mass | 3 m, 30 |
| Top speed | 3.5 m/tick |
| Turn rate | 0.30 rad/tick |
| Sensor | 200 m, 360° |
| IP | 1 |
| Reboots | 1 |
| Energy | capacity 120, recharge 0.8 per tick |
| Emitter | none |
| Controller | league code: goes to the coach's destination, avoids obstacles, turns away from enemies it can see, comes back on recall |

At a sprint it spends 0.42 energy a tick and recharges 0.8, so unlike custom
scouts it never runs dry. That is part of what the fixed price buys.

### 7.2 Standard beam unit: the Trooper

| Part | Price | Mass | Slots |
| --- | ---: | ---: | ---: |
| M chassis | 45 | 90 | (7) |
| D2 | 22 | 20 | 1 |
| P2 | 20 | 16 | 2 |
| B2 | 35 | 20 | 2 |
| S1, front | 10 | 6 | 1 |
| Plate | 12 | 15 | 1 |
| **Total** | **144** | **167** | **7** |

Price after the 5% discount: **137 cr**. IP 6, top speed 1.68 m/tick, turn
rate 0.21 rad/tick. It runs the team's own controller.

The 300 cr cap buys, for example, two Troopers, or ten scouts, or one Trooper
and five scouts.

## 8. Example field and rosters

### 8.1 Field "Crossroads"

1400 m × 900 m, origin top left, for two or three teams. A broadcast cell is
350 m × 225 m.

**Gate areas** are 180 m × 120 m rectangles holding 24 deployment pads in a
6 × 4 grid of 30 m cells. Units are placed on pads in deployment order,
starting with the row nearest the middle of the field.

| Gate | Centre |
| --- | --- |
| 1 | (120, 450) |
| 2 | (1280, 450) |
| 3 | (700, 80) |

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
2. No obstacle overlaps a gate area.
3. Gate centres are at least 650 m apart. A full roster is on the field and
   out of protection by tick 290; at the 2.1 m/tick or so of a fast armed
   unit, 650 m takes longer than that, so nobody is tagged while still
   deploying.
4. The field diagonal is at least twice the longest lob range.

Crossroads passes: the closest gates (1 and 3, 2 and 3) are 688 m apart, and
the diagonal is 1664 m against a 600 m howitzer.

### 8.2 Custom designs used by the example rosters

| Design | Parts | Price | Mass | IP | Top speed |
| --- | --- | ---: | ---: | ---: | ---: |
| Skirmisher | S, D1, P1, B1, S1 front | 63 | 72 | 2 | 1.67 |
| Mortar carrier | M, D1, P2, L1, Plate | 132 | 161 | 6 | 0.75 |
| Heavy | L, D3, P3, B3, S2 front, Plate | 262 | 317 | 9 | 1.89 |

### 8.3 Roster "Balanced"

| Unit | Count | Each | Total |
| --- | ---: | ---: | ---: |
| XS scout | 4 | 30 | 120 |
| Trooper | 1 | 137 | 137 |
| Skirmisher | 3 | 63 | 189 |
| Mortar carrier | 2 | 132 | 264 |
| Heavy | 1 | 262 | 262 |
| **11 units** | | | **972** |

Standard units: 257 of the 300 allowed.

### 8.4 Roster "Swarm"

| Unit | Count | Each | Total |
| --- | ---: | ---: | ---: |
| XS scout | 6 | 30 | 180 |
| Skirmisher | 13 | 63 | 819 |
| **19 units** | | | **999** |

Standard units: 180 of the 300 allowed.

## 9. What the numbers are meant to do

If play shows one of these is false, the number is wrong. If it is true and
the game is still bad, the idea is wrong.

1. **No weapon one-shots a full unit of its own weight class.** A B2 stuns an
   S chassis in one hit, an M with a plate in three, the Heavy in five.
2. **Small and fast is hard to hit; big is easy.** See the table in §4.5.
3. **Beams outrange the sensors of the unit carrying them** at the top end
   (B3 reaches 300 m, S2 sees 260 m), so heavy shooters want a spotter.
4. **Lobs miss anything that keeps moving.** A unit at 1.7 m/tick leaves a
   20 m blast in 12 ticks; a mortar round is in the air for 40. Lobs are for
   slow units, units holding a position, and stunned units.
5. **A mortar can be timed onto a stunned unit.** Stun grace is 60 ticks and
   mortar flight is 40, so a team that sees a stun can land the finishing
   round just after grace ends, if it has a mortar in range and nobody moves
   the fight.
6. **Nobody can run and shoot flat out.** A Trooper at top speed spends 1.12
   energy a tick against 1.2 recharged; firing its B2 as fast as it can costs
   another 0.6.
7. **The cap stops scout spam.** Ten scouts is the most a team can field.
8. **The cheapest armed unit costs 53 cr** (S, D1, P1, B1), so a maximum
   swarm is 18 armed units, not 24. The cheapest legal unit of any kind is
   38 cr; 24 of those is an unarmed wall for 912 cr, which the reference
   opponents should include.

## 10. Questions for the council

- **C1** Beams fire in any direction with no turret arc. Simpler, and it
  makes heading matter only for sensors. Should a beam have a firing arc
  around the hull's heading instead?
- **C2** Is lob scatter (3% of distance) worth having, or should a lob land
  exactly where it is aimed?
- **C3** Sensor mount bearings (front, left, right, rear): useful design
  freedom, or one thing too many for a first build?
- **C4** The spec scout never runs out of energy and custom scouts do. Is
  that the right advantage to give the standard unit?
- **C5** Field scale. Units are 3 to 12 m in radius on a 1400 m field, so at
  one pixel per metre a scout is 6 pixels across. Units with character
  (docs/look.md) may want larger units, a smaller field, or a zoomed camera.
- **C6** Twenty ticks a second, five-minute segments: right for watching?
