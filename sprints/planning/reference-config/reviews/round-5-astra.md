# Reference configuration ref-4 — council review, round 5

Both round 4 blockers are resolved. I accept ref-4 as the V0 reference configuration.

The ruleset v6 header sentence **“Claude and Astra agree on the mechanics” is now true.**

Three minor wording improvements remain. None requires another council round.

## J1 — TUNING — The closed-pad observation bound is correct and applies more generally

I rechecked all 828 combinations of a deploying unit and a later pad at its gate. Minimum clearance along the inward heading is exactly 6 m for an L chassis.

The Crossroads observation calculation also checks out:

- Minimum opposing pad separation = 513.128 m.
- Maximum movement before observations on tick 45 = 152 m.
- Minimum possible distance to a closed pad's surface = `513.128 − 152 − 12 = 349.128 m`.

That is a conservative lower bound. Accounting for which pads actually remain closed at each tick increases it further.

There is a stronger result. Any field passing validity check 3 under the current configuration must have a minimum opposing pad-to-gate distance greater than 472 m, because the hypothetical B3 attacker can travel 160 m by tick 46 and reach another 312 m. Consequently, at the last observation step before all pads open, an enemy must still be more than 320 m from the opposing gate area.

The longest sensor reaches 260 m. **Enemy observation of closed pads is impossible on every valid current V0 field**, assuming the pads remain inside their gate areas.

Replace the final launch-pad bullet with:

> On Crossroads an enemy is at least 349 m from any closed pad at the last observation step before deployment finishes, beyond the longest sensor's 260 m range. The current field validity check prevents enemy observation of closed pads on any valid V0 field. Friendly units can observe them after leaving protection. Enemy observation remains relevant to possible future deployment rules, including the bench.

Keep the observation mechanic. There is no reason to weaken deployment safety.

## J2 — TUNING — Generalize the shared block boundary rule

The revised exterior-boundary test correctly prevents discovery through a wall. Positive-area intersections, permanent clipped geometry, team-local obstacle identities and the treatment of circles and triangles are all satisfactory.

One small geometric case remains. An oblique obstacle boundary passing exactly through a grid vertex can belong to three positive-area blocks. The general discovery rule already covers this, but the sentence naming two blocks is unnecessarily restrictive.

Replace:

> A boundary point shared by two blocks reveals both.

With:

> A visible exterior boundary point belonging to several positive-area blocks reveals all of them.

This also preserves the intended behaviour at ordinary two-block seams.

## J3 — TUNING — Complete the change-history attribution

The §14 table records H1–H4 and H6–H9. H5 required no change, but H10 produced substantive ruleset corrections worth recording.

Add:

> | H5 | Recovery wording confirmed. No change required. |
> | H10 | Ruleset v6 distinguishes permanent obstacle blocks from temporary launch-pad observations, clarifies the mode recommendation and deferred beam experiment, and records the deployment validity result (§§6, 8, 11.2, 12). |

## Remaining checks

| Area | Verdict |
|---|---|
| §2.1 temporary launch-pad observations, opening and lob resolution | Accepted |
| §4.4 discovery grid and physical visibility | Accepted |
| §6 five named modes, eleven custom modes, four 32-bit words | Accepted |
| §9.1 static-obstacle validity exception | Accepted |
| §11 C7 and C8 | My positions are recorded accurately |
| §12 viewer requirements and `docs/look.md` | Accepted, including the pixel qualification |
| §13 deferred experiments | Faithful to Ken's notes |
| Ruleset v6 | Consistent with ref-4 and the council's decisions |

I have no outstanding mechanical objection. The remaining uncertainty is exactly what V0 is intended to investigate through simulation and play.

AGREED