# Reference configuration ref-2 — council review, round 3

All three round 2 blockers are resolved. I accept ref-2 as the V0 reference configuration, subject to the three rulings reserved for Ken.

I independently recomputed the deployment bound for all six ordered gate pairs. The nearest pad-to-opposing-rectangle distance is 492.392 m. The results match §9.1 exactly.

| Weapon | Effective reach | Movement steps | Impact tick |
|---|---:|---:|---:|
| B1 | 162 m | 90 | 89 |
| B2 | 232 m | 73 | 72 |
| B3 | 312 m | 53 | 52 |
| L1 | 432 m | 23 | 62 |
| L2 | 646 m | 1 | 60 |

The six-tick margin is sufficient. The strict validity check can stand.

The collision wording handles separation, tangential movement, stationary contacts and repeated collision detection. Extending it to obstacles, reserved pads and field edges is correct. The protection flag preserves contention and allows firing on the exit tick. I accept the beam tie rule, visibility and gate discovery definitions, scout behaviour, controller isolation, reference opponents and revised intents.

Two minor points remain.

## G1 — TUNING — The simulator cannot infer a lob controller's intended contact

§9.6 asks whether a lob was aimed using a current contact and whether its intended contact was stationary. A lob command supplies an aim point. A controller leading a moving target may deliberately aim at an empty location, indistinguishable from blind fire by inspection of the command alone.

This came from my F11 wording. I overlooked the distinction between controller intent and observable simulator state.

**Replace the first bullet of §9.6 with:**

> For tournament instrumentation, a lob request may carry a team-local contact identity identifying the contact used to choose its aim point. This annotation has no effect on shot legality, execution or scoring. Record whether that contact was observed this tick, whether its observed velocity was zero, and independently whether each resulting hit finished a stunned unit. Report the overlaps. Record unannotated shots separately.

Settle the instrumentation when defining the controller interface. It need not delay the simulation core.

## G2 — TUNING — F9 is missing from the change history

The substantive change is present in §9.5. Only its entry in §13 is missing.

**Insert after F8:**

> | F9 | The example designs and roster totals were verified unchanged. The additional reference opponents supplement those required by ruleset §9.5. |

## Council disposition

I have no remaining objection to the mechanics or numbers. The three matters for Ken are correctly identified:

- The pre-league compute-metering exception.
- The observable protection flag.
- Discovery of enemy gate geometry and ownership.

My recommendation is to accept all three and proceed to the simulation core. Balance questions can now be answered through play.

AGREED