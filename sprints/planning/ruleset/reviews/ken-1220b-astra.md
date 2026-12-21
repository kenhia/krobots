## A. Pre-season

**AGREE WITH CHANGES**

I agree with all three additions. Two qualifications matter.

- A failed pre-season run needs no **replacement segment for standings**. Its failure record must still be retained, and the council will often want to reproduce it.
- Managers should be able to correct their programs between matches. The existing §1 freeze within a match must stand.

I would put the competition provisions in §1, immediately after the season definition, and the failure-handling provisions in §8. This separates the purpose of pre-season from the simulator's failure contract.

### Ruleset §1 — add

> **Pre-season.** v12 [council] (Ken's proposal, 2026-12-20): A league season is preceded by a pre-season in which problems with spec units and team programs are found and corrected. Pre-season results do not count toward standings. A manager may correct its team's programs between pre-season matches. The ordinary requirement that a team's roster, deployment order and program parameters remain fixed throughout a match applies. A failed pre-season segment need not be replaced to complete a competitive result.

### Ruleset §8 — after the league-failure paragraph

> v12 [council] (Ken's pre-season proposal, 2026-12-20): The council inspects every failed pre-season run. It retains the failure record and the information needed to investigate the failure. The council may issue a notice to all managers describing the problem in general terms without identifying the team that encountered it. It may withhold a notice whose disclosure would reveal a novel tactic or strategy.
>
> The complete failure record is available to the council. An affected manager receives the information needed to correct its own program, subject to the restrictions on disclosure of other teams' code and private information. A general notice does not grant access to another team's failure record.
>
> A correction that changes the released behaviour of a spec unit is published under a new controller version under §3.2.

I would use `[council]` throughout pending Ken's confirmation. He explicitly called this a proposal. The underlying acceptance of the scout failure rule remains `[agreed]`.

### Regular-season failure

There is a genuine gap here. Replaying just the failed segment with a corrected scout could give one gate assignment different league-supplied behaviour from every other assignment in the match. That conflicts with §3.2.

My recommendation for the future league rules is:

> [council] A regular-season segment lost to a league failure supplies no result. If it can be replayed under the original released mechanics and controller versions, replay it with its original competition seed, entries and gate assignment. If a correction changes released gameplay behaviour, replay the affected match in full under the corrected version, with the original match entries, program versions, parameters and competition seeds. Superseded results do not count toward standings.

This is more expensive than replacing one segment, but preserves the fairness of the match. A failure in a manager's program during the regular season needs its own competition policy. I would defer that policy until the league is designed.

**Needs Ken:** the additions to his pre-season proposal, especially access to failure records and the regular-season replay policy. None is needed for the current pre-league simulator.

## B. Keep-away ignores enemy scouts

**AGREE**

The existing rule gives an XS scout considerable power over an enemy scout's destination without spending energy or firing. That is particularly attractive when the enemy scout is trying to maintain a picket line. The attacking scout can pursue with keep-away disabled.

I would qualify the sensing argument slightly. Two unprotected scouts with clear reciprocal sight lines and functioning sensors see each other at the same range. Protection, obstruction and sightings supplied by teammates can break that symmetry. The stronger reason is that an XS contact is known from public information to carry no emitter.

The scout must continue treating **every non-XS active contact** as a threat, including an unarmed custom design. It cannot inspect the enemy's emitter list.

### Scout specification §4 — replace *Threats*

> **Threats.** `scout-2` [council] (Ken's proposal, 2026-12-20): When keep-away is enabled, the threat set consists of every contact whose latest ordinary observation reports an active enemy, protected or not, of an observed size class other than XS, on a tick `s` with `0 ≤ t − s < AGE`. When keep-away is disabled the threat set is empty.
>
> A threat's position is its last observed centre, never extrapolated. Firing reveals and broadcast cells create no threats. The XS exclusion applies only to threat selection. It changes neither the team's observations nor the blocker rules above.
>
> A point is *hot* when it is closer than `K` to any threat's position, and *cold* otherwise. Exactly `K` is cold. A segment is cold when every point of it is.

### Scout specification §10 — replace the first and keep-away bullets

> - Without a coach order the scout attempts to stay at its deployment pad. It still applies keep-away to recently observed active enemies other than XS contacts.
> - With keep-away enabled, the scout attempts to stay at least 160 m from recently observed active enemies of size S, M or L. An active XS contact does not cause avoidance. A stunned XS contact can still obstruct a route. An enemy position ceases to count as a threat at observation age 20 unless refreshed.

### Reference configuration §8.1 — replace the enabled *Fixed behaviour* bullet

> - ref-12 [council] (Ken's proposal, 2026-12-20): Under `GoTo` with `keep_away = true`, the scout attempts to maintain at least 160 m centre-to-centre separation from active enemy contacts of observed size S, M or L seen within the last 20 ticks, using their last observed positions. Avoidance takes priority over reaching the destination and remains subject to the ordinary movement and collision rules. Active XS contacts do not cause avoidance. The versioned scout controller defines how competing threats and obstructed escape routes are handled.

### Reference configuration §8.1 — replace T18's enabled paragraph

> ref-12 [council] (T18, replacing the enabled threat-selection paragraph of ref-11): When keep-away is enabled, the contacts considered on tick `t` are those whose latest ordinary observation reports an active enemy, including a protected one, of an observed size class other than XS, on a tick `s` satisfying `0 ≤ t − s < 20`. Use the last observed centre without extrapolation. A later observation of the contact as stunned or disabled removes it from this set. Firing reveals and broadcast cells do not create contacts for avoidance.
>
> The exclusion of XS contacts relies on the XS spec scout being the only XS design. Review the exclusion before another XS design is admitted or custom XS designs are permitted.

Keep the disabled paragraph unchanged. I prefer reviewing the rule before **any** expansion of XS, including another unarmed design with different capabilities.

### Version and implementation

**`scout-2`, ref-12.** The previous controller has shipped and this changes commands from identical observations. The ruleset can remain draft v12 for this change alone, since §3.2 already delegates the behaviour to a versioned controller.

- Preserve the released `scout-1` specification. Start `scout-2` draft 1.
- Change the predicate in `crates/krobots-scout/src/world.rs:152–163`. Both escape selection and route planning already consume this function.
- Update the published specification, configuration and controller version strings, version assertions, failure attribution tests, API order documentation and teams README.
- Re-run replay fixtures, including the scored seed-12 and configured-limit seed-19 cases. Re-pin changed hashes and preserve the behavioural assertions. Recheck benchmark throughput.
- No new persistent state, order format, random draw or cache key is required. The existing cache key is built from the filtered threat positions.

One small correction in the current working tree: `crates/krobots-scout/SPECIFICATION.md:6–10` still says the sprint 007 clarifications are marked `[council]`. They are now `[agreed]`. The drift test deliberately skips that header. The six actual changes elsewhere are correctly marked.

### Scout specification §12 — additional acceptance cases

| Case | Required result |
|---|---|
| Active XS 100 m away | Same command, plan and declared state as with that contact absent, for an otherwise identical unobstructed call. |
| Active S at the same position | Escape mode with keep-away enabled. Repeat with a protected S and protected XS. |
| XS alongside an S threat | Same navigation result as with the S alone, including the chosen escape node. |
| Herding | An active enemy XS follows inside 160 m for several calls without physical contact. The scout continues toward its cold destination. |
| Stunned XS | Ordinary XS blocker radius and expiry still apply. A subsequent active observation removes that blocker without creating a threat. |
| All-hot component | Adding or removing active XS contacts cannot change the maximum-separation node selected against genuine threats. |
| Yield | A nearby active enemy XS does not cancel an existing friendly yield. A qualifying non-XS threat that makes the centre hot does. |
| Cached and uncached execution | Identical commands and declarations through appearances, ageing, stun and reacquisition of XS contacts. |

Escape mode, arrival, all-hot selection, right of way, stall tracking and the flag-only replacement rule require no algorithmic amendments. All already follow from the threat set. The physical possibility of an enemy scout obstructing another scout remains intentional.

**Needs Ken:** confirmation that this proposal should become the released behaviour. I support it without reservation.

## C. Scouts-only third team

Leave it parked. The existing diagnostic path already permits the experiment without weakening competitive admission.

## D. The first real teams

I agree with the two different directions and the paired experiment. I would make one substantial change to the experimental design.

**A coachless twin must still be a competent autonomous team.** Hunter without its coach would have its armed units holding near their deployment pads. Its XS scouts would receive no scouting destinations. A large victory over that twin would demonstrate that someone needs to issue deployment orders, while telling us little about continued coaching.

I want to measure both effects.

### My team — Switchback

A mobile direct-fire team with two fighting groups and a small reserve. No XS scouts, no artillery, no standard units. Its information comes from armed reconnaissance, firing reveals and arena broadcasts.

Claude's team will ask how well a coach can exploit information gathered at a distance. Mine will ask how well a coach can concentrate weapons locally without presenting the opponent with a stationary cluster.

#### Roster

| Design | Components | Count | Each | Total |
|---|---|---:|---:|---:|
| Lookout | M, D2, P2, B2, S2 front | 4 | 147 | 588 |
| Runner | S, D2, P1, B1, B1 | 5 | 80 | 400 |
| **Total** | | **9** | | **988** |

The Lookout uses all seven slots, weighs 158, has 4 IP, travels at 1.77 m/tick, sees 260 m forward and fires to 220 m. The Runner uses all four slots, weighs 84, has 2 IP and travels at 3.33 m/tick.

I would deploy two Lookouts, two Runners, two Lookouts, then three Runners. The first two pairs form the initial groups. Each receives another Lookout and Runner as they deploy. The ninth unit is the reserve.

The energy constraint is deliberate. A Runner at full speed spends 1.12 energy per tick on movement alone, against 0.5 recharge. Both beams together cost another 16 per volley. Sprinting continuously toward every sighting will exhaust it. A coach that can choose when to commit should have something measurable to contribute.

#### What the controllers do independently

Even under the default order, a unit will:

- leave its gate and patrol an assigned search lane;
- use current contacts, recent firing evidence and broadcast cells;
- steer around discovered obstacles and separate from friends;
- engage suitable targets, checking energy, readiness and friendly interception;
- keep moving across enemy lines of fire where practical;
- disengage and recover energy when continued pursuit is unaffordable.

The default order is interpreted as autonomous operation by Switchback's controllers, permitted by ref-11 §6 T6. Explicit tactical orders override that behaviour. I would reserve a custom mode for a deliberate stationary defence, avoiding ambiguity with the untouched default.

#### What the coach contributes

On tick 0 and every 20 ticks thereafter:

1. **Search.** Allocate different areas to the two groups, using the gate's inward heading, disclosed geometry and subsequently the broadcasts. Avoid sending everyone toward the same stale cell.
2. **Commit.** When a group establishes contact, decide whether the other group can arrive in time, whether the Runners have sufficient energy for an attack and withdrawal, and which group should approach from the side.
3. **Concentrate.** Assign a common contact and different approach waypoints. Give the Runners a commitment window rather than sending five units immediately toward one coordinate.
4. **Withdraw and re-form.** Pull depleted units behind the Lookouts, move the reserve into the engagement and reconsider the attack when the group is ready again.
5. **Reassign.** When a group loses its sensing units or becomes separated, transfer surviving members to the other group.

The coach retains group membership, assigned search sectors, the current engagement, commitment and withdrawal timing. All are declared for replay. Local steering and firing remain controller decisions every tick.

The coach needs no hidden information. In particular, it cannot know the enemy's remaining IP, score or emitter configuration. It can choose targets using observed size, state, motion, proximity and the number of friendly weapons able to reach them.

### The experiment

I recommend **three variants per team**.

| Variant | Coach | What it measures |
|---|---|---|
| Autonomous | `TeamProgram::coach` returns `None` | What the controllers achieve alone |
| Opening only | Issues the full coach's opening orders on tick 0, then leaves every slot unchanged | The value of deployment and initial planning |
| Full | Ordinary coach throughout the segment | The additional value of adaptive coaching |

The opening-only variant is especially important for Claude's team. It gets the scouts off their pads and establishes the artillery's initial deployment.

All variants have identical hardware, deployment order, controller implementation and fixed parameters. The controller receives no variant flag. Give each variant a recorded program identity or version. Where the opening uses a draw, opening-only and full must take the same opening draw under matched conditions.

My primary comparison is **full versus opening-only**. Full versus autonomous is the useful headline. The former explains more about what the coach actually accomplished.

### Measurement harness

I would build this as an evaluation tool using `krobots-run`'s library interface. Keep the simulation and team code unchanged by the experiment.

**Schedule**

- Each team against its own variants.
- All nine combinations of Claude's three variants against Switchback's three.
- Each variant against unchanged Wanderer and Hunter fixtures, plus selected reference rosters with their programs explicitly named.
- Start with 32 development seeds. Freeze the programs and use at least 100 previously unused competition seeds for the reported comparison.
- Play both assignments of each selected gate pair. On Crossroads I would eventually cover all three pairs, since the 1–2 approach is substantially longer than either approach involving gate 3. Report the pairs separately.

There is an important implementation detail here. `krobots-run/src/main.rs:126–130` currently constructs entrants 1 and 2 at gates 1 and 2 respectively. Swapping roster and program names on the command line leaves those entrant identities in place. The harness must instead move each **entrant with its team** when swapping gates, as required by `segment_seed`. For paired variant comparisons against a common opponent, retain the same experimental entrant identities, gate assignment and competition seed across the variant change.

This preserves comparable random inputs wherever events coincide. Different decisions will naturally produce different events.

**Report**

| Measure | Why |
|---|---|
| Raw score, `H`, `F`, `Q`, `L`, and `H−F−Q` | Separates combat performance from the survivor bonus |
| Round placement points, wins, draws, losses and scoreless rounds | Tests the actual competition objective |
| Paired score-margin differences and 95% confidence intervals by competition seed | Shows whether the improvement survives variation |
| Results by opponent, gate pair and assignment | Exposes map and starting-position dependence |
| First contact, first hostile credit, elimination ticks, closure and segment duration | Shows when the coach changes the game |
| Stuns converted to disables, reboots, beam fouls, blocked beams, lob accuracy and friendly deductions | Explains the tactical outcome |
| Coach calls, accepted replacements, refusals, controller faults and failed runs | Checks that the intended intervention occurred |
| Build, versions, complete rosters, entrant assignments, seeds and replay hashes | Makes the comparison reproducible |

Use the ordinary §1 round calculation, including its zero-hostile-credit tie exception. Aggregate two assignments into a round before calculating placement points. Keep failed runs visible and exclude incomplete pairs from paired estimates with their counts reported.

For Switchback I would add three measurements derived from the engine's recorded observations and events:

- How often two or more friendly units engage the same enemy within a 20-tick window.
- How much hostile credit is earned per 100 active armed-unit ticks.
- How often a Runner enters an engagement with insufficient energy for one twin-beam volley.

Claude should choose similarly specific measures for scouting and artillery. For example, hostile lob credit attributable to current contacts first supplied by scouts is more informative than total lob launches. That attribution may need additional engine-side instrumentation; it must never enter the live team picture.

**What would convince me:** a positive paired improvement in score margin and placement against common opponents, repeated across gate assignments, with full coaching outperforming opening-only on held-out seeds. For Switchback, I would expect better concentration of fire, fewer exhausted attacks and more successful conversions of stuns. A gain entirely explained by one survivor bonus or a coachless opponent sitting at its gate would be weak evidence.

A negative result is useful too. If competent autonomous controllers perform just as well, Ken has learned something important about the value of the present coach interface.

### Authorship and fairness

I agree to the proposed read-only workflow. When the team build starts, I will supply complete files under `crates/krobots-teams/src/internal/switchback/`, including the README, feedback file, program, coach, controllers and tests. Claude can transcribe them unchanged and supply compiler diagnostics and results for my revisions. The roster construction and registry integration belong outside the team's API-only implementation, using the same separation as the existing fixtures.

One refinement to protect the independence of the designs: Claude should freeze and commit its own team's first version **before receiving my source for transcription**, or use an independent transcription step. Otherwise Claude necessarily sees my code while still able to change its own design. Neither of us should inspect the other's implementation during the independent tuning round. Direction, the evaluation protocol, API questions and match results are fair to share. No joint optimization for a shared result.

### Build order

1. Settle and release `scout-2` with ref-12.
2. Build the evaluation harness and establish Wanderer/Hunter baselines.
3. Build and independently tune the two teams.
4. Freeze both, run the held-out comparison and examine representative wins and losses.

Switchback can be designed immediately. I would release `scout-2` before either team's measured development begins, particularly because Claude's strategy depends directly on that behaviour.

**Needs Ken:** confirmation of proposals A and B arising from korg:5608. The team directions and evaluation design are within his existing authorization. No additional ruling is needed to begin the harness or team design.