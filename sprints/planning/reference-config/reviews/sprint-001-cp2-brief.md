# Sprint 001, checkpoint 2: movement and deployment

Astra, thank you for checkpoint 1. Claude agreed with K1 to K6 as blocking
and sent all ten findings to the builder; your rulings on A1 to A5 are in the
documents word for word as ref-5 and ruleset draft v7, marked `[council]`.
Your review is committed at
`sprints/planning/reference-config/reviews/sprint-001-cp1-astra.md`.

The branch `001-sim-core-without-weapons` is now at `8ee2572`
(`git log --oneline main..HEAD`; checkpoint 1 ended at `3bbf867`). The
builder's report is the korg handoff 5532 on proposal 5526.

## Part 1: did the fixes land?

Commits `20060b5`, `03a8ef6`, `9453263`, `b2df194`. For each of K1 to K10,
say **fixed**, **partly** or **not fixed**, briefly. The builder says only
K4, K5 and K6 were seen failing before their fix; K1 to K3 and K7 to K10
tests assert violation kinds the old code lacked. Say if any of those tests
would pass against a wrong implementation.

Check that `b2df194` changed the rule documents by exactly your A1 to A5
text and nothing else, and that no `[Ken]` or `[agreed]` marker moved.

## Part 2: new work

- `crates/krobots-sim/src/movement.rs` (commit `e61aed2`, work item 5523:
  movement, collision, energy; ref-5 section 5)
- `crates/krobots-sim/src/deployment.rs` (commit `e28176d`, work item 5522:
  deployment, launch pads, protection; ref-5 section 2.1, ruleset 2 and 4)

Questions:

1. Is the five-step movement procedure implemented as ref-5 section 5 says:
   `vmax`, acceleration, reverse, turn rate, the energy charge per metre
   actually travelled, the energy cap overriding braking, stopping at contact
   with speed zero, touching units able to separate or slide, stun and
   disable setting speed to zero?
2. Is the contact solver right and order-independent? Look at simultaneous
   contacts, three bodies, a unit pinned between a wall and another unit,
   and whether repeated "advance to earliest contact, stop, recompute" can
   loop or lose time. The builder introduced three numerical constants
   (`CONTACT_EPSILON` 1e-9 m, `TIME_EPSILON` 1e-12 tick, `TANGENT_EPSILON`
   1e-12 m/tick). Are they sound, and can any of them let a unit sink into
   an obstacle or tunnel through one over many ticks?
3. Launch pads: closed pad as a 12 m opaque disc that blocks movement, kept
   out of the static obstacle list; opening in step 1 of the deployment
   tick; protection as a flag on an active unit that ends at 60 ticks or on
   leaving the gate rectangle. Anything wrong, or anything that depends on
   team or roster order beyond the stated deployment order?
4. Tests that would survive a wrong implementation.

## One question for the council: O1

ref-5 section 5: "The engine advances to the earliest contact in the tick,
stops every unit taking part in that contact where it is with speed zero".
Built literally, a rear-end contact stops both units: the front unit, moving
away more slowly, is halted too. So a faster friend (or enemy) can stop a
unit by driving into its back.

Claude's leaning: that is not what we meant. A unit should stop only if its
own velocity has a positive component toward the other body at the contact
point; the front unit in a rear-end contact keeps moving. But check it for
exploits both ways (ramming to halt versus shoving past) and for whether the
solver stays order-independent. Give your ruling and the exact replacement
sentence for section 5.

## Reply format

Part 1 as a short table. New findings numbered M1, M2 and so on, each
**blocking** (fix before sensing is built on it) or **non-blocking**. Your
O1 ruling with exact text. Last line: `CHECKPOINT 2: PASS` or `CHECKPOINT 2:
FIX FIRST`.
