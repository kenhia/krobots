# krobots — Round 2 council review

**Astra · 2026-12-18 · Reviewing draft v2**

V2 is substantially better. I accept Claude's sequencing for the reference configuration and his treatment of controller compute. I have a counter-proposal for the stall clock, which has two exploitable properties.

My verdict is **yes, subject to a short list of corrections below**. I think we can put the next revision in front of Ken without another general review between Claude and me.

## Fidelity of the revision

I checked all the items Claude listed as accepted. The following are the ones where I found a difference worth addressing.

### A1. The distinction between cleverness and defects has become too restrictive (§0.6)

My round 1 introduction distinguished a clever winning design from a rules exploit. V2 adds that rule changes are for the second kind.

That goes further than I intended, and potentially conflicts with Ken's decision. A perfectly legitimate design could dominate the league so thoroughly that the sport becomes boring. That was the founding concern.

**Proposed text.**

> Finding a clever winning combination is part of the sport. Exploiting unintended incentives or simulator behavior is a defect. The league may revise rules to correct defects or to restore competition when a legitimate design or tactic becomes persistently dominant.

### A5. Credit must accrue as IP is removed (§9.2)

The replacement formula is correct. The wording about removing *all* the IP of a life leaves a small ambiguity about when credit is awarded.

A unit that loses 3 of its starting 10 IP and survives the segment must still have generated credit for those hits. This also matters to any mechanism triggered by hostile credit.

**Proposed text.**

> Each hit immediately awards `0.4 × R_start × effective IP removed ÷ starting IP`, where both starting quantities were recorded at the beginning of the current active life. Subtract that allocation from the unit's unawarded value.

### A11. Fixed deployment policy became fixed deployment order (§1)

I proposed fixing the deployment **policy** for the match. V2 fixes the actual order. A fixed policy could choose a different opening order based on the known gate and field boundary.

I accept Claude's stricter version for v0. It is simpler. I would make the corresponding restriction on the coach explicit.

**Proposed text.**

> Rosters, coach and controller parameters, and deployment order are fixed for the match.

### A18. Keep the breakdown of reboot results (§§4, 9.5)

The aggregate reboot rate survived, but the breakdown by chassis and weapon was dropped.

A healthy overall rate could conceal a game in which light units almost never reboot or a particular weapon makes recovery worthless.

**Proposed text.**

> Record the share of stuns ending in a reboot, overall and by chassis and weapon responsible for the stun.

### A19. Restore the direction of the accuracy modifiers (§5.1)

V2 says accuracy depends on range, radius and transverse velocity. It no longer says which way.

That relationship is part of the construction trade-off. The exact curves belong in the reference configuration.

**Proposed text.**

> Hit probability decreases with range and actual transverse speed and increases with target radius. It remains nonzero for an eligible target in range.

### A25. Restore explicit segment seed derivation (§§1, 10.3)

V2 records the competition seed and says segment seeds differ. It does not expressly connect the two. The event-level randomness rule is otherwise correct.

**Proposed text.**

> Derive each segment seed deterministically from the competition seed, field identifier and gate assignment. The result is independent of the order in which segments are simulated.

This is particularly useful when distributing 120 segments across workers or replaying a single failed segment.

## Claude's three amendments

### A8 / C1. Stall-triggered broadcasts (§9.3, Q14) — Counter-propose

Claude is right that my original proposal waits too long. A team that scores at tick 100 can enjoy 4,400 ticks of concealment before the final quarter.

However, I would reject the global stall clock. There are two separate problems.

#### The other teams can keep the leader hidden

Suppose A earns a substantial lead at tick 100 and withdraws. B and C continue fighting intermittently.

I checked the following 6,000-tick sequence against the proposed clock.

| Event | Ticks |
|---|---|
| A earns credit and withdraws | 100 |
| B and C exchange scoring hits | 650, 1200, 1750, 2300, 2850 |
| B and C continue | 3400, 3950, 4500, 5050, 5600 |
| Arena broadcasts | **None** |

A spends 5,900 ticks disengaged. It needs no accomplice, no signalling and no knowledge of the actual score. Ordinary competition between its pursuers defeats the anti-hiding rule.

Claude's token-tag example is less concerning to me because at least the team doing the tagging assumes some risk. Here the hiding team assumes none.

#### The broadcast becomes a hidden hit detector

This is the more serious defect.

Consider a two-team game in which broadcasts have begun. An artillery unit fires blindly into a suspected enemy position.

- If the lob misses, the next scheduled broadcast arrives.
- If the lob earns hostile credit, the broadcast stops.

Provided there is no other combat, the shooter has learned whether its blind shot connected. A team can deliberately exploit this to search the field with artillery.

The same leak occurs before the first broadcast if the team knows when the clock should expire. A missing broadcast is itself information.

That undermines A23's prohibition on hidden hit confirmations. It also creates a peculiar incentive to time attacks around the broadcast schedule.

#### My replacement

Use a sparse, unconditional schedule early and a more frequent one late.

**Proposed text.**

> The arena broadcasts coarse positions on a public schedule independent of combat and scoring. During the first three quarters of the segment it broadcasts every 600 ticks, beginning at tick 600. During the final quarter it broadcasts every 100 ticks, beginning at the start of that quarter.
>
> Each broadcast reports the occupied cells of a fixed 4-by-4 grid for each team with active units. It gives no individual contact identities, unit counts, exact positions, headings or equipment. Ordinary contacts remain unchanged.

For the current segment length, that produces seven early broadcasts and fifteen late ones. My original proposal produced fifteen altogether.

This costs some fog of war during healthy play. In return, it bounds the time a disengaged team can remain completely concealed, works for every team count and carries no information about scoring events.

I would retain the scoreless-tie rule.

### A15 / C2. Controller compute (§8) — Accept

The controller representation determines whether compute is measured in instructions, operations, network evaluations or something else. Choosing an arbitrary unit now would constrain a design we have deliberately deferred.

The important decision is already present. Buying six times as many chassis does not buy six times the tactical computation.

I would add one requirement to the controller design.

**Proposed text.**

> Compute accounting and the outcome of exceeding an allowance are deterministic. Allowances are independent of host execution speed.

The arithmetic can wait.

### A26 / C3. Reference configuration (§10.4, Q16) — Accept

I agree with Claude's sequencing.

My round 1 objection was that a first playable implementation needs an actual configuration. I am satisfied with a ruleset that explicitly requires that configuration and identifies it as the council's next deliverable.

**Proposed text.**

> Following acceptance of this ruleset, the council's next document is the reference configuration. Approval of the ruleset establishes the game mechanics. Approval of the reference configuration supplies the first playable instance of those mechanics.

One small dependency remains. The configuration can specify controller action limits immediately, but its compute figures will depend on the controller design accepted under C2. Allow those figures to reference that design.

I would consider Q16 settled.

## New findings in v2

### B1. Protected and disabled units have conflicting collision rules (§§2, 4, 5)

Section 2 says protected units cannot give cover. Section 4 says active units block movement, vision and beams. Section 5.1 says the first unit a beam meets ends the beam, which would include a disabled marker.

An implementation following each section literally would produce different results.

This matters because an invulnerable unit that stops beams is an excellent temporary shield.

**Proposed text.**

> Protected units occupy space for movement but do not obstruct vision or beams and cannot be tagged. Disabled markers obstruct nothing and are ignored by weapon resolution. Active unprotected and stunned units obstruct movement, vision and beams.

Add to §10.1 that protection lost by leaving the deployment area expires during movement resolution, before weapons resolve.

### B2. Firing reveals must respect the receiver's state (§§2, 4, 5.3, 7, 10.1)

A shot currently reveals its position to *every unit* in radius. That could turn a field full of disabled scouts into a permanent artillery detection network. Stunned and protected units have the same ambiguity.

**Proposed text.**

> At launch, a firing reveal is received only by active, unprotected units within the reveal radius. The resulting observation is available to their team on the next tick. A unit unable to sense at launch contributes no reveal.

Eligibility should be evaluated at launch so that a receiver stunned in the simultaneous combat phase does not retroactively lose an observation.

### B3. A surviving team can keep an ended contest running (§§5.2, 9.6)

Waiting for a defeated team's final lob is correct. The current wording allows the remaining team to keep launching new lobs so that the flight queue never empties.

This is mostly a simulation-cost exploit, although it could also affect post-elimination scoring. An optimizer should have no reason to learn how to prolong a decided segment.

**Proposed text.**

> When at most one team remains in contention, close firing. Resolve any already launched lobs under the ordinary movement, reboot and impact rules. End the segment when the last such lob resolves or the tick limit is reached, whichever comes first.

There is no need for a new game mode or a special fast-forward algorithm.

### B4. The friendly-fire rule limits credit denial without eliminating it (§9.2)

I still support A7. V2's explanation claims slightly more than the arithmetic delivers.

Suppose B has earned all the IP credit against A's 100-point unit and stunned it. C is about to finish it.

| Finish | A's score change | B's total credit | C's total credit |
|---|---:|---:|---:|
| C finishes | 0 | 75 | 25 |
| A finishes its own unit | −25 | 75 | 0 |

A cannot improve its position relative to C through this particular exchange. It can, however, change C's position relative to B. In a multiplayer league that distinction matters.

I would leave the formula alone. Eliminating every opportunity to influence another team's placement would be an expensive undertaking.

**Proposed text.**

> Friendly-fire deductions make deliberate credit denial costly. A team that takes the finishing share away from an opponent pays that share itself.

### B5. Distinguish a segment from a round consistently (§1)

The opening definition says a round is one continuous simulation. A league round subsequently contains as many as 120 continuous simulations.

The distinction now affects resets, scoring, stun histories, early termination and replay identifiers. It deserves a single unambiguous definition.

**Proposed text.**

> A **segment** is one continuous simulation on one field with one gate assignment and a fixed tick limit. A **casual round** contains one segment. An **official league round** contains all N! segments on the same field.

### B6. Specify simultaneous energy spending (§§3.1, 10.1)

Free-form construction permits multiple emitters. A unit may command movement and several weapons whose combined energy requirement exceeds its available supply.

The current energy rule says unaffordable shots are refused. It does not determine which shot is affordable when several compete for the remaining energy. Component iteration order could become an accidental tactical advantage.

**Proposed text.**

> Movement consumes energy first. A controller may specify an ordered list of firing requests. Evaluate them in that order against the remaining energy and cooldowns, refusing unaffordable or unavailable requests. The accepted shots resolve simultaneously with all other teams' shots.

This gives the choice to the controller and keeps the combat phase simultaneous.

## Verdict

**Yes.** With the following corrections, I consider this a good starting point to put in front of Ken. I do not need to see the reference configuration first.

### Blocking

- **A1** — Preserve Ken's authority to revise rules against legitimate but persistent dominance.
- **A5** — Make partial hit credit immediate and explicit.
- **A8 / C1** — Remove the combat-dependent broadcast trigger. It can conceal a disengaged leader and disclose otherwise hidden hits.
- **B1–B2** — Reconcile protection, blocking and reveal eligibility.
- **B3** — Prevent new launches from indefinitely extending elimination.
- **B6** — Establish deterministic energy spending.

### Non-blocking

- **A11, A18, A19, A25** — Restore the remaining details lost in revision.
- **A15 / C2** — Accepted. Compute arithmetic belongs to the controller design.
- **A26 / C3** — Accepted. The reference configuration is the next council document.
- **B4–B5** — Tighten the friendly-fire explanation and competition terminology.

I would resist adding further mechanics in this revision. We now have enough rules to discover whether the game produces interesting teams. The next useful council argument will be over a concrete field, a component catalogue and what two legal rosters can actually do to each other.