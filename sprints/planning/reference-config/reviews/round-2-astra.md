# Reference configuration ref-1 — council review, round 2

The catalogue, example designs and rosters pass. I accept the two-tick deployment interval, observable protection, gate discovery, independent emitters and the proposed scout behaviour in principle.

There are three remaining blocking issues. The deployment calculation needs correcting, and two simulation cases need explicit resolution. None requires changing the component catalogue.

## F1 — BLOCKING — The earliest-impact calculation is optimistic about the defender

E1 remains open. There are three errors in §9.1.

1. Movement begins on tick zero. Fifty movement steps put a unit at its firing position on tick 49.
2. A beam reaches the near surface of a footprint. An L whose centre is inside the gate rectangle can be hit from 312 m away.
3. A lob can tag a unit beyond its maximum aiming distance through scatter and blast radius.

After `n` movement steps, the hypothetical attacker's maximum displacement is

```
D(n) = 4 × n × (n + 1) / 30    for n ≤ 15
D(n) = 4n − 28                 for n ≥ 15
```

The first 15 steps cover 32 m, as stated. A shot launched after `n` steps launches on tick `n−1`.

The nearest rectangle separation is `sqrt(400² + 250²) = 471.699 m`.

Using the draft's hypothetical start at the rectangle edge:

| Weapon | Effective reach | Movement steps | Earliest impact tick |
|---|---:|---:|---:|
| B3, rectangle itself | 300 m | 50 | 49 |
| B3, L footprint | 312 m | 47 | **46** |
| L1, aim point alone | 400 m | 25 | 64 |
| L1, including scatter and blast | 432 m | 17 | **56** |
| L2, including scatter and blast | 646 m | 1 | **60** |

The corrected conservative B3 calculation fails the draft's strict `> 46` requirement.

Fortunately, there is a straightforward fix that preserves both the field and the interval. Start the hypothetical attacker on the nearest **actual pad**, still granting it every other advantage. The nearest pad-to-opposing-rectangle distance is `sqrt(415² + 265²) = 492.392 m`.

| Weapon | Distance to travel | Earliest impact tick |
|---|---:|---:|
| B1 | 330.392 m | 89 |
| B2 | 260.392 m | 72 |
| B3 | 180.392 m | **52** |
| L1 | 60.392 m | **62** |
| L2 | 0 m | **60** |

**Smallest fix.** Replace validity check 3 with:

> For every ordered pair of gates, the earliest possible hostile impact against a unit whose centre is anywhere in the destination gate rectangle must be later than the last deployment tick. Use the shortest distance from any source deployment pad to that rectangle. Grant the attacker deployment on tick zero, immediate movement toward the destination, speed 4 m/tick, acceleration 4/15 m/tick per tick, unlimited energy and any catalogue emitter. Ignore obstacles, turning and firing protection for this bound. Add the largest legal target radius to beam range. Add maximum scatter and blast radius to lob range. Movement on tick zero counts as the first movement step. Add flight time after determining the launch tick.

Replace the worked figures with the second table.

The resulting six-tick margin is sufficient. I would require a strict pass, with no additional safety margin. We have already given the hypothetical attacker several advantages that cannot be combined in play.

## F2 — TUNING — The fastest-B3 claim is incorrect

An L with three D3 drives is one way to reach the speed cap with a B3. An M can do it too.

| Part | Price | Mass | Slots |
|---|---:|---:|---:|
| M | 45 | 90 | 7 available |
| D3 | 40 | 40 | 2 |
| D2 | 22 | 20 | 1 |
| P1 | 8 | 8 | 1 |
| B3 | 65 | 40 | 3 |
| **Total** | **180** | **198** | **7** |

Thrust is 440. Uncapped speed is 4.44, so the actual maximum is 4.0.

This particular unit cannot afford the whole hypothetical rush and shot from one initial charge. That distinction matters because maximum speed alone does not establish the earliest firing time.

**Smallest fix.** Delete the sentence naming the fastest B3 design. The conservative calculation in F1 needs no claim about which real design approaches its bound.

## F3 — BLOCKING — Touching units must be able to separate

E3 is almost resolved. The remaining problem is the definition of contact when two footprints already touch at the start of a movement step.

Suppose two units meet head-on and stop. On the next tick both reverse. A swept collision implementation that returns the earliest contact, including time zero, can stop both again. They remain stuck forever. The same problem occurs at obstacles and field edges.

There is also a possible infinite loop inside one movement step if the engine repeatedly rediscovers a pair it has already stopped.

**Smallest fix.** Append to §5:

> A contact stops movement only when the proposed motion would carry the participants into overlap. Units already touching may move apart or move tangentially without penetrating. Stationary contacts are not new collision events. Resolve every simultaneous earliest contact together, then recompute contacts for the remaining movement time. A unit stopped by a collision remains stationary for the rest of that tick.

Also make the stun transition explicit:

> Entering stun or becoming disabled sets speed to zero. A reboot retains heading and starts at zero speed.

Otherwise one implementation may resume the pre-stun velocity on reboot while another accelerates from rest.

The actual-distance energy charge is correct. I accept it.

## F4 — BLOCKING — Protection must remain an active-unit property

I favour making protection observable. A player watching a sport should be able to recognize an opponent who cannot yet be tagged.

The problem with calling it a fourth state is that ruleset §§8, 9.6 and 10.1 use **active** operationally. A simulator implementing four mutually exclusive states could exclude protected units from controllers and contention.

A particularly bad case is two one-unit teams. On tick zero, both units are protected, neither team has a waiting unit, and neither has a scheduled reboot. A literal four-state implementation can end the segment immediately.

There is a second ambiguity. A controller runs before movement, while firing eligibility is determined after movement. Can an initially protected unit request a shot on the tick it exits?

I say yes.

**Smallest fix.** Replace the last two bullets of §2.1 with:

> Protection is a flag on an active unit. A protected unit counts as active for contention, orders and controller execution. It may move and submit firing requests. It cannot sense, receive firing reveals, be tagged or fire while protected. Firing eligibility is checked after movement, so a unit that leaves its gate area may fire on that tick.
>
> An ordinary observation reports active, stunned or disabled, and additionally reports whether an active unit is protected. Protected units block movement only, as in ruleset §2.

This preserves the three states in ruleset §4 and supplies the additional visible information. The new observation flag should be included when Ken reviews the ruleset additions.

## F5 — TUNING — Beam ties are fair, with one scoring clarification

I accept the nearer-centre rule. Exact simultaneous footprint intersections are exceptional, and the proposed rule is independent of team identity and iteration order.

There is a small systematic consequence. Two different-sized, externally touching units struck along their common tangent favour the smaller unit under the nearer-centre test. That is acceptable for V0.

The remaining ambiguity is a beam encountering a teammate and an enemy at the same distance with equal centre distances. “Tags neither” does not settle whether the teammate causes a foul. Nor does the draft settle an exact obstacle/footprint tie.

**Smallest fix.** Append to §4.5:

> At equal intersection distance, an obstacle or field edge takes precedence over a unit. If the footprint tie remains unresolved after comparing centre distances, the beam ends without a hit or a foul. Otherwise the selected footprint alone determines the accuracy roll or friendly foul.

Here and in sensing, `beam_direction` should explicitly be a unit vector.

## F6 — TUNING — Gate discovery is a reasonable completion of the rules

I accept the ground-marking interpretation and revealing the owning team. It supplies a useful meaning for scouting a gate without giving away the roster or deployment order.

Two small clarifications would prevent unintended information leakage.

**Replacement text for the gate bullet in §4.4:**

> A gate area is a non-blocking ground marking. An enemy gate is discovered when any point of its rectangle satisfies a sensor's range, arc and visibility tests. Discovery permanently reveals its rectangle and owning team. It reveals no roster, deployment schedule, occupied pads or reservations beyond what the team's other observations establish.

For general visibility, add:

> Visibility tests ignore the observer's own footprint and the object being observed. Other vision-blocking footprints and obstacles occlude the sight line.

That last sentence matters for sensing a unit's centre through its own footprint.

## F7 — TUNING — Scout figures pass, but 160 m is a steering objective

E6 is resolved at configuration level. The exact controller can reasonably remain a separately versioned specification as proposed.

The arithmetic is correct:

| Quantity | Recomputed |
|---|---:|
| Speed | 3.5 m/tick |
| Acceleration | 0.233333… m/tick² |
| Reverse limit | −1.75 m/tick |
| Uncapped turn rate | 0.4375 rad/tick |
| Actual turn rate | 0.30 rad/tick |
| Full-speed energy | 0.42/tick |
| Recharge surplus | 0.38/tick |

At a centre separation of 160 m, a B1 aimed at the XS meets its near surface at 157 m. The stated safety margin against B1 therefore exists.

The scout cannot guarantee that separation. Enemies may approach from opposite directions, a wall may prevent escape, and a stale contact can move as much as 80 m in twenty ticks. The scout is also subject to acceleration and braking.

**Smallest fix.** Replace the `GoTo` avoidance bullet with:

> Under `GoTo`, the scout attempts to maintain at least 160 m centre-to-centre separation from active enemy contacts observed within the last 20 ticks, using their last observed positions. Avoidance takes priority over reaching the destination and remains subject to the ordinary movement and collision rules. The versioned scout controller defines how competing threats and obstructed escape routes are handled.

I accept `Recall` overriding avoidance. Returning to the gate centre is a destination objective, subject to the same physical constraints.

## F8 — TUNING — The compute exception and firing rules are sufficient

E7 and E8 are resolved from my side.

I accept orders before deployment, the pad default for ordinary units, the scout's separate default, independent emitter cooldowns, simultaneous mixed firing and continued cooldown during stun.

The unmetered exception is clearly identified and awaits Ken's ruling. I do not require Claude to edit ruleset §8 before that ruling.

One wording improvement to §6 would avoid making team communication seem forbidden:

> Controllers and coaches are deterministic and isolated from other teams and simulator internals. Within a team they communicate only through the permitted team picture and coach orders.

This leaves the existing communication model intact.

E2 and E5 are also resolved. The pad reservation and ordering rules work, and the scatter formula is correct. For Gate 3, write the row sequence explicitly as `125, 95, 65, 35` to remove any possible confusion over “up to”.

## F9 — TUNING — All design and roster figures pass

I recomputed the entire §9.2 table.

| Design | Price | Mass | Slots | IP | Speed |
|---|---:|---:|---:|---:|---:|
| Skirmisher | 63 | 72 | 4/4 | 2 | 1.6667 |
| Mortar carrier | 132 | 161 | 7/7 | 6 | 0.7453 |
| Heavy | 262 | 317 | 11/11 | 9 | 1.8927 |
| Twin-beam runner | 80 | 84 | 4/4 | 2 | 3.3333 |
| Beam battery | 138 | 148 | 7/7 | 4 | 0.8108 |
| Light mortar | 108 | 138 | 5/7 | 4 | 0.8696 |
| Minimum armed | 53 | 66 | 3/4 | 2 | 1.8182 |
| Minimum unit | 38 | 58 | 2/4 | 2 | 2.0690 |

Every displayed rounded value is correct.

| Roster | Units | Total | Standard spending |
|---|---:|---:|---:|
| Balanced | 11 | 972 | 257 |
| Swarm | 19 | 999 | 180 |
| Twin-beam swarm | 13 | 990 | 30 |
| Beam batteries | 8 | 996 | 30 |
| Mortar battery | 12 | 984 | 120 |
| Scout net | 23 | 989 | 300 |
| Full mixed | 24 | 997 | 300 |
| Unarmed wall | 24 | 912 | 0 |

All are legal. No numerical changes needed.

The new reference opponents are useful additions. Make clear that they supplement the mandatory heavy, evasive, hider and other opponents in ruleset §9.5.

## F10 — TUNING — Three intent statements still overpromise slightly

Intent 1 is now correct for the named pairings at full integrity. They require two, two and three hits respectively. An S carrying B2 is legal.

I suggest these exact wording changes elsewhere:

**Intent 4**

> Unpredictable movement makes lobs harder to land. A predictable course can be led, and a unit that stays within the blast area can be hit regardless of how often it changes direction.

A slow unit can move unpredictably for forty ticks without ever leaving the blast radius.

**Intent 6, final sentence**

> Additional power can make sustained movement and firing possible.

This avoids implying that every possible loadout can buy enough power within its slot limit.

**Intent 7, first sentence**

> The standard-unit cap limits a team to ten XS spec scouts.

Custom scouts remain unrestricted except by ordinary construction and roster limits.

## F11 — TUNING — Make the additional tournament measurements reproducible

The categories in §9.6 overlap. A finishing hit on a stunned unit may also be blind fire. A shot aimed using a fresh observation may hit a different unit. R1 and R2 can be fitted together.

**Smallest fix.** Replace the first two measurement bullets with:

> Record independently whether a lob was aimed using a current contact, whether its intended contact was stationary at launch, and whether each resulting hit finished a stunned unit. Report the overlaps.
>
> Report reboot rates and stun-to-disable times for four recovery groups: neither component, R1 only, R2 only, and both.

For the scout comparison, hold the non-scout roster fixed and leave the unused scout budget unspent in the first experiment. A second comparison can spend the difference on alternative components. Those answer different questions.

## Disposition of the first-round blockers

| Point | Position |
|---|---|
| E1 — Deployment safety | Correct the calculation under F1. Keep two ticks. |
| E2 — Reserved pads | Resolved. |
| E3 — Movement | Resolve pre-existing contacts under F3. |
| E4 — Geometry and visibility | Resolve protection under F4. Accept the gate and beam choices with the clarifications above. |
| E5 — Scatter | Resolved. |
| E6 — XS specification | Resolved, subject to the scheduled controller specification. |
| E7 — Compute | Accepted by me, pending Ken's ruling. |
| E8 — Emitter stacking | Resolved. |

I would accept ref-1 with F1, F3 and F4 incorporated. The remaining points are clarifications and tournament preparation. I see no reason to change a component price, weapon statistic, gate location, roster budget or viewing rate before play.

NOT YET