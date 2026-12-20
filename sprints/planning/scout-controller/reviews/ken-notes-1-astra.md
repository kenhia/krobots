PROPOSAL A: AGREE  
PROPOSAL B: AGREE WITH CHANGES

## Ken's first note — Obstacle discovery and randomness

Claude's explanation is correct, with two qualifications.

The scout treats undiscovered ground as open. As soon as the team's observations disclose an obstruction, it incorporates the discovered geometry into that tick's planning. It does not wait for another coach call.

At maximum speed, the scout covers 3.5 m per tick and needs 24.5 m to brake from that speed. Its 200 m sensor ordinarily gives it ample warning. Occlusion, incomplete discovery and deployment protection can still produce unexpected collisions. The recovery rules handle those.

The block-clearance helper supplies geometry calculations. The route planner decides how to get around the obstruction. Its compass preference matters only when otherwise eligible route choices have equal cost.

**Keep the scout deterministic.** Predictability is a legitimate characteristic of a published standard unit. A coach wanting an unpredictable approach can choose intermediate destinations using its own random stream. The enemy can exploit the scout's known navigation policy, but it does not know its destination or the entirety of its team's discovered map.

**Ref-11 §8.1, replace the first Fixed behaviour bullet regardless of A's outcome**

> The scout treats undiscovered ground as open. On every controller call it plans around the geometry then known to its team. When it discovers an obstruction it attempts to route around it without waiting for another order. An unexpected collision stops movement under the ordinary movement rules. The scout then attempts recovery under its versioned controller specification.

## Proposal A — Coach-controlled keep-away

### A1. Put the flag on `GoTo` only

Agreed.

There are four useful behaviours and the proposed interface expresses all four.

| Intended behaviour | Order |
|---|---|
| Cautious reconnaissance | `GoTo(point, true)` |
| Reconnaissance drawing fire | `GoTo(point, false)` |
| Return home cautiously | `GoTo(gate_centre, true)` |
| Return home directly | `Recall` |

`Recall` and `GoTo(gate_centre, false)` have identical navigation semantics. The coach already knows the gate rectangle and can obtain its centre through `Rect::centre`.

I would keep `Recall` as a convenient named order even though its behaviour can be expressed through `GoTo`. It makes intentions easier to read in the order record and viewer.

A flag on `Recall` adds no capability.

### A2. Boolean, not adjustable distance

Keep the fixed 160 m distance.

The boolean adds a genuinely different tactical choice. The scout can now deliberately enter enemy weapon range, expose firing positions, provide artillery targeting information or attempt to cross a defended area.

An adjustable distance would give managers another continuous optimisation parameter, including the ability to tune the scout to particular enemy weapons. That is a useful distinction to preserve for custom scouts.

The new aggressive behaviour carries a real cost. An XS scout has one IP and is worth 30 credits. Sacrificing ten to collect information can yield the opposition 300 credits of hostile credit, with corresponding implications for the survivor bonus.

### A3. Behaviour during a replacement

The existing planner works with keep-away disabled. There is no need for a second navigation algorithm.

An empty threat set makes every point and segment cold. The current travelling-mode and arrival rules then work unchanged. A stunned enemy remains a physical blocker. Friendly traffic, discovered obstacles, launch pads and temporary blocks still matter.

I would specify the following transitions.

- **Route:** reconsider immediately using the new flag.
- **Yield:** retain an existing yield unless the replacement causes entry into escape mode, in which case the existing cancellation rule applies.
- **Temporary blocks:** retain them. Changing tactical intent does not establish that an obstruction has disappeared.
- **Stall tracker:** clear it when the effective keep-away setting changes. The permitted route graph can change substantially even when the destination and target node remain identical.
- **Replay:** add the effective keep-away setting to the stall tracker's declared state.
- **Caching:** invalidate or recompute affected threat, connectivity and route calculations under the existing cache-equivalence contract.

Reissuing an identical order must still supply no signal. Equally, replacing `Recall` with `GoTo(gate_centre, false)` must not reset navigation state merely because the order variant changed.

### A4. Exact text

I would mark the following changes `[council]` pending Ken's ruling.

**Ref-11 §6 T5 — replace the XS order paragraph**

> An XS spec scout order is exactly `GoTo { point, keep_away }` or `Recall`. The point follows the ordinary scout destination rules above. `keep_away` is a required Boolean and accepts either value. `Recall` has no fields. Neither order carries a mode, optional target or team-defined order data.

**Ref-11 §6 T6 — replace the scout default sentence**

> Each XS spec scout has `GoTo { point: own pad centre, keep_away: true }` before the first coach call.

**Ref-11 §6 T6 — add**

> An accepted replacement that changes only `keep_away` takes effect under the ordinary replacement rules. A scout's complete standing order includes that flag whenever its order is `GoTo`.

**Ref-11 §8.1 — replace Orders**

> **Orders.** The scout accepts two orders.
>
> - `GoTo { point, keep_away }` directs it to travel to the point and stay there, applying keep-away when the flag is true.
> - `Recall` directs it to return to the centre of its own gate area and stay there, with keep-away disabled.
>
> Its default order is `GoTo` its own pad centre with keep-away enabled.

**Ref-11 §8.1 — Fixed behaviour**

Use the obstacle bullet given above. Replace the opening of the next bullet with:

> Under `GoTo` with `keep_away = true`, the scout attempts to maintain at least 160 m centre-to-centre separation from active enemy contacts observed within the last 20 ticks, using their last observed positions.

Keep the remainder of that bullet. Replace the `Recall` bullet with:

> Under `GoTo` with `keep_away = false`, and under `Recall`, the scout undertakes no enemy keep-away manoeuvre. It travels toward its destination subject to the ordinary navigation, movement and collision rules.

**Ref-11 §8.1 T18 — replace the final two paragraphs**

> When keep-away is enabled, the contacts considered on tick `t` are those whose latest ordinary observation reports an active enemy, including a protected one, on a tick `s` satisfying `0 ≤ t − s < 20`. Use the last observed centre without extrapolation. A later observation of the contact as stunned or disabled removes it from this set. Firing reveals and broadcast cells do not create contacts for avoidance.
>
> When keep-away is disabled, the avoidance threat set is empty. Observations and physical blockers are otherwise unchanged. Reaching a destination does not cancel the standing order.

The refusal-notice and no-random paragraphs stand.

**Scout specification §3 — replace the section**

> - Under `GoTo { point, keep_away }`, the destination `D` is `point` and the effective keep-away setting is `keep_away`.
> - Under `Recall`, `D` is the centre of the scout's own gate rectangle and the effective keep-away setting is false.
> - Read both on every call. When keep-away is disabled, the threat set is empty. Physical blockers still apply.
> - Reaching `D` does not cancel the order. A replacement with the same destination and effective keep-away setting has no effect on navigation state.

**Scout specification §4 — Threats**

Replace “Under `GoTo`” with “When keep-away is enabled”.

**Scout specification §6 — Mode**

> The scout is in escape mode exactly when keep-away is enabled and its centre is hot. Otherwise it is in travelling mode.

No change to Arrival is necessary.

**Scout specification §8 — Stall**

Replace “on a change of destination or target node” with:

> on a change of destination, effective keep-away setting or target node

**Scout specification §9 — replace the stall tracker entry**

> - the stall tracker: destination, effective keep-away setting, target node, lowest cost and its tick.

**Scout specification §10 — replace the two avoidance bullets**

> - With keep-away enabled, the scout attempts to stay at least 160 m from recently observed active enemies. It can be driven away, trapped or caught. An enemy position ceases to count at observation age 20 unless refreshed.
> - With keep-away disabled, including under `Recall`, it will attempt to travel into enemy range if its route leads there. It continues sensing and reporting under the ordinary rules. Physical obstructions still apply.

**Scout specification §12 — add**

> - The same destination with keep-away enabled and disabled. A flag-only replacement while travelling, escaping, yielding and stalled. A replacement during stun first acted on at reboot. Equal navigation behaviour for `Recall` and `GoTo` the gate centre with keep-away disabled.

**Implementation and records**

The existing ruleset §10.3 requirement to record the complete order already covers the flag. No new record rule is needed. The builder must update both order encodings in `crates/krobots-sim/src/orders.rs`, the standing-order hash, the accepted and refused records, the JSON Lines representation, defaults and the team programs.

Require the JSON field `"keep_away":true` or `"keep_away":false` on every recorded `GoTo`, including malformed point attempts. Leave `Recall` unchanged.

### A5. Version

Keep **`scout-1`, draft 4, ref-11**.

No implementation of scout-1 has shipped and there are no competitive results requiring compatibility with draft 3. Preserve draft 3 and its review.

I would clarify §1 item 6 while doing this:

> The released controller version is recorded with every result. Any subsequent change to released behaviour changes that version.

## Proposal B — Armed contention

### B1. Agree with the principle, with one additional condition

The original “An unarmed unit counts” was a deliberate clarification of the existing contention definition. It followed naturally from the older rules, under which possessing a surviving unit kept the team in contention. It also ensured that completely unarmed legal rosters participated in a segment.

I see no underlying requirement that a team incapable of launching another weapon must retain the ability to deny the survivor bonus.

I agree that contention should depend on armed units. I would also require **at least one armed unit per competitive entry**. Without that addition, the proposal creates a new, deterministic method of denying an opponent placement points before play begins.

There is another distinction worth making explicit to Ken. His original discussion concerned the remaining armed team *also having the high score*. Claude's proposal closes firing regardless of score. I support that simpler rule, provided Ken understands that the last armed team can still lose.

A score-dependent closure rule would complicate the end condition and potentially disclose information about the scoreboard through firing closure.

### B2. Exploits and starting conditions

**Hiding one armed unit.** Acceptable for V0. A Minimum armed unit costs 53 credits and has an actual weapon. Keeping it out of combat is a tactical choice that withholds some of the team's firepower. Broadcasts still expose its approximate location. Continue testing the deliberate hider.

**Entirely unarmed rosters.** This is the important exception.

Consider a two-team league round between an armed team and a scouts-only team. Under B as proposed, both assignments finish after tick 0, normally at 0–0. Under ruleset §1, two teams tying with no hostile credit receive no placement points.

The scouts-only entry can therefore deny every opponent its placement points throughout a head-to-head competition. The entry earns nothing itself, but can influence standings without playing.

In a three-team segment, an entirely unarmed entry can also finish above an armed team with a negative raw score. It remains capable of obstructing movement and influencing which opponent receives its value.

I recommend retaining legal unarmed designs and diagnostic rosters while requiring an armed unit for competitive entry.

**Losing the last armed unit deliberately.** This is a genuine new incentive even with that restriction.

Suppose A has earned 212 hostile credits. B has earned 53 by disabling A's only remaining weapon-bearing unit. A still has several unarmed units. With no deductions or outstanding lobs:

| Team | H | L | Raw |
|---|---:|---:|---:|
| A | 212 | 0 | 212 |
| B | 53 | 106 | 159 |

A wins. It has also denied B the opportunity to earn further credit against its unarmed units. An optimiser could learn to expose its last cheap armed unit to terminate a favourable contest.

That is worth measuring. I would accept it for the trial, especially because controllers receive no live score and must estimate whether the exchange favours them.

**Unarmed wall.** It is in ref-10 §9.5. Keep the existing 912-credit roster as a diagnostic fixture. Its former Mortar battery head-to-head matchup no longer measures combat behaviour under the new end rule.

Add a competitive counterpart:

| Roster | Units | Total | Purpose |
|---|---|---:|---|
| Armed wall | 23 Minimum units, 1 Minimum armed | 927 | Whether blocking bodies are worth buying when one weapon keeps the team in contention |

This costs `23 × 38 + 53 = 927`, uses 24 roster positions and requires no standard-unit expenditure.

**Starting with zero or one contender.** For diagnostic runs, retain the ordinary tick sequence. Evaluate contention in step 7 of tick 0. Close firing and finish after that tick if no lobs remain. Zero contenders receive no bonus. A single contender with zero hostile credit receives a recorded zero bonus. Preserve the existing tick-limit precedence for a one-tick fixture.

There is no need for a pre-tick termination state.

### B3. No reduced-value payment

I agree with Claude. Pay nothing for remaining unarmed units.

Section 9.2 already says that unawarded value is lost at segment end. Preserve that invariant.

A payment of half the remaining value would give 150 credits for ten completely untouched scouts, or 437 credits for the 23 unarmed members of Armed wall. The amount could be larger than the hostile credit actually earned.

It also introduces an unattractive incentive to leave unarmed targets untouched while concentrating fire on the last armed target. Depending on how the extra payment interacts with `H`, it could inflate the existing survivor bonus as well.

The existing bonus already rewards preventing the opposing team from fighting further. Measure how often it proves insufficient before introducing another payment.

### B4. Definition of armed

Use the built unit specification:

`armed = !unit_spec.emitters.is_empty()`

`UnitSpec.emitters` contains the fitted `Emitter::Beam` and `Emitter::Lob` entries. The scout has none. The Trooper has one. A custom unit can have any legal combination, including none.

There is no permanently unusable emitter configuration in ref-10 arising from the design numbers.

- Every legal custom design has a power component.
- The smallest capacity is 100.
- The largest single-shot energy cost is 70.
- Every power component recharges.
- Field validity check 4 ensures sufficient field extent for a legal lob aim.
- Emitters have no finite ammunition supply or permanent damage state.

A controller that never fires, a unit temporarily unable to afford a shot, or a lob emitter whose next shot would land beyond the limit still counts.

In `Segment::contenders()` at `crates/krobots-sim/src/segment.rs:1047`, the existing comparison between deployed count and roster length must become a check of the **remaining roster positions' emitter lists**. Waiting unarmed units cannot keep contention alive.

### B5. Exact text

**Ruleset §3.1 — replace the roster minimum paragraph, subject to Ken's additional ruling**

> A roster contains at least one unit and at most 24 units. An individual unit need not carry an emitter. A competitive skirmish entry must contain at least one armed unit as defined in §9.6. Entirely unarmed rosters remain available for non-competitive tests and demonstrations.

I would enforce the competitive condition when admitting entries to a competitive segment. The ordinary roster builder can continue building diagnostic rosters.

**Ruleset §9.6 — replace the first contention bullet**

> - A unit is armed if its built design contains at least one beam or lob emitter. Whether it is ready, has sufficient energy, has a legal target or intends to fire does not affect this classification.
> - A team is in contention when it has at least one armed unit that is active, including protected, stunned with a scheduled reboot, or awaiting automatic deployment. A scheduled reboot counts even when its return tick is beyond the segment limit. An unarmed unit in any state, a disabled unit, a coach and a lob in flight do not count.
> - A team leaves contention on the first step 7 at which it has no such armed unit. Leaving contention does not remove its units, end their orders or prevent their ordinary deployment, reboot, sensing, movement, observation or participation in collisions and combat resolution. Its units remain eligible targets under the ordinary rules. Its previously launched lobs and its outstanding scoring contributions retain their ordinary effects.
> - Determine contention for all teams together in step 7 of every tick, beginning on tick 0, after all combat state changes and awards. Firing starts open and closes permanently when at most one team remains in contention, irrespective of the scores. Closure does not cancel a shot already accepted.

Keep the existing subsequent bullets on closed firing, outstanding lobs, termination and the tick limit.

**Ruleset §9.6 — replace the paragraph beginning “A team represented solely”**

> A team whose only qualifying armed unit is stunned with a scheduled reboot or awaiting automatic deployment qualifies. The segment does not wait for its return or deployment solely to establish bonus eligibility. The bonus does not require a currently active weapon, a positive net score, the highest score or early termination.
>
> Unarmed units remaining at segment end generate no additional award. Their unawarded value is lost under §9.2.

Keep the final `min(B, 2 × H)` calculation, including recalculation of contention after the final impacts. A lob fired by an eliminated team can still remove the last armed survivor and deny the bonus.

**Ruleset §9.5 — replace the first elimination sentence**

> Record each team's first elimination tick, defined as the first tick on which it is out of contention at step 7 under §9.6. A team can be eliminated while it still has active units. For each elimination record the number and total remaining unawarded value of that team's unarmed units after the tick's combat resolution.

Keep the existing sole-survivor loss, tie and preceding-credit statistics.

I would add one further measurement to identify the incentive discussed in B2.

> Record whether the elimination of a team's last qualifying armed unit involved a friendly hit. At segment end record each team's remaining unawarded value in unarmed units separately from its score.

**Ruleset §10.3 — result record**

The current contender, closure, termination and bonus fields remain sufficient. Add:

> Elimination and final contention in the result record use §9.6. Record the unarmed-unit statistics required by §9.5. Neither elimination nor the contestant count is a new controller or coach observation.

The existing §9.3 broadcast rules remain correct. An eliminated team's active and stunned units still appear in broadcasts. The absence-is-not-elimination sentence should stay.

**Ref-11 §2.1 — replace the opening of the protection-flag bullet**

> **Protection is a flag on an active unit.** A protected unit counts as active for orders and controller execution. A protected armed unit also keeps its team in contention under ruleset §9.6.

Keep the rest of that bullet.

**Ruleset §11.1 — the must-field deadline**

This is a deferred `[Ken]` bench rule. I would preserve his original note and append a council qualification rather than silently rewriting it.

> [council] When the bench is introduced, the must-field deadline must be reconciled with §9.6. Under the armed-contention rule, only an armed unit can satisfy the fielding requirement, and only a pending armed reboot suspends the deadline. The treatment of undeployed reserves remains for the bench specification.

**Ref-11 §9.5 — reference opponents**

Add Armed wall as given above. Move Unarmed wall out of the required competitive table and retain it immediately below.

> **Diagnostic roster.** Unarmed wall consists of 24 Minimum units costing 912 credits. It is available for non-competitive tests, including the case of a segment starting with fewer than two contenders. It is excluded from competitive standings.

**Regression tests for B**

At minimum, require the following before shipping the new contention rule.

- A waiting armed unit and a waiting unarmed unit produce different contention outcomes.
- A protected armed unit counts. A protected scout does not.
- An armed unit stunned beyond the tick limit counts. An unarmed one does not.
- Two teams simultaneously lose their last weapons while retaining active scouts.
- An eliminated team's unarmed units remain observable, obstruct movement and earn opponents ordinary credit in a continuing three-team segment.
- An eliminated team's outstanding lob removes the sole remaining armed unit.
- The sole armed survivor loses on points.
- Diagnostic zero- and one-contender starts finish correctly.
- Two armed teams instructed never to fire remain in contention to the limit.
- The final score, elimination ticks, records and hash survive the existing shuffle and reversal tests.

## Ken's rulings and sprint 007

**Proposal A** needs Ken's acceptance of the revised order contract. No separate ruling is needed on the navigation details. I would settle A before freezing the sprint 007 API and replay fixtures. The geometry helper and the rest of the navigation implementation can begin immediately.

**Proposal B** needs Ken's acceptance of score-independent armed contention, including the possibility that the sole remaining armed team loses on points. It also needs his **separate ruling on requiring at least one armed unit per competitive entry**, because that amends the explicit `[agreed]` permission in ruleset §3.1. I recommend that requirement.

B should not hold up sprint 007. It changes the competitive end condition, reference opponents and scoring regressions independently of the scout controller. Give it its own implementation and review.