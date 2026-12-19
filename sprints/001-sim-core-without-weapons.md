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

#### 5520 — field, static obstacles, gates, validity checks

What landed in `krobots-sim`:

- `geom`: points, rectangles, circles and convex polygons (either winding
  accepted, concave and degenerate refused), point and segment distances,
  separating-axis overlap with and without touching. Shapes are closed.
- `field`: a field is data: bounds, gates (area, inward direction, pads in
  deployment order) and numbered static obstacles. `Field::crossroads()` is
  ref-4 §9.1. Pads come from the gate's 30 m cells and are sorted by the
  §9.1 rule, and tests compare all three gates against the written-out
  table. Closed launch pads are not in the obstacle list (§2.1).
- `validity`: `check_field` runs well-formedness plus the four §9.1 checks
  and returns every violation. `earliest_impacts` computes the check-3 bound
  for every ordered pair of gates and every catalogue emitter from the
  catalogue and match parameters, not from typed-in figures.

Tests: Crossroads passes all four checks; its figures (gate centres 1160 and
688 m, nearest pad 492.4 m for 1–3, 2–3, 3–1 and 3–2, diagonal 1664 m)
match; the earliest-impact table (B1 89, B2 72, B3 52, L1 62 launching on
22, L2 60 launching on 0) is reproduced on all four nearest pairs; the
attacker's travel matches the `4n(n+1)/30` and `4n − 28` closed forms. One
failing field per check: a field cut in two, a 22 m gap between discs
(26 m passes), an obstacle in a gate (touching passes), overlapping gates,
gates too close for check 3, check 3 failing at exactly tick 46 (strict),
an 800 × 600 field for check 4, and malformed gates. Listing gates in
another order gives the same verdict.

Readings taken:

- The check-1 route search is a 1 m grid with every step tested as a swept
  segment, so it is sound (a route it finds is real) and not complete (a
  corridor within about a metre of 24 m may be missed). Crossroads has no
  corridor that close.
- Check 3 "a shot after `n` movement steps launches on tick `n − 1`" is
  read with a floor of tick 0, which is what the table's L2 row (0 m to
  travel, launch on tick 0) already does.
- Well-formedness beyond the four checks: a gate must have at least 24 pads
  (ruleset §2, "enough reserved deployment positions for a full roster"),
  each pad inside its gate area, and the gate area inside the field. The
  last is not written anywhere; a gate outside the field would put pads
  off the field. Flagged as A5 below.

Ambiguities found:

- **A2. Check 1's endpoints.** ref-4 §9.1: "Every gate has a route to every
  other gate wide enough for an L chassis (24 m)." It does not say from
  where to where. Built as gate-area centre to gate-area centre
  (`validity::route_endpoint`), the narrowest reading. "From every pad" or
  "from any point of the area" are the alternatives.
- **A3. Does touching count as overlap in check 2?** ref-4 §9.1: "No static
  obstacle overlaps a gate area, and gate areas do not overlap." Built as a
  shared region of positive area, so touching passes
  (`validity::TOUCHING_IS_OVERLAP = false`).
- **A4. Pad order is defined only for axis-aligned gates.** ref-4 §9.1:
  "pads furthest along the inward heading first, then by the other
  coordinate ascending." "The other coordinate" has no meaning for a
  diagonal inward heading, so a field can state only the four axis
  directions (`field::Inward`).
- **A5. Must a gate area lie inside the field?** Not stated; built as a
  well-formedness requirement (`FieldViolation::GateOutsideField`). Likewise
  nothing says whether a static obstacle may extend past the field edge;
  that is not checked.
- **A6. Three checks or four?** The work item says four, the overseer's
  brief says three, ref-4 §9.1 lists four. All four are built.
