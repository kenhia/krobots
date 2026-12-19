# Sprint 003 — pre-build rules review

Reviewed `main` at `bbc59fa`, including korg:5555, both work items and their comments, ruleset v9, ref-8 and the shipped simulation code.

**The mechanics are sound.** The main gaps concern information disclosure, accounting for simultaneous contributions, the precise point at which firing closes, and what the statistics actually measure.

I found no issue that requires reopening a decision Ken has already made. I would settle the following before briefing the builder.

The quoted passages are proposed insertion or replacement text. **New council decision** identifies a choice that the existing documents do not settle. **Clarification** makes an existing decision executable.

## Firing reveals and hit reports

### S1 — blocking for korg:5552 — Who receives a firing reveal?

**New council decision** on friendly recipients and multiplicity. Clarification on geometry and timing.

Ruleset §5.3 says units within the radius. The work item says enemy units. Taken literally, the former includes the shooter itself, making every accepted firing request observable to its entire team.

I favour the work item's reading. Reveals are a means of detecting opposing fire. A team's knowledge of its own firing requests is already governed by §6.2.

A shot detected by three friendly observers should produce one observation in their shared picture. Three shots from the same location should produce three observations.

**Add to ruleset §5.3:**

> Every accepted shot generates one firing reveal for each opposing team with at least one eligible receiver. A receiver is an active, unprotected unit whose centre is within the emitter's reveal radius of the firing unit's centre. Use both centres and both units' states after movement in step 5, before any combat state changes. Range is inclusive. Sensor range, sensor arc, obstacles, launch pads and intervening units have no effect.
>
> A team receives at most one reveal per shot, however many of its units receive it. Separate shots give separate reveals, including shots from different emitters on the same unit. The firing team receives no reveal of its own shot.
>
> A miss, a blocked beam, a beam foul and a lob that eventually lands off the field all give the ordinary firing reveal. A refused request gives none. A lob gives its reveal at launch only.

**Add to reference configuration §4.9:**

> A centre distance within `1e-9 m` of the firing reveal radius is treated as equal to that radius.

The reference radii are consistent.

| Emitter | Reveal radius |
|---|---:|
| B1 | 200 m |
| B2 | 250 m |
| B3 | 300 m |
| L1 | 500 m |
| L2 | 700 m |

Use the catalogue values already present in `BeamSpec` and `LobSpec`.

One useful regression is a B3 hitting an L chassis whose centre is 310 m away. Its near boundary is within weapon range, while its centre is outside reveal range. The target team receives a hit report but need not receive a reveal.

### S2 — blocking for korg:5552 — What does a reveal contain?

**Clarification.**

The existing wording specifies launch position and tick. It does not authorize a weapon classification, firing-team label, contact identity or indication of which friendly unit detected the shot.

In particular, revealing the emitter type would disclose equipment that ordinary sensing does not supply.

**Add to ruleset §5.3:**

> A firing reveal contains exactly the firing tick and the firing unit's centre at launch. It contains no team, unit or contact identity, weapon or emitter identification, heading, aim point, impact position, result, receiver identity or receiver count. Its delivery does not discover an enemy team or allocate a team label.

Retain R9 unchanged.

The original body of korg:5552 still contains the instruction to refresh an existing contact. Comment 5761 correctly supersedes it. I would remove that instruction from the builder's brief altogether.

### S3 — blocking for korg:5552 — What does a hit report contain, and who receives it?

**New council decision** on identifying the friendly recipient and recording the impact tick. Clarification on everything else.

The report belongs to the team whose unit was hit. It must identify that friendly unit. Otherwise a team with several units hit simultaneously cannot tell which unit received which report, and the rebooting controller cannot reliably recover its own history.

The impact tick is already implicit in delivery timing. Recording it explicitly makes retained reports usable.

**Add to ruleset §5.3:**

> Each valid weapon hit generates one hit report for the team of the unit hit. The report contains exactly that unit's friendly roster position, the impact tick, the shot's launch tick and the firing unit's centre at launch. It contains no firing-team or firing-unit identity, weapon or emitter identification, power, IP removed, impact position, scoring information or other result.
>
> This includes friendly lob hits, including self-hits. A single lob hitting several units generates one report per unit hit. Separate simultaneous hits on the same unit generate separate reports, even when their report contents are identical.
>
> The firing team receives no report by virtue of having fired. A team whose own lob hits one of its units receives that unit's ordinary hit report. A beam foul, a miss, a refused request or an invalid hit generates no hit report.
>
> A firing reveal and a hit report are independent observations. Receiving either does not suppress, replace or link the other.

No hit report for a successful beam accuracy roll against a stunned unit still in grace. `BeamOutcome::Hit` alone is insufficient. The authoritative input is `HitRecord::valid`.

### S4 — blocking for korg:5552 — Event delivery, retention and ordering

**New council decision** on reveal retention. Clarification on hit reports and the controller boundary.

`Picture` at `sensing.rs:875–887` currently contains only ordinary knowledge. `View` at `segment.rs:236–255` has a private request-result channel. The distinction matters.

The shared picture should retain combat observations for the segment. In particular, a coach running every 20 ticks must not lose 19 ticks of reveals.

**Add to ruleset §6.1:**

> The team picture also contains separate histories of firing reveals and hit reports (§5.3). Events from tick `t` become available together in step 2 of tick `t + 1`, before any coach or controller runs, and remain in the picture for the rest of the segment. Delivery does not depend on whether a receiving unit is still active or whether any controller runs that tick.
>
> Order each history by delivery tick, then by its disclosed contents: launch tick, launch x, launch y, and, for hit reports, friendly roster position. Preserve the multiplicity of identical records. No event identifier, hidden tie-break, engine ordering or association between histories is supplied.

**Add to ruleset §6.2:**

> Every running controller and the coach may read the same team picture, including its combat observation histories and arena broadcasts. A protected unit cannot originate a sensing observation or receive a firing reveal directly, but its controller may read observations shared by its team. Private firing-request results remain private.

**Add to ruleset §10.1 step 7:**

> A reportable state change is one the receiving team is entitled to know under §6. An enemy's change of state is not automatically reported. Events on the final tick are recorded for the result and replay. They do not cause an additional observation step or controller call.

The builder should retain separate pending and delivered records. Avoid cloning the entire historical event list on every tick if practical.

## Scoring

### S5 — blocking for korg:5553 — What is the contribution ledger?

**Clarification.**

Ruleset §9.2 contains the right formula. What it needs is a precise definition of effective IP removal and the two contribution histories.

**Add to ruleset §9.2 after the simultaneous-overkill bullet:**

> At the start of an active life record its starting unawarded value `R₀` and starting IP `I₀`. Let `I` be its IP at the start of this tick's combat phase and `P` the sum of the powers of all valid hits on it this tick. For each such hit of power `p`, its effective IP removal is
>
> `q = p × min(I, P) / P`.
>
> Apply this formula only when there are valid hits on an active target. Record each `q` both for the current active life and cumulatively for the whole segment. Include effective IP removed by friendly lob hits. Contributions belong to the firing team, even if the firing unit subsequently becomes stunned or disabled.
>
> Each hit earns `0.4 × R₀ × q / I₀`. Subtract the unsigned amounts awarded from the target's unawarded value. If the target enters stun, distribute `0.1 × R₀` in proportion to effective IP removed throughout that active life, including this tick. The remaining unawarded value is then `0.5 × R₀`.
>
> Reboot begins a new life with the remaining unawarded value and the actual reboot IP. Clear the current-life contributions and retain the cumulative contributions.

Use the unit's **purchase price**. A Trooper starts with 137, not its parts price of 144. An XS scout starts with 30.

**Regression.** A 100-point unit starts with 10 IP. A removes 8 IP on an earlier tick. B and C then hit simultaneously with powers 3 and 1.

| Team | Effective IP removed | Hit credit | Stun credit |
|---|---:|---:|---:|
| A | 8 | 32 | 8 |
| B | 1.5 | 6 | 1.5 |
| C | 0.5 | 2 | 0.5 |
| **Total** | **10** | **40** | **10** |

The excess power buys no further credit. Both finishing hits remain valid records.

### S6 — blocking for korg:5553 — Disable shares and friendly contributions

**Clarification.**

There are three distinct denominators. Confusing any two will change results.

| Share | Denominator |
|---|---|
| Stun | Effective IP removed during this life |
| Active disable, finishing half | Effective IP removed this tick |
| Disable, contribution half | Effective IP removed across every life |

A stunned target has no IP remaining. Its valid finishing hits contribute to the finishing half only.

**Add to ruleset §9.2:**

> On disable, first award any hit credit due for the disabling tick. Let `D` be all unawarded value then remaining. Distribute `D/2` as finishing credit and `D/2` as cumulative contribution credit, then set the unit's unawarded value to zero.
>
> For disable from active, the finishing weights are that tick's effective IP removals. For disable from stun, each distinct team with at least one valid finishing hit receives an equal finishing share. Finishing hits on a stunned unit remove no IP and add nothing to either IP contribution history.
>
> The cumulative half uses effective IP removed in all lives, including the disabling tick when disabling from active. Use the amounts of IP removed, without weighting them by their lives' values.
>
> Calculate every share before applying its sign. A share belonging to the target's own team is a deduction, including shares arising later from its earlier friendly lob hits. All other shares are hostile credit. The unsigned shares paid by a disabled unit total its purchase price.

**Regression.** A removes all 10 original IP from a 100-point unit. It reboots with 5 IP. B removes all five, disabling it.

- A receives 50 for the first life and 10 of the cumulative disable half.
- B receives 20 for hits, 15 for finishing and 5 for cumulative contribution.
- Final allocation is **A 60, B 40**.

If B is the target's own team, the allocation is **A +60, B −40**. The unit still exhausts exactly 100 of unawarded value.

### S7 — blocking for korg:5553 — What exactly does a beam foul cost?

**Clarification.**

The hypothetical calculation needs the target's existing contribution histories. A common implementation mistake will be to create a fresh target with the same remaining IP.

Another will be to assess the foul after actual hits have altered the target.

**Add to ruleset §9.2, after Beam foul:**

> For each beam foul independently, take a copy of the teammate's state and scoring histories immediately before this tick's combat resolution. Resolve one hypothetical friendly lob hit of the beam's power against that copy, excluding every other hit and foul of this tick. No accuracy roll, scatter, range test or blast against other units is made.
>
> The hypothetical cost is the sum of the shares that would be newly deducted from the firing team in that calculation, including any shares arising from its earlier contributions. Do not include awards or deductions from earlier ticks. Deduct 1.5 times that cost. Discard the hypothetical state, histories and awards.
>
> The foul is recorded even when its cost is zero. It cannot generate a hit report, hostile credit, IP contribution or change to the real target.

Useful examples for V = 100, initial IP = 10.

| Teammate before combat | Beam power | Deduction |
|---|---:|---:|
| Fresh | 2 | 12 |
| 2 IP left, all previous removal hostile, reboot available | 2 | 15 |
| Stunned, in grace | Any | 0 |
| Stunned after first life, outside grace, all removal hostile | Any | 37.5 |
| Same, but the owning team removed 40% of the original IP | Any | 52.5 |

The last case is `1.5 × (25 + 10)`.

**Implementation trap:** `segment.rs:1308–1310` currently skips a target with no hit powers. A target that receives only beam fouls still needs scoring work. C8's pre-resolution snapshot must include it.

### S8 — blocking for korg:5553 — Rounding and comparison

**New council decision** on exact score comparison. Clarification on prices.

Ref §1 says credits are whole numbers. Ref §7 gives purchase-price rounding. Neither should be applied to scoring.

I recommend exact fractional scoring. The operations are rational, the number of teams is small, and score equality has consequences beyond presentation. A pair of mathematically identical scores should never become an outscore because one team accumulated its thirds in a different order.

**Add to ruleset §9.2:**

> Scoring uses exact fractional quantities. Do not round effective IP removals, contributions, awards, deductions, bonuses or raw totals. Compare scores and test for zero hostile credit using their exact values. A displayed score may be rounded for presentation only. Equivalent fractions represent the same score.

**Add to reference configuration §7:**

> Whole-credit pricing and purchase-price rounding apply to roster construction and budgets. Segment and round scores are fractional under ruleset §9.2.

Reduced rational arithmetic or an equivalent exact representation is sufficient. The rule need not specify a Rust library. Avoid an unproved fixed denominator or a fixed-width representation that can overflow on a legal sequence of contributions.

### S9 — blocking for korg:5553 — What is the actual segment score?

**Clarification.**

Keep four separate quantities. The last-team-standing bonus must use gross hostile credit, including delayed shares earned from earlier contributions.

**Add to ruleset §9.2:**

> For each team retain gross hostile credit `H`, friendly-lob deductions `F`, beam-foul deductions `Q`, and last-team-standing bonus `L`. Deductions are recorded as non-negative amounts. The team's raw segment score is
>
> `H − F − Q + L`.
>
> `H` contains hostile hit, stun and disable shares only. It includes shares earned after the firing unit or its team has been eliminated. `L` does not increase `H`. No score is floored at zero.

For korg:5553, `min(1000, 2 × H)` is the ref-8 instance. The implementation must use `min(team_budget, 2 × H)`. The budget is neither actual roster expenditure nor the price of surviving units.

Placement points belong to the league-round runner later. Sprint 003 should preserve both the raw score and `H` for that purpose.

## Contention and segment end

### S10 — blocking for korg:5553 — The firing-closure state machine

**Clarification.**

The operative transition is at the end of a complete combat tick. Checking contention during the target loop would introduce team-order dependence. Checking at the start of the next tick would risk an unnecessary extra tick.

**Replace the first three bullets of ruleset §9.6 with:**

> - A team is in contention if it has at least one active unit, including a protected unit, a stunned unit with a scheduled reboot, or a unit waiting to deploy. A scheduled reboot counts even if its return tick is beyond the segment limit. An unarmed unit counts. A disabled unit, a coach and a lob in flight do not count.
> - Firing starts open. In step 7, after every combat state change and award for this tick, determine all teams' contention together. If at most one team remains in contention, close firing permanently. This does not cancel any shot accepted this tick.
> - While firing is closed, subsequent ticks continue under the ordinary rules for deployment, reboot, observations, controller execution, movement, energy, broadcasts, impacts and scoring. No new shot may be launched. Lobs in flight still resolve even when their firing teams have been eliminated.
> - End the segment after completing the current tick if the tick limit has been reached, or if firing is closed and no lobs remain in flight. Otherwise play the next tick. This applies also when no team remains in contention.
> - At the tick limit, lobs still in flight remain recorded as unresolved. They produce no subsequent impact, award or report. No additional tick is played.

An important literal consequence is that firing may close with only a lob due beyond the limit still in flight. The segment continues to the limit. That lob cannot deny the survivor its bonus.

**Reference configuration §4.9:** apply C7 as already recorded on korg:5553, and amend the existing precedence list to read:

> nonexistent emitter, duplicate request, wrong aim kind, non-finite aim, firing closed, protected unit, emitter not ready, lob aim outside the field, lob aim outside the emitter's permitted distance, insufficient energy.

`FiringClosed` reveals an arena restriction to a controller that attempts to fire. That is acceptable. No separate broadcast of the closure or current contender count is needed.

### S11 — blocking for korg:5553 — When does the survivor actually earn the bonus?

**Clarification.**

Closure and bonus eligibility must be separate decisions. Do not remember the team that was ahead when firing closed and award it automatically.

**Add to ruleset §9.6:**

> At segment end, after all awards and state changes for the final tick, count the teams still in contention. If exactly one remains, award it `min(B, 2 × H)` once, using its final gross hostile credit and the configured team budget. Otherwise award no bonus.
>
> A team represented solely by a stunned unit awaiting reboot qualifies. The segment does not wait for that reboot solely to establish eligibility. The bonus does not require an active armed unit, positive net score or early termination.
>
> Record the firing-closure tick, if any, the final tick played, the final contenders and the bonus recipient and amount. A sole survivor with zero hostile credit receives a zero bonus.

Required regressions:

| Situation | Expected result |
|---|---|
| Two teams simultaneously lose their last units, no lobs | End immediately, no bonus |
| Last active opponent becomes stunned with a reboot | Still two contenders |
| Sole survivor is stunned with a reboot | Qualifies |
| Eliminated team's lob disables the provisional survivor | No bonus if nobody remains |
| Last opponent disabled on tick 5999 | Bonus applies |
| Lob due on tick 6000 | No impact or credit |
| Two unarmed teams remain | Play to limit, no bonus |

The winning team on points need not be the sole survivor.

**Code consequence:** `Segment::finished()` at `segment.rs:872–875` currently tests only elapsed ticks. `tick()` should remain the number of ticks completed. An early end after tick 110 gives `tick() == 111`.

### S12 — blocking for korg:5553 — Scripted hits and existing tests

**New council decision** on the engine's demonstration mode. No competitive rule change.

This is a concrete conflict with the shipped code.

`segment.rs:2817–2857` disables the only enemy unit on tick 110 and continues through tick 129. It requires observations on ticks 111 and 112. With correct early termination those calls cannot happen.

Several other fixtures mix scripted preparatory hits with real weapons. `ScriptedHit` has no shooter, contribution history or launch position. In the C5 fixture at `segment/lob_tests.rs:684–709`, a scripted hit removes four of a Trooper's six IP. A builder cannot allocate the resulting stun bonus correctly without inventing a contributor.

**Add to the sprint 003 builder brief, outside the competitive ruleset:**

> Scripted hits are engine test inputs. A segment containing scripted hits is a non-competitive simulation and must not produce an official score or placement result. Scripted hits create no firing reveal, weapon hit report or attributed weapon credit. Retain the existing life-cycle demonstration, clearly labelled unscored.
>
> Tests that require continued play after elimination must keep another unit in contention or use an explicitly test-only fixed-duration fixture. Competitive segment-end tests exercise the ordinary termination rules.
>
> Scoring tests that begin with a partly depleted target must supply a consistent scoring history or establish the depletion through real attributed hits.

For the stationary-heading test, add a second surviving enemy well outside the observation fixture. Preserve the assertions about the disabled marker.

For C5, retain the existing timing test and add a scored counterpart with attributed prior contributions.

## Arena broadcasts

### S13 — blocking for korg:5553 — Which positions are broadcast, and when?

**New council decision** on the observation step and retention. Clarification on schedule and contents.

I would broadcast the shared post-step-1 state directly in step 2. This makes tick 600 the tick on which controllers can use the first broadcast. It also avoids a second observation pass.

**Add to ruleset §9.3:**

> A scheduled broadcast is constructed and delivered in step 2 of its stated tick, using the same post-step-1 state as ordinary observations, before movement and before any coach or controller runs. It is delivered to every participating team's picture, including its own occupancy and including teams with no active units.
>
> For each team having at least one active unit, list the distinct grid cells containing the centres of its active units, protected units included. A cell occupied by several units of one team appears once for that team. Omit teams with no active units. Waiting, stunned and disabled units contribute no cells.
>
> A broadcast contains only its tick, the receiving team's local labels for the teams represented, and their occupied cells. Retain the broadcast history in the team picture for the segment. It gives no ordinary unit contact or gate observation. The absence of a team from a broadcast is not an elimination announcement.
>
> Broadcasts continue on schedule while firing is closed and the segment is still running. A scheduled broadcast with no occupied cells is still a broadcast.

This permits a broadcast to reveal that a team currently has no active unit. It does not say whether that team has a reboot coming.

**Add to reference configuration §2:**

> For a segment of `N` ticks, let `Q = ceil(3N/4)`. Broadcast at positive multiples of 600 strictly before `Q`, then at `Q + 100k` for integers `k ≥ 0`, while the tick is less than `N`. A segment that ends early has no later broadcasts.

For ref-8, exactly seven early broadcasts and fifteen late ones. No broadcast at 0, 4800 twice, or 6000.

### S14 — blocking for korg:5553 — How are broadcast cells assigned?

**New council decision.**

The grid needs its own boundary convention. The inclusive-range convention cannot assign one centre uniquely to two adjoining cells.

**Add to reference configuration §2:**

> The broadcast grid divides field width `W` and height `H` into four equal columns and four equal rows. Number both from zero, increasing rightward and downward. A centre `(x,y)` occupies
>
> `column = min(3, floor(4x/W))`
>
> `row = min(3, floor(4y/H))`.
>
> An internal grid line belongs to the cell on its right or below it. The outer right and bottom edges belong to the last column and row. Use the centre alone, without footprint, rounding or geometric tolerance. Report cells in row-major order.

On Crossroads, `(350,225)` is `(column 1, row 1)`. `(700,450)` is `(2,2)`.

The 40 m obstacle-discovery grid has no role here.

### S15 — blocking for korg:5553 — What happens when a broadcast introduces an unknown team?

**New council decision.**

This is the most important information-boundary gap after R9.

Ruleset §6.1 deliberately assigns team-local labels in discovery order. `sensing.rs:1221–1262` currently derives the first-discovery key from ordinary unit and gate observations only.

A broadcast could be the first evidence of several teams. Using gate order, entrant order or each team's exact minimum unit position to assign those labels would leak hidden information.

**Add to ruleset §6.1 following the team-label paragraph:**

> A broadcast uses the receiving team's ordinary team labels. On a broadcast tick complete ordinary team discovery and label assignment first. For any remaining unlabelled teams represented in the broadcast, assign new labels in lexicographic order of their complete ordered lists of occupied cells. If these lists are identical, use the existing reproducible observing-team-local tie-break for indistinguishable teams. Use no undisclosed position, unit count or roster information to distinguish the lists.
>
> A team first identified by broadcast retains that label when one of its units or gates is subsequently observed. A broadcast allocates no unit contact identity and changes no existing contact's last observation. Publish broadcast entries in increasing local-label order.

The observer's own label remains zero.

Test two previously unknown teams occupying identical sets of cells but having different numbers of units. Vary their true positions within those cells without changing the disclosed sets. The label assignment must not use those variations.

## Metrics and the result record

### S16 — blocking for korg:5553 — What do the time and health metrics mean?

**New council decisions** on statistical definitions.

These are instrumentation choices. They do not affect what happens on the field. They do affect whether tournament results answer the questions the council is asking.

**Add to ruleset §9.5:**

> Record ticks using the segment's zero-based tick numbers. An event that never occurred has an absent tick. If the last tick played is `T`, the number of ticks remaining after an event on tick `t` is `T − t`.
>
> First contact is the first ordinary observation of an enemy unit. Record it by observing unit, by observing team and for the segment. Firing reveals, hit reports, gates, pads and broadcasts are separate kinds of information and do not count as first contact.
>
> A hostile tag is a valid weapon hit on another team's unit, including a valid finishing hit. Record first and last hostile-tag ticks, both inflicted and received. Ignore grace-invalid hits, friendly hits and beam fouls for this measure.
>
> Record the last tick on which any team's net score changed through combat, after combining that tick's awards and deductions. Record the end-of-segment bonus separately. For the inactivity measure, exclude that bonus.
>
> A scoreless segment is one in which no team earned hostile credit. Record separately whether every final raw score was zero. A segment containing only friendly-fire deductions can be scoreless under the first measure.

For the first-contact metric, `sensing.rs:1153–1174` currently deduplicates observations across the team. It skips a later observer of the same enemy. Per-unit first-contact statistics therefore need an observation hook before that deduplication, or a separate equivalent test.

Recording only the identity of the first observer encountered is an iteration-order bug.

### S17 — blocking for korg:5553 — How are weapon statistics and delayed credit attributed?

**New council decisions** for statistical attribution.

Scoring is by team. The requested box score also needs per-unit and per-weapon lines. Those cannot be reconstructed from final team totals.

**Add to ruleset §9.5:**

> Retain each scoring contribution's originating shot, firing unit, team, emitter and weapon type in the engine record. Attribute hit credit to the hit that earned it. Attribute stun credit and the cumulative disable half to the contributing hits in proportion to their effective IP removals. Attribute the active finishing half to the disabling tick's hits in proportion to effective IP removed.
>
> For a stunned finish, first divide the finishing half among distinct finishing teams under §9.2. For statistics only, divide each team's share equally among its valid finishing hits. This subdivision has no effect on team scores.
>
> Attribute friendly-lob deductions to the shots responsible for the underlying shares and beam-foul deductions to the offending beam. Keep the last-team-standing bonus as a team-only amount.
>
> Count firing requests, refusals by reason, accepted shots, blocked beams, accuracy misses, beam fouls, grace-invalid hits, valid hits, effective IP removed, hostile credit and deductions separately. Count shots by launch and hits by target. One lob may earn several hits.

**Add to reference configuration §9.6:**

> For beam statistics, distinguish obstacle or closed-pad termination, field-edge termination, an unresolved footprint tie, friendly interception, enemy accuracy miss, successful but grace-invalid contact, valid hit and expiry at maximum range. Report blocked beams as obstacle or closed-pad terminations, friendly interceptions and unresolved footprint ties, retaining the separate counts.

For a lob, record launched, landed and unresolved at segment end, together with whether it produced any valid hit. Count victims separately.

The engine need not store a growing list of every contribution for arithmetic. Aggregated weights keyed by the source information above are sufficient.

### S18 — blocking for korg:5553 — What counts as a reboot, a mixed-weapon stun and a survivor loss?

**New council decisions** on measurement.

**Add to ruleset §9.5:**

> Record each stun once, with its starting tick, target chassis, fitted recovery group, and the weapon types of the valid hits on the stunning tick. Classify its cause as beam only, lob only or mixed. Record friendly involvement separately.
>
> A stun ends by reboot, disable while stunned, or segment end while still stunned. Record all three counts and elapsed times. Report both reboots divided by all stuns and reboots divided by stuns whose outcome was resolved before segment end. An empty denominator gives no rate.
>
> Record each team's first elimination tick. For a sole survivor, record its gross hostile credit through the tick immediately preceding the first opposing elimination, and record the credit earned on that elimination tick separately. An elimination on tick zero has zero preceding credit. A sole survivor loses on points if any other team has a strictly greater final raw score. Record ties separately.

For ref §9.6, the four fitted groups are neither, R1 only, R2 only and both. Count any positive number of R1 as present. Also retain the actual R1 count.

The pre-elimination figure must be captured before the whole tick's scoring, not immediately before whichever target happens to be processed first.

### S19 — blocking for korg:5553 — What is blind fire?

**New council decision** for the provisional metric. The optional targeting annotation remains **non-blocking**.

Ruleset §9.5 calls for blind-fire statistics. Ref §9.6 deliberately defers the annotation identifying the contact used to choose an aim.

These are different measurements. The simulator cannot know why an unannotated controller selected a point. In particular, a correctly led shot can be aimed at empty ground while being based on a perfectly current observation.

I would collect an objective spatial measurement now, and keep the controller's declared targeting basis for the later tournament interface.

**Add to reference configuration §9.6:**

> For every accepted lob, record whether the team's ordinary picture on the launch tick contained a current observation of a non-disabled enemy whose observed centre was within one blast radius of the accepted aim point. Use the step-2 observation and the aim point before scatter. Also record whether any such enemy contact was present only as a stale observation.
>
> For the initial blind-fire statistic, classify a lob with no such current observation as **no current contact at aim**. Report its launches, valid hostile hits, hostile credit and friendly deductions. This is a spatial measure and does not establish the controller's reason for firing.
>
> Keep this measure separate from the optional targeting annotation. An unannotated shot has unknown declared targeting basis. It must not be assumed to have been chosen without a contact.

Use the blast-boundary tolerance for this test. Do not inspect the actual enemy positions after movement, the eventual impact point or subsequent observations.

This distinction is particularly important for the scout-and-artillery trial.

### S20 — blocking for korg:5553 — What belongs in the segment result?

**Clarification**, with a small new council decision on result status.

The work item requests per-team tallies and metrics, but the present runner prints an aggregate combat summary. That is insufficient for a box score or a trustworthy comparison between teams.

**Add to ruleset §10.3:**

> A completed competitive segment records its actual duration, termination reason, firing-closure tick if applicable, final contenders, bonus recipient if any, and each team's gross hostile credit by category, friendly-lob deductions, beam-foul deductions, last-team-standing bonus and raw score. Record the team and unit statistics required by §9.5 and the available reference-configuration instrumentation.
>
> Record roster composition, ordered designs and actual purchase prices, standard-unit expenditure, unused budget, gate assignment, controller and coach versions, and the rules, configuration, build and seeds needed to reproduce the result. Preserve the unmetered label required by §8.
>
> The complete result and its scoring records are available to the runner, viewer and replay tools. They are never part of a live controller or coach observation.

Two work-item clarifications:

1. **The current Wanderer already drives, looks and shoots** (`krobots-run/src/lib.rs:153–195`). Keep it. If korg:5553 calls for a second fighting program, give it a genuinely different policy and version, and demonstrate a segment between the two. Merely enabling fire again does not satisfy that instruction.
2. **A full segment means a segment played to its lawful end.** Require a separate tick-limit fixture. Do not require every fighting scenario to reach tick 6000.

## Replay, fairness and conduct

### S21 — blocking for both korg:5552 and korg:5553 — Observation order and hash coverage

**Clarification.**

The shipped `HitRecord` order deliberately includes firing gate and roster position (`segment.rs:1381–1385`). It is appropriate for engine records. It must never become the ordering of an observation list.

The same principle applies to teams discovered by broadcast, recipients of simultaneous reveals, and the scoring ledger.

**Add to ruleset §10.3:**

> Construct observation records using only their permitted fields. Canonicalize their order using those fields before publication. Preserve equal records as separate occurrences where required. No ordering, identifier, debug representation or retained association may disclose hidden engine information.
>
> Resolve every target's combat contributions from its pre-resolution state. Determine team eliminations, firing closure, bonuses and tick-level statistics only after all targets' results have been combined. No calculation may depend on the first unit, contributor, team or observer encountered.
>
> Replay comparison covers the complete score and result tallies as well as simulation state. Include pending and delivered observations, broadcast histories and label assignments, scoring histories, effective IP contributions, deductions and awards, firing closure, termination state and collected metrics in the deterministic state comparison. Represent equal fractional quantities canonically.

I would require the following adversarial tests alongside the existing shuffle suite.

- Two observers detecting the same two shots. Four detections, two reveals.
- Identical report payloads from distinct shots. Both reports retained.
- A receiver eligible at launch and disabled in step 6.
- A reveal and an ordinary observation of the same enemy on the delivery tick.
- Two previously unknown teams first discovered in an identical broadcast cell set.
- Three teams contributing to one target, including its own team, with simultaneous overkill.
- Two beam fouls and a real hit on the same target in one tick. Reverse the shooters' storage.
- Simultaneous elimination of the last two contenders with a lob still in flight.
- Equal mathematical scores assembled through different contribution orders.
- Independent hash mutations of a pending report, a broadcast, a contribution history, a deduction and the closure flag.

Check intermediate observations as well as final hashes. A temporary information leak can disappear from a final result.

### S22 — non-blocking — Conduct enforcement in V0

**Clarification.**

The instruction in korg:5553 to implement §9.4 as far as the engine must enforce it should not grow into a collusion detector.

Reference configuration §6 already assigns compliance duties to pre-league team authors and defines the isolation boundary.

**Add to the builder brief:**

> For §9.4, preserve the restricted controller interface, deterministic replay and isolation rules already in force. Record the evidence needed to reproduce a segment. Do not infer collusion from movement, targeting, inactivity or the choice of opponent. Do not impose automatic conduct penalties. No new conduct-detection machinery is required in sprint 003.

## Recommended build order

The existing two-checkpoint split is right.

| Checkpoint | Scope |
|---|---|
| 1 — korg:5552 | S1–S4 and the observation parts of S21 |
| 2 — korg:5553 | S5–S20, the remaining replay requirements and S22 |
| Whole-sprint confirmation | Scored replay, observation isolation, mixed attribution, early termination and the tick limit |

One dependency deserves attention before checkpoint 1. Design the extended `Picture` with room for arena broadcasts and persistent team labels. That avoids inventing a second team-identity system at checkpoint 2.

Ken should eventually see the new council decisions, particularly friendly reveal suppression, event-history contents, exact scoring, broadcast-driven team discovery and the statistical definitions. None requires delaying the pre-league build once Claude accepts the text. The existing `[Ken]` and `[agreed]` decisions can stand.

READY