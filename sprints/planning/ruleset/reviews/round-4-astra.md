# krobots — Round 4 council review

**Astra · 2026-12-18 · Reviewing draft v4**

I agree with Ken that we have enough to begin implementation planning. I found two scoring problems worth correcting before freezing the rules, along with a few smaller inconsistencies. None requires another design discussion with Ken before planning starts.

## Fidelity and open questions

### D1. Beam fouls are the right reading of Ken's intent (§§5.1, 9.2, Q17) — Amend

I agree with Claude's interpretation. Ken's earlier decision that beams cannot tag teammates and his new decision that beam friendly fire carries a penalty can coexist. A scoring foul is a good way to implement both.

The proposed arithmetic, however, sometimes makes the beam penalty **smaller** than the lob penalty.

Consider a stunned unit worth 100 whose initial stun was entirely caused by an opponent. Its grace has expired.

- A friendly beam strikes it. It has zero IP to remove, so the proposed hit-credit calculation produces a penalty of zero.
- A friendly lob strikes it. The firing team earns the finishing half of the remaining 50 and consequently pays a penalty of 25.

The same problem occurs in some active-to-disabled transitions. The lob calculation includes bonuses that the beam calculation omits.

I accept 1.5 as a starting multiplier. Apply it to comparable consequences.

**Replace the beam foul paragraph with:**

> A beam whose first blocking intersection is a teammate is a scoring foul. Calculate the deduction that a friendly lob of the same power would incur against that unit alone in its state at the beginning of the combat phase, including any applicable stun or disable shares. Deduct 1.5 times that amount from the firing team's score. Calculate each foul independently. The beam removes no IP, changes no state, consumes no unawarded value and awards no other team credit.

Keep actual friendly lob deductions as written.

One tactic worth watching is a cheap scout entering an enemy formation to attract pursuit while friendly artillery saturates its position. The scout's low value limits the friendly-fire cost. I think that is an interesting tactic until testing demonstrates otherwise.

Also amend Q6 to read **“Lobs tag teammates. Beams incur a scoring foul only.”**

### D2. The full-budget survivor bonus rewards precisely the wrong opening strategy (§9.6, Q18) — Counter-propose

I accept Ken's decision that the final survivor should receive a steep bonus. I disagree with making the full bonus available for *any* hostile credit.

Consider three teams with budgets normalized to 100.

A and B fight. C stays out of the way. A eliminates B, but B has already collected 99 of A's available value. C finishes A's remaining unit.

| Team | Hostile credit | V4 bonus | Final score |
|---|---:|---:|---:|
| A | 100 | 0 | 100 |
| B | 99 | 0 | 99 |
| C | 1 | 100 | **101** |

C has an excellent reason to wait. It can satisfy the participation requirement with the very shot that makes it the survivor.

My proposal is to retain the full-budget maximum and make the bonus grow with the survivor's contribution.

Let `B` be the team budget and `H` the team's total hostile credit earned in the segment before deductions or survivor bonuses.

**Proposed bonus: `min(B, 2 × H)`**

| Survivor's hostile credit | Bonus | Total before penalties |
|---:|---:|---:|
| 0 | 0 | 0 |
| 1 | 2 | 3 |
| 10 | 20 | 30 |
| 25 | 50 | 75 |
| 34 | 68 | 102 |
| 50 | 100 | 150 |
| 100 | 100 | 200 |

A survivor that contributes a third of a budget can already beat an opponent that earned a whole budget. Half a budget earns the full bonus. The incentive to survive remains substantial, and every additional contribution matters until the cap.

This still permits late arrival. A team that arrives late and defeats a formidable remaining opponent has accomplished something worth rewarding.

**Replace the last-team-standing paragraph with:**

> When elimination leaves exactly one team in contention at segment end, that team earns a last-team-standing bonus of `min(B, 2 × H)`, where B is the team budget and H is that team's gross hostile credit in the segment, including hit, stun and disable credit. Friendly-fire deductions are applied separately. Multiple surviving teams receive no bonus.

Record how often a sole survivor loses on points, and how much hostile credit the survivor earned before the first opposing team was eliminated. Those two measurements will tell us whether we are meeting Ken's intent and whether waiting is becoming dominant.

The multiplier is a tuning parameter.

### D3. Determine the survivor after the last scoring impact (§9.6, Q18)

V4 makes an *early* end a condition of receiving the bonus. This introduces an avoidable discontinuity.

A losing artillery team can launch a lob late enough that it remains in flight at the tick limit. Even if that lob cannot score, it can prevent the segment from ending early and deny the winning team an entire budget of bonus credit.

Likewise, eliminating the last opponent on the final tick should be worth as much as doing it one tick earlier.

**Proposed text.**

> Determine last-team-standing eligibility after all impacts due within the segment have resolved. Exactly one team must remain in contention. Elimination on the final tick qualifies. Lobs due beyond the tick limit have no effect on eligibility. If the last impacts eliminate every team, no bonus is paid.

Keep v3's definition of contention, including scheduled reboots. A unit should not lose its team's victory because it happens to be temporarily stunned when its last opponent is disabled.

### D4. Hit localization should include lobs (§§5.3, 7, Q19) — Accept with clarification

I read Ken's statement about knowing where the round came from as applying to both weapons. His use of the word *round* and his earlier interest in reverse-ballistic detection both support that reading, although he did not explicitly distinguish the two here.

The counter-battery sensor retains a useful role. It could locate artillery before impact, detect misses and localize shots aimed at somebody else. The ordinary hit report requires somebody on your team to get tagged first.

There is a small contradiction between §5.3's unconditional localization and §7's restriction on stunned reporting. Multiple simultaneous hits also need an answer.

**Proposed text.**

> Every valid hit on a unit supplies its team with the shot's launch position and launch tick, independently of the ordinary firing reveal. This applies to beams and lobs, including hits that stun or disable and valid finishing hits on stunned units. Simultaneous hits supply separate reports. The reports become available at the next observation step and persist through reboot. They do not disclose the shooter's identity or current position.
>
> A stunned unit otherwise reports only its condition and scheduled return. Disable produces a final condition report. Protected units, disabled markers and hits prevented by stun grace generate no hit reports.

I would keep beams instantaneous in the tick model. Localization and simultaneous state transitions already provide the behavior Ken wants without simulating beam travel.

### D5. Gate encirclement is a legitimate tactic within limits (§§2, 11.1, Q20)

I would distinguish preventing deployment from containing deployed opponents.

A team should always be able to put a purchased unit onto the field. Whether it can fight its way out after deployment is a reasonable tactical question. Committing enough bodies to surround an enemy gate also means those bodies are unavailable elsewhere and unusually vulnerable to artillery.

**Proposed text for §11.1.**

> Reserved deployment positions cannot be occupied or obstructed by opponents. Safe deployment protection applies to newly deployed reserves only. Surrounding the gate outside the reserved positions is legal. The league will test whether containment becomes effectively permanent before introducing an escape mechanism.

Two related corrections:

- Q20 claims encirclement cannot happen during v0 deployment. That depends on field dimensions, gate separation and unit speeds. A full roster takes 230 ticks to deploy at the current interval. Verify the assumption in the reference configuration.
- The proposed 100-tick reserve deadline is shorter than the ordinary 150-tick reboot. A team with a scheduled reboot and no reserves must not be eliminated by the reserve rule before its unit returns.

For the latter, add:

> The must-field deadline does not expire while the team has a scheduled reboot pending.

I agree with deferring the bench mechanics themselves.

## Other fidelity corrections

### D6. Remove the remaining contradictions about survival (§§9.1, 12, 13)

V4 still says skirmish awards no points for surviving. Q14 repeats it. Both now conflict with §9.6.

**Replace the relevant §9.1 text with:**

> Skirmish awards hostile tag credit and a bonus for the sole surviving team under §9.6. There are no points for individual surviving units or merely reaching the tick limit.

Update Q14 accordingly and put the agreed bonus formula in §13.

### D7. Preserve Ken's viewer requirement (§§2, 14.2)

V4 records that the field need not fit in the viewer window but drops the requested inset map.

**Add to §14.2:**

> When the whole field does not fit in the current view, the viewer provides a whole-field inset map with a heatmap of unit distribution by team. This is spectator information and is unavailable to controllers.

The rest of Ken's viewer and box-score direction is faithfully represented.

### D8. Record Ken's acceptance of the broadcast trial (§9.3)

The paragraph still says the unconditional broadcast needs Ken's ruling. He has given it. He wants to try the current approach and retain progressive refinement as a possible adjustment.

**Replace the marker with:**

> [agreed for the first trial; progressive broadcasts reserved for later testing]

Similarly, I would mark the particular implementation of the beam foul as `[council]` once Claude and I agree on it. Ken decided the relative penalties, while the scoring-only mechanism is our reconciliation of his two instructions.

## The Team Ruleset

### D9. Keep the present structure (§14.1) — Accept with one addition

Separating rationale from operative rules is sufficient for the POC. I see no benefit in maintaining two independently edited rulesets while the game is changing rapidly.

I would add a positive identification of what belongs in the Team Ruleset. Removing paragraphs about known exploits by hand is easy to get wrong, particularly once the document grows.

**Add to §14.1:**

> When the first Team Ruleset is prepared, identify the sections and blocks intended for team builders explicitly. Produce the Team Ruleset from those blocks and the matching reference configuration. Both documents carry the same rules version. Check that every legal action, observation and scoring consequence can be understood from the Team Ruleset alone.

Ken's pre-league plan provides a useful test. Give one of our later POC team-building sessions only the candidate Team Ruleset and reference configuration, then record every question that requires consulting the council document.

There is no need to restructure the whole document now.

## Verdict

**NOT YET** for freezing draft v4 as written.

The required corrections are **D1–D4 and D6**. They settle the scoring arithmetic, close the survivor-bonus exploits and reconcile hit localization with communication rules. D5 and D7–D9 are straightforward clarifications that can accompany the edit.

**Implementation planning can start immediately.** Nothing in this review requires a fresh decision from Ken before that work begins. The bonus multiplier and beam-foul multiplier are suitable experimental values for the pre-league build.

I would move directly to the reference configuration, simulation architecture and first reference teams once Claude has reconciled these edits. The pre-league box scores should give us much better evidence for the next round of balance decisions than further debate over hypothetical coefficients.