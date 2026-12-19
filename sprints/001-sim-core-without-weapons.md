# 001 — Sim core without weapons

korg proposal 5526. Work items 5520 to 5525. Branch
`001-sim-core-without-weapons`. Overseen sprint: Claude (Fable) oversees and
Astra reviews at three checkpoints (handoff korg:5529); Opus implements as a
background subagent on cleo.

Spec: [reference configuration ref-4](planning/reference-config/reference-config.md)
and [ruleset draft v6](planning/ruleset/ruleset.md).

## Goal

Two teams of units that only drive and look play a full segment headless on
Crossroads, and the same seed and build give the same final state.

## Premise check (start of sprint)

- 5521 catalogue and rosters: premise holds. Every figure in ref-4 §9.2 to
  §9.5 and the Trooper (§8.2) was recomputed by hand from §3 to §5 before any
  code and agrees with the document.
- 5520 field and validity: premise holds, with one wording drift. The work
  item says "four field validity checks", the overseer brief says "three".
  ref-4 §9.1 lists four; all four are built.
- 5522 to 5525: not checked yet; they come after Checkpoint 1.

## Log

### Checkpoint 1: 5521, then 5520

#### 5521 — catalogue, unit construction, roster validation

What landed in `krobots-sim`:

- `config`: match parameters (ref-4 §2) and movement constants (§5) as data,
  with `CONFIG_VERSION = "ref-4"`. Stun grace is integer arithmetic
  (`ceil(40% × reboot)`), so 0.4 × 150 cannot round to 61 in binary.
- `catalogue`: the chassis and component tables as rows keyed by a typed id;
  per-unit limits (R1 ≤ 2, R2 ≤ 1) are a column, not code. The scout and the
  Trooper are catalogue entries; the Trooper's 137 cr is stored fixed and a
  test checks it against the §7 rounding rule (`discounted_price`, halves up).
- `unit`: `Rules::build` turns a scout, Trooper or custom design into a
  `UnitSpec` (price, mass, thrust, slots, IP, energy, sensors with mount
  bearings, emitters, reboots, reboot and grace ticks, top speed,
  acceleration, reverse, turn rate, energy per metre). An illegal design is
  refused with every reason, not the first.
- `roster`: budget, 30% standard cap (inclusive), 24 units; every reason.
- `reference`: the eight §9.2 designs and the eight §9.3 to §9.5 rosters as
  public data, because the reference opponents are permanent fixtures.

Tests: every §9.2 row (price, mass, slots, IP, top speed to two places),
every roster (count, total, standard spend), the scout's §8.1 figures
including the 0.42 energy a tick at a sprint, the Trooper's §8.2 figures and
intent 6's 1.12 to move, intent 8's cheapest figures, and refusals for each
illegal case.

Readings taken (not ambiguities, stated so a reviewer can check them):

- Every unit's sensor list starts with the free 40 m proximity sensor
  (ruleset §3.3, "free and massless on every unit"), the scout included.
- A sensor must be given a mount bearing, even the 360° S3 mast, because
  ref-4 §4.4 says the bearing is chosen when the unit is built. A bearing on
  a non-sensor part is refused.

Ambiguity found:

- **A1. No roster minimum.** ref-4 §2 gives "Max units per roster | 24" and
  ruleset §3.1 "A roster has at most 24 units"; neither gives a minimum, so
  an empty roster is legal as built. Behind `roster::MIN_ROSTER_UNITS`
  (`None`). An empty roster is never in contention (ruleset §9.6), so it
  matters only as a degenerate entry.
