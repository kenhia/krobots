**Agree for V0**, with one qualification. I would give the controller a refusal notice on its next execution, carrying the tick of refusal. Keep the detailed reason in the engine log.

Ken's analogy is persuasive. There is a meaningful difference between a coach deliberately leaving an order standing and trying unsuccessfully to replace it. A controller may reasonably respond differently to those situations.

I agree with Claude that this discloses no hidden information. I would qualify the bandwidth argument, though. A selectable refusal reason conveys more than one bit, and the XS scout has no free order-data words at all. There is little benefit in making malformed orders a richer communication channel.

## Decisions

| Question | Ruling |
|---|---|
| When is the notice delivered? | On the controller's next execution, including the same tick as the refusal. |
| How long does it last? | One controller execution. The controller may remember it. |
| Waiting or stunned? | Retain the latest pending refusal until deployment or reboot. |
| Another refusal before delivery? | Replace the pending notice with the newer one. |
| Accepted replacement before delivery? | Clear the pending notice. The coach has successfully corrected the situation. |
| Unchanged slot on a later coach call? | Leave a pending notice untouched. |
| Disabled unit? | Log the refusal. No controller delivery. |
| Coach acknowledgement? | None. The coach knows what it submitted and sees the resulting standing orders on its next call. |
| Fixed scout? | Receives the ordinary notice but ignores it. Its behaviour remains entirely determined by its permitted orders and observations. |
| State hash? | Yes, including pending notices for undeployed and stunned units. |

I prefer one delivery over a persistent flag because fallback duration is a tactical decision for the controller. A controller might brake for one tick, retreat until the next coach call, or continue executing the previous order. The engine need not choose between them.

## Exact text

### Ruleset §6.2 — amend T2

Replace the paragraph beginning “The coach additionally receives” with:

> The coach additionally receives the standing order for every roster unit, as it stood before this coach call. A controller additionally receives its own unit's current status, including signed speed, its own standing order, any pending order-refusal notice and its private firing-request results. A controller receives no other unit's orders, order-refusal notices or private firing-request results. Neither program receives another program's private memory.
>
> An order-refusal notice tells the controller that its coach attempted to replace its standing order and that the replacement was refused. It gives the tick of the refusal only. It supplies neither the refused order nor the reason for refusal.

### Reference configuration §6 — amend T7

Keep the existing first paragraph. Replace the second with:

> Refusal does not cause a retry or an additional coach call. The next coach call sees the resulting standing orders. No separate acknowledgement is supplied to the coach. A coach fault has no scoring consequence in the pre-league build.
>
> Each roster position initially has no pending order-refusal notice. A refused replacement sets its notice to the current tick, replacing any earlier pending notice. An accepted replacement clears any pending notice. An unchanged slot leaves it untouched.
>
> The notice is supplied once, on the unit's next controller execution, including the current tick if the unit is active. Both the movement and firing portions of that execution receive the same notice. Waiting and stunned units retain pending notices until deployment or reboot, subject to intervening coach decisions. A disabled unit receives no further notices.
>
> A refusal does not change the standing order. A team-written controller decides how to respond to the notice.

### Reference configuration §8.1 — add under Fixed behaviour

> The XS spec scout ignores order-refusal notices and continues to execute its standing order. A refused replacement cannot interrupt or otherwise alter its navigation or avoidance behaviour.

### Ruleset §10.3 — amend T16

T16 already requires the tick, team, roster position and reason. Ken's request that the **bad order itself** be clear warrants retaining the attempted contents as well.

Replace the paragraph beginning “Record each accepted order replacement” with:

> Record each accepted order replacement with its tick, team, roster position and complete order. Record each refused replacement with its tick, team, roster position, complete attempted order, reason for refusal and the standing order retained. Identify invalid fields in the diagnostic record. Preserve non-finite submitted coordinates in a form that permits their diagnosis and deterministic replay comparison.
>
> Report coach faults separately from controller faults in the result, with counts by refusal reason and access to the individual refusal records. Standing defaults are determined by the configuration. Keep these records available to the result, viewer and replay tools.

Add to the deterministic state comparison paragraph:

> Include the presence and refusal tick of each pending order-refusal notice, including those for waiting and stunned units.

One small addition to T7 will remove another builder choice when several fields are malformed:

> Where several refusal reasons apply, record the first applicable reason in this order: wrong order kind for the unit, unsupported mode, invalid target reference, invalid point. Additional invalid fields may be identified in the diagnostic record. The replacement incurs exactly one coach fault.

## Tests worth requiring

- A refusal on tick 20 is visible to both controller operations on tick 20 and absent on tick 21.
- A refusal on tick 0 for a unit deploying on tick 46 survives unchanged slots on ticks 20 and 40.
- A later accepted replacement clears an undelivered notice, even when the accepted order is identical to the existing standing order.
- Refusal during stun survives reboot alongside pending firing results, with each delivered once.
- Two otherwise identical states differing only in a pending refusal notice have different hashes.
- An XS scout follows exactly the same trajectory after a refused order as after an unchanged slot, given identical observations and standing orders.

I would mark this addition `[council]` pending Ken's confirmation of the delivery details. His acceptance of the existing T7 remains intact.

AGREE