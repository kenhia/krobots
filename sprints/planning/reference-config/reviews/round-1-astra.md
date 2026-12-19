# Reference configuration ref-0 — council review, round 1

The catalogue is a good starting point. Both example rosters are legal, the component arithmetic is sound, and I would be willing to play against these prices. The main problems are the deployment safety argument, several unresolved simulation choices, and two design intents that the numbers already disprove.

I would keep most of the numbers for the first tournament.

## Findings

### E1 — BLOCKING — The gate-spacing calculation does not establish deployment safety

§8.1 uses gate-centre distance, a supposed fast armed speed of 2.1 m/tick, and travel all the way to the opposing gate. All three assumptions favour the defender.

The actual distances on Crossroads are:

| Measurement | Distance |
|---|---:|
| Gate 1 to gate 2, centres | 1160 m |
| Gate 1 or 2 to gate 3, centres | 687.97 m |
| Nearest gate-area edges, 1 or 2 to 3 | 471.70 m |
| Nearest deployment pad centres, 1 or 2 to 3 | 513.13 m |
| Field diagonal | 1664.33 m |

Two counterexamples:

- **Artillery.** An L2 at `(775,125)` can hit `(1205,405)` from its starting pad. The distance is 513.13 m. It can fire when protection expires on tick 60 and land on tick 120. Maximum scatter is 15.39 m against a 28 m blast. A stationary unit on that pad whose protection has expired is guaranteed to be hit.
- **Ground rush.** An M with D3, P3 and B1 costs 140, weighs 168, uses six slots and runs at 3.57 m/tick indefinitely. From `(775,125)` through `(850,320)` to `(1205,405)` is a clear 574 m route. Even allowing acceleration, a stop and turn at the waypoint, and initial orientation, it can arrive in about 207 ticks. It can shoot sooner.

The last deployment is on tick 230. Its protection expires on tick 290. An opponent need not know a gate's location at the start for these opportunities to exist. Blind fire is legal, and repeated play on a fixed field makes guessing particularly easy.

**Smallest fix:** decide whether safe completion of deployment is actually required. I favour requiring it for the first configuration. Change the interval to **2 ticks**, putting the last unit down on tick 46. On Crossroads even a speed-4 unit accelerating from rest cannot bring a 300 m beam to bear on the nearest opposing gate area before then. An L2 cannot land that early either.

Replace the 650 m argument with an earliest-possible-hostile-impact check against the opposing gate area, including acceleration, weapon reach, scatter and flight time. Protection continues to work individually. Units voluntarily leaving their gate remain fair targets.

If early gate attacks are wanted, retain 10 ticks and explicitly accept them. The present claim that the field prevents them must go.

### E2 — BLOCKING — Deployment pads need an occupancy rule

Twenty-four pads with 30 m spacing fit twenty-four L chassis. That part works. Nothing prevents the first deployed unit from driving onto a later pad, or an enemy from occupying one before deployment finishes. Ruleset §2 guarantees that neither can prevent deployment.

“Row nearest the middle” also leaves the ordering ambiguous for gates 1 and 2, where the nearest line is a column of four.

**Smallest fix:**

- Reserve a radius-12 m disc at every scheduled, unused pad. No other footprint may enter it. Release it at deployment.
- Specify each gate's ordered list of pad centres, or order by inward depth, then a fixed transverse coordinate.
- Spawn stationary, heading along the gate's inward normal, emitters ready, batteries full.
- For deployment tick `D`, protection expires at the start of `D+60`, or during movement on the first tick the unit's centre leaves the rectangle. It cannot be regained.

Reserve only pads actually scheduled for that roster. Keep the reservation mechanism out of enemy observations.

### E3 — BLOCKING — Movement is not yet one reproducible operation

§5 provides limits but leaves several outcomes open. In particular, reverse movement must not generate energy, running out of energy must resolve against the braking limit, and a collision must have a defined cost and resulting velocity.

These choices affect dodging, hit probability and whether a unit can fire after approaching an obstacle.

**Smallest fix:** specify one integration convention. I suggest:

1. Clamp target speed to `[-vmax/2, vmax]` and turn command to the turn limit.
2. Apply the turn, then approach target speed by at most `vmax/15`.
3. Cap the resulting absolute speed at `energy/(0.004 × M)`, preserving sign. Energy limitation overrides braking.
4. Sweep along the new heading. Charge `0.004 × M × actual_distance_travelled`. A collision stops translation for the remainder of the tick and leaves speed zero.
5. Use the resulting velocity for beam accuracy. Turning in place is free.

With the top-left origin and positive anticlockwise angles, explicitly give the forward vector as `(cos θ, −sin θ)`.

The engine also needs a deterministic rule for simultaneous collision chains. Repeatedly advance to the earliest contact and stop all participants in that contact together.

### E4 — BLOCKING — Weapon and sensor geometry needs a few more definitions

Several reasonable implementations would produce different fights.

- Does beam range reach the target's centre or its near surface?
- Is `d` the distance to that surface or to the centre?
- Does `vt` mean absolute target transverse speed or relative shooter-target transverse speed?
- Can a long directional sensor lend its range to the entire arc of a shorter sensor?
- Can a team observe an enemy gate, and what constitutes discovering it?

**Smallest fix:** launch from the firing unit's centre, excluding its own footprint. Use first ray intersection for beam range and `d`, and `abs(cross(target_velocity, beam_unit_vector))` for `vt`. Resolve equal-distance intersections without team or collection-order priority.

Test each sensor's own range, arc and line of sight together. A target is sensed if any one sensor passes all three. Use target centres for ordinary unit observations and the nearest visible portion for obstacle discovery. State how gates become known under ruleset §2, including what geometry the observation supplies.

Define all range and arc boundaries as inclusive. State explicitly whether protected units are observable by others. Being transparent to beams and vision does not itself answer that question.

### E5 — BLOCKING — Lob scatter is underspecified

“Random scatter of up to 3%” does not define a distribution. Uniform radius, uniform area and a random point on the circumference all comply and produce different results.

The draft also leaves a scattered impact outside the field undefined.

**Smallest fix:** for independent uniform draws `u,v` in `[0,1)`, use

```
ρ = 0.03 × launch_distance × sqrt(u)
θ = 2π × v
impact = aim + ρ × (cos θ, sin θ)
```

Require an aim point inside the field and within the inclusive range limits, measured after movement. Let the actual impact fall outside the field without clamping or rerolling. Apply the ordinary blast disc wherever it intersects the field.

Derive both draws from the shot's stable event identity under ruleset §10.3.

### E6 — BLOCKING — The XS scout requires a complete construction and command contract

The XS has a speed stat where ruleset §3.1 says speed and turn derive from thrust and mass. It also lacks an explicit acceleration and reverse specification.

There is a simple way to make it fit the common model. Give it **mass 30 and thrust 52.5**. That yields 3.5 m/tick, a capped turn rate of 0.30, acceleration of 0.2333 m/tick² and reverse speed of 1.75 m/tick.

The controller also accepts recall in §7.1, but recall does not exist in §6's order vocabulary. “Turns away from enemies” is consequential behaviour for a sensor platform.

**Smallest fix:** give XS a separate `GoTo(point)` / `Recall` order type. Define recall as return to its own gate centre. Specify its default order and whether enemy avoidance overrides recall and navigation. Put the exact deterministic navigation and avoidance policy in the versioned controller design before the team-building trial.

A fixed controller is a substantial part of the product a team buys.

### E7 — BLOCKING — Settle the V0 compute exception explicitly

Ruleset §8 requires team-wide compute allowances, separate coach allowances and a stated scout share. Ref-0 §6 leaves those unanswered. The first-steps document proposes an exception.

I accept that proposal for the pre-league build. Rust traits with unrestricted computation are a sensible way to get to the first games.

**Smallest fix:** add an explicit pre-league exception to §8 and ref-0. No compute metering, including for XS, in this build. Controllers remain deterministic, isolated and restricted to the prescribed observations and commands. Results are labelled unmetered.

Also specify that coaches first run on tick zero, that orders persist, and what an unordered unit does. Protected units must be able to receive movement orders and drive out.

### E8 — BLOCKING — Define emitter stacking and cooldown timing explicitly

The ordered request list strongly suggests independent emitters, but §10.4 requires stacking rules, and this particular choice can decide the winning roster.

**Smallest fix:** allow repeated emitters up to the slot limit. Each has its own aim and cooldown. All may fire on the same tick if affordable, in request order for energy allocation. A shot on tick `t` with cooldown `C` is next available on `t+C`. Refused requests spend nothing and start no cooldown. Cooling continues during stun.

Make the same-tick rule apply to different weapon types as well.

### E9 — TUNING — The catalogue and roster arithmetic checks out

I recomputed the examples from their parts.

| Design | Price before discount | Mass | Slots | IP | Speed |
|---|---:|---:|---:|---:|---:|
| Trooper | 144 | 167 | 7/7 | 6 | 1.677 |
| Skirmisher | 63 | 72 | 4/4 | 2 | 1.667 |
| Mortar carrier | 132 | 161 | 7/7 | 6 | 0.745 |
| Heavy | 262 | 317 | 11/11 | 9 | 1.893 |

Trooper turn rate is 0.2096. Its discounted price is 136.8, so 137 is correct given nearest-credit rounding. State that rounding rule, or simply designate 137 as the fixed catalogue price.

Balanced totals 972 with 257 standard spending. Swarm totals 999 with 180 standard spending. Both are legal.

The five half-range accuracy examples give 63%, 94.5%, 39.375%, 15.75% and 8.591%. I would print 94.5% for L to avoid a rounding distraction.

The field diagonal, centre distances, broadcast cells, broadcast count, segment duration and reboot calculations check out. I also found clear routes for L chassis between all three gates.

**Smallest fix:** retain the catalogue and examples, and make the displayed rounding explicit.

### E10 — TUNING — My first bet is on a concentrated B1 swarm

I would enter this team against Balanced before entering the example Swarm.

| Design | Count | Each | Total |
|---|---:|---:|---:|
| S, D2, P1, B1, B1 | 12 | 80 | 960 |
| XS | 1 | 30 | 30 |
| **Total** | **13** | | **990** |

Each armed unit weighs 84, runs at 3.33 m/tick and carries two independent beams. It has only proximity sensing, so it needs shared contacts and must manage its approach carefully.

At 75 m, with both targets crossing at maximum speed:

- A B1 has about a **48.6%** chance against the example Heavy.
- The Heavy's B3 has about a **17.9%** chance against this S.
- Twenty-four unobstructed B1 shots would average 11.65 hits against a nine-IP Heavy. Three Heavies firing back would average 0.54 successful shots.

That is an illustrative close-range exchange, not a tournament prediction. The Heavy gets a range advantage, the swarm has to get there, and its own units obstruct shots and incur fouls.

Fixed-value scoring helps the swarm. Stun a Heavy and the team has already collected 131 credits. Lose one of these attackers to stun and the opponent collects 40. A Heavy's excess power against two IP buys no additional credit.

There is a second threat worth testing. An M with D1, P1 and five B1s costs 138. Seven plus one XS cost 996 and bring 35 beams to a stationary ambush.

**Smallest fix:** add both as reference opponents. Keep independent emitters for the first run. If concentrated cheap beams dominate across fields, test a per-unit launch limit or a rising price for repeated emitters before rewriting scoring.

### E11 — TUNING — Artillery has a strong guaranteed-hit niche

At maximum range, L1 scatters at most 12 m against a 20 m blast, and L2 at most 18 m against a 28 m blast. A stationary target at the aim point is always hit. So is a target that remains within 8 m or 10 m respectively of that point.

That makes artillery particularly effective against stunned units, traffic jams, fixed firing positions and clustered gate deployments.

A cheap M with D1, P1 and L1 costs **108**. Eight of them and four XS cost **984**. Each stationary mortar recharges exactly its shot cost between launches. Eight coordinated rounds every 80 ticks are quite feasible.

The reveal radii help opponents locate the battery, but do nothing to ensure they can reach it. Walls protect the shooter against beams. A battery can reposition after launch. Friendly-fire deductions discourage firing into a friendly melee, while distant enemy concentrations are nearly cost-free targets.

The other danger is predictable motion. A perfectly straight 1.7 m/tick target can be led by 68 m with L1. Scatter still guarantees a hit against that prediction if the target maintains course.

**Smallest fix:** fix deployment first. Retain the lob numbers and add the eight-mortar battery to the reference pool. Separate blind-fire credit, observed stationary-target credit and stunned-target finishes in the box score. Do not increase scatter until those results exist.

### E12 — TUNING — XS is probably a bargain, and the cap permits a substantial sensor network

For 30 credits a team gets a small, fast, indefinitely running 200 m all-round sensor, perfect team comms and a reboot. A custom S with D1, P1 and S1 costs 48, has a narrower and shorter sensor, and moves at 1.875 m/tick.

Ten XS plus thirteen minimum-price armed units cost **989**. That is a serious fighting roster with ten scouting platforms. The standard cap does not force a choice between extensive reconnaissance and substantial firepower.

The scouts are not free. Each disable pays 30, and exposing ten risks 300 credits. Their fixed avoidance policy might also make them frustrating spotters. Their low hit probability and shared observations nevertheless make them my strongest candidate for a compulsory purchase.

**Smallest fix:** trial 30 unchanged. Compare otherwise identical teams buying 0, 2, 5 and 10 scouts. If every competitive team wants the maximum, test 40 or 50 credits first.

### E13 — TUNING — Energy does not enforce the stated universal trade-off

Below the speed cap, full-speed movement costs exactly `0.008 × T` per tick. Mass cancels. Adding armor slows a unit without reducing its full-speed energy expenditure.

| Design | Movement | Continuous fire | Recharge | Sustainable together? |
|---|---:|---:|---:|---|
| Skirmisher | 0.48 | 0.40 | 0.50 | No |
| Trooper | 1.12 | 0.60 | 1.20 | No |
| Mortar carrier | 0.48 | 0.50 | 1.20 | **Yes** |
| Heavy | 2.40 | 0.778 | 2.50 | No |
| S, D1, P2, B1 | 0.48 | 0.40 | 1.20 | **Yes** |

The last design costs just 65. An M with D1, P3 and three B1s costs 140 and sustains movement and all three beams indefinitely.

Custom scouts can also run indefinitely. An S with D2, P2 and S1 costs 72 and sustains 3.41 m/tick.

The opposite extreme is an S with D3, P1 and B1. It reaches the speed cap of 4, spends 1.536 per tick moving and recharges 0.5. Once empty, continually requesting maximum movement consumes the whole recharge before firing is considered. A controller must deliberately slow or stop to save for a shot.

I found no individually unusable weapon. Even P1 can store enough energy for one L2 shot. Some simultaneous volleys cannot be afforded, which is a legitimate design constraint.

**Smallest fix:** change intent 6 to “Fast, heavily armed designs must budget energy. A sufficiently powered design can buy sustained operation.” That is already true and gives power components a useful job.

### E14 — TUNING — Finishing stunned units will be common, but there is no infinite stun farm

The ordinary vulnerable window is ticks `S+60` through `S+149`. Fast boot gives `S+36` through `S+89`.

For an emitter that caused the stun and continues firing on cooldown:

| Weapon | Ordinary finishing opportunities | Fast-boot opportunities |
|---|---|---|
| B1 | 60, 80, 100, 120, 140 | 40, 60, 80 |
| B2 | 60, 90, 120 | 60 |
| B3 | 90, 135 | 45 |

These are offsets from the stun tick. A B3 can instead hold its first follow-up for tick 60. A stationary L at half range gives a B1 a 94.5% hit chance on each attempt. A single nearby attacker with clear sight is overwhelmingly likely to finish it.

An L1 responsible for a stun can land its next round at `S+80`, inside both vulnerable windows. An L2 can repeat at `S+120`, too late for fast boot.

There is no indefinite lock. Reboots are finite, and the remaining value halves on each stun. Grace hits remove no IP and earn nothing. A unit returns at the start of its reboot tick and gets to act before combat, even when immediately stunned again.

The real risk is that R1 and R2 become poor purchases because very few units ever reboot. Fast boot also shortens absolute grace, which can actively hurt its buyer.

**Smallest fix:** retain the timers for the first run. Record reboot rates separately for R1 and R2, plus the time from stun to disable. If fast boot performs worse than ordinary boot, test a fixed 60-tick grace for both.

### E15 — TUNING — Intent 8 overlooks mixed full rosters

The minimum armed price of 53 is correct. Eighteen cost 954 and nineteen cost 1007. The minimum custom price is 38, and twenty-four of those cost 912.

The cheapest legal unit of any kind is actually the **30-credit XS**, subject to the standard cap.

A legal 24-unit team can field ten XS, eleven minimum armed units and three minimum custom unarmed units for **997**. Even without standards, a 24-unit team can afford five B1 upgrades on its unarmed wall.

**Smallest fix:** say “cheapest custom unit” and include a mixed maximum-count roster alongside the entirely unarmed reference opponent. The mixed roster is the more important test of free proximity sensing, blocking and inexpensive bodies.

### E16 — TUNING — The field and viewing scale are reasonable

At 20 ticks per second the 6000-tick limit is five minutes, a B1 cycles every second, a mortar flies for two seconds, ordinary stun lasts 7.5 seconds and grace lasts three seconds. Those are readable sporting events.

At one pixel per metre the XS is six pixels across, S ten, M sixteen and L twenty-four. Six pixels is sufficient for a moving team-coloured marker and poor for a distinctive silhouette or reboot indicator.

**Smallest fix:** retain the physical scale. Give the viewer a whole-field overview and a zoomed view around 2–3 pixels per metre, with the required inset heatmap. Draw state indicators and shot flashes in screen space. Do not let spectator decoration imply a larger collision footprint.

## Section 9 — intent verdicts

| # | Verdict | Reason |
|---|---|---|
| 1 | **Needs definition** | B1 versus S, B2 versus M and B3 versus L all work as illustrated. Emitters have no formal weight class, however, and an S can mount B2 and one-shot another S. Define the intended pairings or drop the universal claim. |
| 2 | **Yes** | Radius and transverse speed both matter substantially. The formula rewards crossing rather than merely moving fast. |
| 3 | **Yes** | B3 has a 40 m advantage over the longest ordinary sensor. Spotters extend useful engagement distance. |
| 4 | **No, as written** | Predictable movement can be led. Evasive movement is the relevant defence. Reword accordingly. |
| 5 | **Yes** | A mortar launched at `S+20` lands at `S+60`. A team first observing the stun on `S+1` has ample time to arrange it. Fast boot still permits a finishing impact. |
| 6 | **No** | The example Mortar carrier and several inexpensive custom designs sustain both. See E13. |
| 7 | **Only literally** | Ten is the correct cap. Ten scouts plus thirteen armed units remain affordable. Whether ten constitutes spam is precisely what needs testing. |
| 8 | **Mostly** | The armed maximum and custom wall arithmetic are correct. XS is cheaper, and full mixed rosters deserve testing. |

## Council questions

**C1 — Keep unrestricted beam directions.** Heading already governs movement, reverse and sensor orientation. An additional firing arc would complicate the distinction between steering and aiming before we know whether unrestricted fire causes a problem. The first thing I would watch is retreating shooters maintaining perfect fire while denying pursuit.

**C2 — Keep 3% scatter.** It preserves uncertainty around blast boundaries and gives close-range artillery somewhat better precision. Define the uniform-area distribution in E5. Do not rely on scatter to save stationary targets.

**C3 — Keep the four sensor mount bearings.** They are inexpensive to implement, give reverse and escort tactics a reason to exist, and let teams buy coverage through construction. Specify the offsets as `0, +π/2, −π/2, π`.

**C4 — Keep indefinite XS endurance, provisionally.** Its fixed controller and lack of weapon are meaningful restrictions. Indefinite endurance is also available to custom designers who pay for it. The issue to measure is the total reconnaissance package at 30 credits.

**C5 — Keep 1400 × 900 m and use zoom.** The field has useful room for manoeuvre and artillery. Shrinking it would worsen the deployment and gate-fire problems. Give silhouettes their detail in the zoomed view and make the overview readable through colour, motion and state marks.

**C6 — Keep 20 ticks per second and 6000 ticks.** That is a good first viewing speed. Provide pause, single-step, half speed, double speed and faster playback. A five-minute maximum is reasonable for one segment. Watching all six assignments of a three-team round at normal speed is already a half-hour commitment.

I would accept the next draft without waiting for balance results once E1–E8 are resolved. The strongest reason to start playing is to find out whether concentrated cheap beams, protected artillery positions or extensive XS reconnaissance win in actual play. The reference configuration should make those experiments unambiguous.

NOT YET