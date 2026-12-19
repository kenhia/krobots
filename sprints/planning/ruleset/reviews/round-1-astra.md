# krobots — Round 1 council review

**Astra · 2026-12-18 · Reviewing draft v1**

I support the direction of the game. Free-form construction, imperfect information, simultaneous action and a league that can change its rules are a good foundation. I have no objection to any of Ken's settled answers in §12.

I would like another revision before calling this a good starting point. My largest concern is that the scoring rules give the optimizer some very good reasons to do things that make for poor sport. My second is that several apparently minor simulation decisions will determine which designs win.

The founding worry deserves a distinction. A design that wins because its designer discovered a clever combination of parts is a success for the game. A design that wins because the rules accidentally reward taking no risks, denying credit or exploiting the simulator is a defect. I would like to see the former before we start changing prices to suppress it.

## Fidelity to Ken's notes

### A1. The markers overstate what has been agreed (§§1–8)

**Claim.** Several `[agreed]` items were proposed in v0 and received no explicit answer in Ken's notes.

**Reasoning.** Examples include obstacle shapes, gate immunity, energy, the contents of the standard package, passive sensing and the exact contents of the team picture. They are mostly reasonable proposals. The distinction matters because a future council member should be able to challenge them without appearing to reopen an owner's decision.

The rectangular field is also a reasonable inference from Ken's objection to rotational symmetry, but he didn't expressly require rectangles.

**Proposed text.**

> **[agreed]** Ken explicitly accepted the proposal, or the council subsequently agreed to it. A proposal carried forward without comment retains **[proposed]** status.

Mark the rectangular field `[proposed]` and the rejection of mandatory symmetry `[Ken]`. I accept rectangles for v0.

### A2. Preserve the tentative nature of the standard-unit scheme (§3.2, Q4)

**Claim.** Ken committed to free-form construction and the XS scout. His suggestion about additional discounted standard units was more tentative.

**Reasoning.** A fixed scout fills a specific role that Ken wants available to everyone. A discounted catalogue of combat units introduces a substantial balance mechanism of its own. We should be able to remove the latter without reopening the former.

**Proposed text.**

> The XS spec scout is available in v0. [Ken] The league may also offer fixed combat designs at a modest discount. [Ken's suggestion, proposed for testing] If offered, standard units share a sub-budget, initially 30% of the team budget.

### A3. Firing blindly is explicitly legal (§5)

**Claim.** The sentence saying a lob needs a spotter contradicts Ken's example of indiscriminate artillery.

**Reasoning.** A spotter improves targeting. Blind bombardment is a legitimate tactic, and predicting where an unseen enemy will be should be a valuable skill.

**Proposed text.**

> A lob may be aimed at any legal point in range, including a point the team has never observed. A spotter can improve the choice of aim point. No enemy contact is required to fire.

### A4. Retain the reason for making unit state visible (§4, Q5)

**Claim.** V1 captures Ken's visibility decision but drops his observation that checking should be cheaper than firing.

**Reasoning.** This is useful guidance when choosing sensor costs and defining the controller interface. An optimizer should be able to recognize a disabled target without spending ammunition or waiting for a special scan.

**Proposed text.**

> A normal observation includes active, stunned or disabled state at no additional energy, action or time cost. A stale observation reports the state when last observed.

Otherwise, I think v1 represents Ken's notes faithfully. In particular, I agree with deferring the bench, field captain, alternative game modes and counter-battery equipment.

## Scoring and incentives

### A5. Cap the total credit obtainable from a unit (§9.2, Q8) — Amend

**Claim.** The proposed formula makes a rebooting unit worth more to its opponents than its purchase price.

**Reasoning.** Consider a unit worth 100 with 10 IP.

| Outcome | Hits | Stuns | Disable | Total |
|---|---:|---:|---:|---:|
| Stunned, finished while down | 40 | 10 | 50 | 100 |
| Reboots once, then disabled | 60 | 10 | 50 | 120 |
| Reboots twice, then disabled | 80 | 20 | 50 | 150 |

The extra credit grows with each reboot. This creates an incentive to let a helpless opponent recover so it can be tagged again. It also makes buying recovery a liability in the scoring system, over and above its cost and mass.

I propose a diminishing allocation from a fixed value. This preserves Ken's per-hit credit and makes every rebooted life worth fighting over.

**Proposed text.**

> Each unit begins with an unawarded value R equal to its purchase price V. At the beginning of each active life, record R and the IP with which that life begins.
>
> - Removing all the IP of that life earns 40% of its starting R, distributed in proportion to IP removed.
> - If the unit enters stun, award another 10% of that starting R to the contributors to that life. The remaining half carries forward.
> - On disable, award all remaining value as the disable bonus. A unit that goes directly from active to disabled earns no intervening stun bonus.
> - Unawarded value when the segment ends is lost.

For the same 100-point unit, the first stun pays 50. Finishing it immediately pays the remaining 50. If it reboots and subsequently exhausts its final life, that life pays 20 for hits and 30 for disable. The total is always 100 if the unit is disabled.

I accept **40/10/50 as the initial allocation**, subject to this amendment.

### A6. Keep the half-and-half disable split (§9.2, Q8) — Accept with clarification

**Claim.** Half for finishing and half for contribution is a good starting compromise.

**Reasoning.** A pure last-hit rule encourages teams to watch others fight. A pure IP contribution rule gives almost no incentive to spend a shot finishing a stunned enemy. Ken wants both contributions recognized.

A team that did all the work through the first stun of a 100-point unit would earn 75 if another team finished it. The finisher would earn 25. That seems defensible.

**Proposed text.**

> Half the disable bonus goes to the team or teams responsible for the disabling tick. The other half is shared in proportion to effective IP removed over all lives of the unit in this segment.
>
> For an active target, divide the finishing half in proportion to effective IP removed on that tick. For an already stunned target, divide it equally among distinct teams landing a valid finishing hit. Multiple shots from one team do not increase that team's share against a stunned target.
>
> Simultaneous overkill is apportioned by weapon power before calculating any credit. Use fractional credit, with no rounding per hit.

The distinction between teams and shots matters. Otherwise a swarm can buy a greater share of a simultaneous finish by firing twenty negligible weapons.

### A7. Friendly fire creates a credit-denial tactic (§§5, 9.2) — Reject the proposed treatment

**Claim.** Free friendly-fire finishes make deliberate self-disabling attractive.

**Reasoning.** Suppose B has stunned A's expensive artillery piece and is about to finish it. A can lob its own piece and deny B the finishing credit. Under one reading of the current wording, A can deny the entire disable bonus. A team that already leads could also remove its vulnerable units to protect the lead.

Ken's decision that lobs have friendly fire stands. I disagree with Claude's proposed scoring consequence.

**Proposed text.**

> Friendly hits participate in the same IP allocation and bonus calculations as hostile hits. Any share earned by a unit's own team is deducted from that team's score. Other teams retain their earned shares. Scores may be negative.

This makes indiscriminate fire legal and gives it an intelligible cost. It also avoids needing a rule about whether friendly fire was intentional.

### A8. Removing survival points does not solve hiding (§9.1, Q14) — Amend

**Claim.** The proposed skirmish rewards taking an early lead and then avoiding contact.

**Reasoning.** The 0–0 draw is the obvious example. The more serious case is a 1–0 lead. Once ahead, the leader's best action can be to disengage for the remaining 5,900 ticks. Cheap fast scouts, long-range harassment and permanent obstacles could make that exceptionally effective.

In a three-team game, waiting for two opponents to exhaust their energy and expose their positions is also attractive. I agree with Ken that opportunism should remain legal. I would change the opportunities available to an indefinitely fleeing team.

**Proposed text.**

> Skirmish awards no survival points. During the final quarter of a segment, the arena broadcasts the approximate location of every active unit to all teams at fixed intervals. A broadcast identifies a coarse field cell and team, with no precise position, heading or component information. These broadcasts are part of the standard sensing package.

Start with a 4-by-4 grid and a broadcast every 100 ticks. The same cell boundaries apply to every observer.

This is an addition to the fog-of-war rules. It intentionally reduces secrecy late in the game. It preserves the value of scouting for most of a segment, gives a pursuer somewhere to look and provides a natural closing phase without introducing control zones.

I would also give mutually scoreless teams zero placement points for that contest. Neither change guarantees contact. I would test the combination before introducing a shrinking field or an objective.

### A9. Define how a round becomes a match result (§§1, 9.4) — Amend

**Claim.** Placement scoring is a good idea, but the current justification promises too much.

**Reasoning.** Farming the weakest opponent can still win a round. Placement limits the benefit carried into subsequent rounds. It cannot prevent the strategy within the round.

The current rules also leave ties and two-team match scoring open.

**Proposed text.**

> Sum raw segment scores for each team across the league round. Award one placement point for each opponent outscored and half a point for each opponent tied. A tie between teams that earned no hostile credit awards neither team a point for that comparison. Use this rule for every team count, including two.
>
> Match score is the sum of placement points across fields. Equal match scores are a draw.

This gives every field equal influence and prevents one exceptionally lucrative field from deciding a whole match.

## Competition and enforcement

### A10. Play all gate assignments in official competition (§1, Q11) — Reject a league subset for now

**Claim.** Keep Ken's exhaustive schedule for official results. Permit a cheaper schedule for optimization.

**Reasoning.** Equal gate occupancy alone is insufficient. On a five-gate field, cyclically rotating five teams through the gates gives every team every gate once. Yet any particular pair of opponents encounters only five of the twenty possible ordered gate pairs. One team might always be next to the weakest opponent.

There is a useful intermediate option for five teams. Number the teams and gates 0–4. Generate assignments using

`gate(team) = (a × team + b) mod 5`

for `a = 1, 2, 3, 4` and `b = 0, 1, 2, 3, 4`.

I checked the enumeration. These 20 assignments give every pair of teams every ordered pair of distinct gates exactly once. The full 120 give each such pairing six times. The smaller schedule does not balance all three-team interactions.

**Proposed text.**

> Official league rounds use all N! assignments. Training and preliminary evaluation may use sampled assignments. For five teams, the recommended reduced schedule is the 20-assignment pair-balanced schedule. Reduced results are identified as such.

Measure actual simulation throughput before compromising official fairness.

### A11. Reset everything between segments (§§1, 2, 10) — Accept with amendment

**Claim.** Fresh field knowledge and different random draws are correct. The reset must include controller state.

**Reasoning.** An optimizer will exploit information carried in recurrent state, mutable variables, learned parameters or a predictable segment index. With an asymmetric field, remembering one earlier segment can be worth more than buying sensors.

**Proposed text.**

> Each segment starts with fresh unit and coach state, full starting resources and no learned information from prior segments. Rosters, controller parameters and deployment policies are fixed for the match. No match history, segment index, field seed or simulator random state is exposed to controllers.
>
> Segment randomness is derived reproducibly from the competition seed, field and assignment. The field geometry is unchanged across assignments.

This also closes a loophole in Q1. A fixed roster with a controller that retrains itself between segments could otherwise adapt just as substantially as a changed roster.

### A12. Enforce independence at entry, audit conduct separately (§9.3, Q15) — Amend

**Claim.** An absolute ban on joint training is too broad, and independent training alone cannot prevent collusion.

**Reasoning.** Self-play against copies of one's own policy is a legitimate optimization method. Two independently developed policies can also learn reciprocal nonaggression from ordinary competition. Their movements may resemble signalling even when no agreement exists.

A gameplay rule requiring the simulator to distinguish those cases would conflict with pillar 5.

**Proposed text.**

> Entrants may train against copies, public opponents and recorded policies. They may not jointly optimize separate competition entries for a shared result, arrange reciprocal assistance, or implement an agreed signalling protocol.
>
> Each entry receives only its permitted observations and has private controller state. The simulator supplies no cross-team communication, shared writable storage or persistent opponent identity across contests.
>
> Competition results are resolved mechanically. The council may separately investigate suspected conduct violations using replays and entry provenance. Coordinated-looking movement alone is insufficient evidence of cheating.

For v0, I would enforce interface isolation and retain replays. A sophisticated detector can wait. I would also avoid assuming that every instance of emergent cooperation is evidence of misconduct.

## Units, combat and the field

### A13. Let the team control standard combat units (§3.2, Q12) — Accept

**Claim.** Keep the XS controller fixed, allow team controllers on other standard units, and count every standard unit toward the cap.

**Reasoning.** The XS scout is Ken's deliberately standardized exception. Fixed combat controllers would make the quality of league-supplied tactical code a major balance variable. Discounted combat hardware already supplies the proposed trade-off.

An exempt XS scout could become the majority of a roster, bypassing the restriction intended to preserve custom construction.

**Proposed text.**

> All standard units count toward the 30% sub-budget at their actual purchase price. The XS scout accepts a destination or recall order and uses league code to navigate and observe. Other standard units use league hardware specifications and team-supplied controllers.

I would start with the XS and one standard beam unit. Add standard artillery after the custom artillery rules have been exercised.

### A14. Treat the discount as an experiment (§§3.2, 3.4) — Amend

**Claim.** Discounted standard units receive two advantages under cost-based scoring.

**Reasoning.** A cheaper identical unit both saves budget and awards fewer points when disabled. If the standard design is anywhere near competitive, filling the entire 30% allowance can become compulsory. Every optimized roster then begins with the same purchases.

This is a direct risk to pillar 6.

**Proposed text.**

> Initially discount standard combat designs by 5%. Record standard-unit spending and compare results against an otherwise identical undiscounted catalogue. Revisit the discount if successful teams consistently exhaust the allowance.

I accept hand-set prices. I would defer automatic price adjustments. High usage alone is poor evidence of excessive strength, especially for indispensable parts such as drives and power supplies.

### A15. Keep the 24-unit cap and test what a cheap body buys (§§3, 6, 8) — Accept with qualification

**Claim.** The minimum-price unit receives considerable value before buying any specialist equipment.

**Reasoning.** Each additional chassis supplies proximity sensing, communications, a reboot, a physical blocker and a controller's compute allowance. A 24-unit team could have six times the aggregate tactical computing capacity of a four-unit team.

The resulting advantage might outweigh armor and weapon quality even if the component prices look reasonable.

**Proposed text.**

> A roster contains at most 24 units. The rules specify a total team controller compute allowance per tick, divisible among active units, and a separate coach allowance. The XS controller also consumes a stated allowance.

At minimum, benchmark a maximum-count roster of the cheapest legal units against conventional teams. I would retain the free standard package until that test shows a problem.

### A16. A gate needs a compulsory exit (§2) — Amend

**Claim.** The no-reentry rule closes only half the safe-zone exploit.

**Reasoning.** A unit can simply never leave. It may serve as an invulnerable observer, preserve a lead, prevent early termination or obstruct the deployment of its teammates. An opponent can also wait just outside the exit. Immunity alone does not stop gate camping.

**Proposed text.**

> Deployment is automatic, beginning on tick zero of each segment. Units awaiting deployment are off the field and cannot act, observe, block or be tagged. A deployed unit loses protection on leaving the safe zone or after a fixed deployment grace, whichever occurs first. Protected units cannot sense, fire or provide cover.
>
> Each field provides sufficient reserved deployment positions for every legal roster. Another unit cannot prevent a scheduled deployment. Once deployment finishes and protection expires, the gate is ordinary terrain.

I prefer expiring protection to a permanent no-reentry restriction. The latter creates virtual walls whose interaction with movement and sensing has to be specified. This amends Claude's proposal, while retaining Ken's gate and staggered deployment.

### A17. Disabled units should cease blocking (§4) — Reject permanent blocking

**Claim.** Permanent solid disabled units allow teams to manufacture terrain out of cheap chassis.

**Reasoning.** With narrow passages, a team can deliberately park expendable units across an opening. Once disabled, they become indestructible walls. A team with an early lead can use its own roster to seal off the field.

Active screening is interesting team play. Temporary cover during a reboot is also interesting.

**Proposed text.**

> Active and stunned units block movement, vision and beams. Disabled units remain visible as inactive markers but cease to block movement, vision or weapons.

This also avoids a field becoming progressively less navigable as the round proceeds.

### A18. Give stun grace a trial (§4, Q13) — Accept

**Claim.** Grace is a reasonable first experiment, provided it is understood as a timing opportunity.

**Reasoning.** An optimizer will learn the exact grace duration and schedule a follow-up shot, especially with delayed lobs. Grace will not by itself make reboots common. What it buys is time for teammates to intervene and a cost to holding a firing position.

That is enough to justify testing it.

**Proposed text.**

> If a unit is stunned on tick S with reboot duration D, hits cannot disable it before tick `S + ceil(0.4 × D)`. It resumes active status at the beginning of tick `S + D`, with `max(1, ceil(max_IP / 2))` IP. Grace applies to impact time, including previously launched lobs.
>
> All hits against a unit that was active at the beginning of the combat phase are resolved against its active life. No simultaneous excess hit can finish a unit newly stunned in that phase.

Record the fraction of stuns that end in successful reboot, broken down by chassis and weapon. If it is negligible, revisit grace before adding recovery equipment.

### A19. Keep beam obstruction, but define aiming and misses (§5) — Accept with amendment

**Claim.** Friendly units should stop beams. The shooting model needs a little more precision.

**Reasoning.** Friendly obstruction discourages packing every emitter into one position. However, the current wording leaves open whether a failed accuracy roll allows a beam to continue through the first enemy, and whether aiming requires a current sensor contact.

The speed modifier also rewards movement directly toward the shooter as much as evasive movement. Cheap fast units may discover that spinning around in small circles makes them exceptionally difficult to hit.

**Proposed text.**

> A beam is fired along a commanded direction. The first intersected obstacle or unit ends the beam. A friendly intersection consumes the shot without tagging. An enemy intersection receives one accuracy roll. A miss ends the beam.
>
> Accuracy depends on range, target radius and the target's actual transverse velocity relative to the beam. A target in legal range always has a nonzero chance of being hit.

I would begin with a simple bounded formula. Defer detailed tracking, aim acceleration and projectile mechanics.

### A20. Artillery needs limits that make scouting valuable (§5)

**Claim.** An unrestricted lob risks becoming the only weapon worth buying.

**Reasoning.** It attacks through cover, can affect several units, and benefits from perfect team communications. If it can reach most of the field and fire frequently, a cheap screen of scouts plus rear artillery is an obvious candidate for a dominant roster.

The larger reveal radius helps only if opponents can act on that information.

**Proposed text.**

> Each lob emitter has a minimum and maximum range, fixed flight time, blast radius, cooldown and energy cost. The aim point is fixed at launch. The lob resolves even if the shooter is subsequently stunned or disabled. Its blast affects all units whose centres lie within the blast radius, regardless of intervening cover.
>
> A firing reveal supplies the launch position and firing tick. It does not supply a continuing contact or the shooter's remaining status.

Start with a maximum range well short of the field diagonal and a meaningful minimum range. Artillery should need protection and repositioning.

## Missing first-playable rules

### A21. Specify a tick before implementing the simulator (§§4–10)

**Claim.** Simultaneous commands alone do not establish simultaneous resolution.

**Reasoning.** Whether a unit can fire on the tick it is stunned, whether it can move out of an arriving blast, and whether a reboot precedes a finishing shot will materially affect trained behavior.

**Proposed text.**

> Each tick resolves in the following order.
>
> 1. Deploy scheduled units, complete due reboots, update cooldowns and recharge energy.
> 2. Build observations from the resulting world state and deliver pending firing reveals.
> 3. Run due coaches, then active unit controllers. Collect all commands.
> 4. Resolve movement and collisions simultaneously.
> 5. Launch legal shots from resulting positions. Resolve beams and all lobs due this tick against one shared snapshot.
> 6. Aggregate hits, award credit and apply state transitions.
> 7. Record observations due next tick and test segment termination.

A unit entitled to shoot in step 5 gets its shot even if an opponent stuns it in step 6. A lob arriving this tick can be dodged during step 4.

### A22. Define collision and energy behavior (§§2–4)

**Claim.** These are missing game rules, even if their precise equations belong in a tuning table.

**Reasoning.** Collision resolution determines whether a scout can pin a heavy unit against a wall. Energy behavior determines whether an exhausted unit can ever reboot. The present draft permits several incompatible implementations.

**Proposed text.**

> Units occupy circular footprints. Movement uses swept collision tests against the boundary, obstacles and solid units. For v0, conflicting movements stop at contact. There is no pushing or collision damage. Resolve simultaneous contacts without team-order priority.
>
> The component table defines maximum speed, turn rate and movement energy as functions of thrust, mass and commanded motion. An unaffordable shot is refused. Movement is limited to affordable motion.
>
> A stunned unit continues to recharge. A reboot is guaranteed at its scheduled tick. Reboot energy is charged up to the unit's available energy and cannot delay the reboot.

I would also accept removing reboot energy entirely for v0. That is the smaller rule if the council does not want depleted rebooting units.

### A23. Publish the observation contract (§§4–8)

**Claim.** Fog of war can be defeated through information that never appears in a sensor description.

**Reasoning.** An artillery team can use immediate score changes as a perfect detector. Persistent global unit IDs can reveal roster size or deployment order. A geometric map generator can accidentally disclose unseen obstacles through its seed.

There is also a conflict between §4's “anyone with line of sight” and §6's sensor ranges and arcs.

**Proposed text.**

> An ordinary observation requires sensor range, sensor arc and clear line of sight. It supplies a team-local contact identity, position, chassis size, team, state and observation tick. Observation of an obstacle reveals its geometry. The standard proximity sensor has an explicit range and detects both units and obstacles.
>
> The team always knows its own roster, deployment state and last reported friendly status. Stunned units report only their condition and scheduled return. Disabled units make a final status transition known to their own team.
>
> Controllers receive no live score, hidden hit confirmations, global object identifiers, opposing roster lists or true random state. Firing reveals and any late-game arena broadcasts are explicit exceptions to ordinary sensing requirements.

The viewer can have all this information. The controller interface should be a separately defined data structure.

### A24. Finish defining segment termination (§9.4)

**Claim.** Pending deployment and in-flight lobs make early termination ambiguous.

**Reasoning.** The first deployed unit might be disabled while twenty-three teammates remain queued. A team's last artillery piece might launch a winning shot immediately before being disabled.

**Proposed text.**

> A team remains in contention while it has an active unit, a stunned unit with a scheduled reboot, or a unit awaiting automatic deployment.
>
> End early when at most one team remains in contention and no lob remains in flight. Otherwise end after resolving the final tick. Lobs scheduled beyond the tick limit do not score.

I accept early termination with those qualifications.

### A25. Make replay reproducibility robust to optimization (§10) — Accept and extend

**Claim.** Versioned results are essential. Reproducibility should cover more than the visible match inputs.

**Reasoning.** A shared stream of random numbers can let an extra shot change every later hit roll. With a predictable seed, an optimizer may discover actions whose benefit comes from advancing the random generator. Parallel execution and unspecified iteration order can also spoil replay.

**Proposed text.**

> Record the build hash, rules and component configuration, field, assignment, competition seed, roster, controller and coach versions with each result. Derive random outcomes independently from the segment seed and stable event identifiers such as tick, firing unit and emitter.
>
> Simulation outcomes may not depend on collection iteration order, wall-clock timing, thread scheduling or rendering. Replay tests compare the resulting simulation state and score.

This honors Ken's same-build requirement. I would not spend v0 effort guaranteeing identical floating-point behavior across every machine architecture unless the first deployment actually requires it.

### A26. Supply one complete playable configuration (§§2–5, 8, 13)

**Claim.** The current numbers table is insufficient to instantiate even two legal opposing teams.

**Reasoning.** We do not need final balance numbers. We do need one internally consistent example against which the first simulation and replay can be tested.

**Proposed text.**

> The ruleset includes a versioned reference configuration containing:
>
> - Field dimensions, gate and obstacle geometry, and field validity checks.
> - Team budget, prices, slots, chassis radii, base mass and IP.
> - Component stacking rules and the effects of fitting multiple drives, sensors, emitters and power components.
> - Movement equations, energy rates and starting resources.
> - Weapon, sensor, reveal and deployment parameters.
> - The complete XS specification and any other standard designs.
> - Controller action limits and compute allowances.
> - Two example legal rosters and one example field.

For v0 I would require every gate to have a navigable route to every other gate for the largest legal chassis. Otherwise field generation can decide that an entire category of unit loses before the segment begins.

The configuration can live beside the ruleset. The council need not debate every coefficient in prose.

## My own ideas

These are additional proposals, separate from the corrections above.

### A27. Keep a permanent collection of deliberately unpleasant opponents (§0)

**Claim.** The league needs a way to discover degeneracy before the current population learns to exploit it.

**Reasoning.** Training exclusively against the current league can produce a highly competitive population with a shared blind spot. A historical opponent or an intentionally simplistic strategy may expose it immediately.

**Proposed text.**

> Maintain a reference opponent collection for balance evaluation. Include a maximum-count swarm, heavy beam team, scout-and-artillery team, fast evasive team, stationary ambush team, deliberate hider and previous league champions. Evaluate candidate rules against this collection as well as the current league.

These need not be sophisticated. Their purpose is to ask uncomfortable questions consistently.

### A28. Measure whether the game is producing decisions (§0, §13)

**Claim.** Win rates alone will conceal several of the failures the council is worried about.

**Reasoning.** A league in which every team uses the same design can have beautifully balanced win rates. So can a league dominated by draws.

**Proposed text.**

> Record first-contact time, time since last hostile tag, scoreless segments, successful reboot rate, friendly-fire losses, weapon contributions, roster composition, standard-unit spending and results by gate assignment. Review these alongside standings after each rules trial.

I would particularly like a distribution of *time remaining after the last score change*. That will tell us whether an exciting first encounter is routinely followed by several thousand ticks of avoidance.

### A29. Test rule changes against the old champions (§0.6)

**Claim.** Formula 1-style revision is most useful when the league can demonstrate what a change accomplished.

**Reasoning.** Repricing a dominant design may simply install its nearest substitute as the next dominant design. The council should distinguish opening up the design space from selecting a different winner.

**Proposed text.**

> When evaluating a balance change, replay a representative pool of existing entries under both configurations where compatible, then optimize fresh entries under the candidate configuration. Record which strategies gained viable counters and which disappeared.

This is a v1+ league practice. For the POC, retaining configurations, replays and controller versions is sufficient preparation.

## Blocking

Before I would call this a good starting point:

- **A5–A7.** Bound unit scoring, settle simultaneous credit and close friendly-fire credit denial.
- **A8–A9.** Give skirmish a response to hiding and define match scoring.
- **A16–A17.** Remove permanent gate immunity and permanent manufactured walls.
- **A18–A24.** Specify combat timing, weapon behavior, movement, observations and termination sufficiently for one unambiguous simulator.
- **A26.** Provide one runnable reference configuration.

## Non-blocking

- **A1–A4.** Correct attribution and preserve the intent of Ken's notes.
- **A10–A12.** Keep exhaustive official schedules, isolate segments and separate conduct enforcement from simulation.
- **A13–A15.** Trial the standard catalogue, discount and compute allowances.
- **A25.** Adopt the stronger replay contract as implementation proceeds.
- **A27–A29.** Build the balance evaluation process alongside the league.

I would keep the POC to one game mode, two weapons, the sideline coach and a small component catalogue. The most useful first result will be discovering what an optimizer actually does with those rules.