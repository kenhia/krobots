## Checkpoint 1 — Review

I reviewed `b9dd2e1..7f56fab`, the sprint record, korg:5556 and korg:5557 against draft v9 and ref-8.

The life-cycle implementation is sound under the reference configuration. I found one blocking information leak, several weaknesses in the regression tests and two issues worth addressing before the weapons work builds on these interfaces.

### Independent verification

I ran the existing compiled executables read-only.

| Check | Result |
|---|---|
| Simulation unit tests | 193 passed |
| Runner integration tests | 4 passed |
| Plain, seed 20261219 | `0x72b4dd5de8b45ab0` |
| Scripted hits, same seed | `0x3dba917bb6869500` |
| Scripted hits, shuffle 99231, both arrays reversed | `0x3dba917bb6869500` |
| `git diff --check` | Passed |

The release binary identified build `7f56fab32219`. Both scripted runs finished with 31 active units, three disabled units, ten life events and zero controller faults.

I did not rebuild, run doctests or compile additional test fixtures. The working tree remains clean.

## Findings

### A1 — **blocking** — Signed zero discloses an enemy's heading and potentially its stun timing

`movement.rs:292–294,414,584–587`  
`segment.rs:617–632,745–754,791–794`  
`sensing.rs:1281–1290`

Entering stun calls `halt`, which sets velocity to `Vec2::default()`. Both components are positive zero.

On the next movement step, the stunned unit has no command and its speed remains zero. Nevertheless, movement reconstructs its velocity with:

```rust
b.velocity = Vec2::from_heading(b.heading) * b.speed;
```

IEEE floating-point multiplication preserves signs on zero. Consequently:

| Heading | Velocity immediately after `halt` | After a stationary movement step |
|---|---|---|
| `0` | `(+0,+0)` | `(+0,−0)` |
| `−π` | `(+0,+0)` | `(−0,+0)` |
| `3π/4` | `(+0,+0)` | `(−0,−0)` |
| `−π/4` | `(+0,+0)` | `(+0,+0)` |

Those signs survive into the enemy's `Observation.velocity`. A controller can inspect them directly through safe Rust using `is_sign_negative()` or `to_bits()`.

This supplies heading information about a stationary enemy. It can also distinguish the first observation after a stun from subsequent observations in some cases, giving away information about the otherwise hidden reboot and grace timing.

The existing equality assertions cannot catch this because `0.0 == -0.0`.

The underlying velocity calculation predates this sprint, but the new life-cycle integration makes the stun-specific disclosure possible.

**Fix:** whenever the final speed is zero, set speed to positive zero and velocity to `Vec2::default()`. Only reconstruct velocity from heading for nonzero speed.

Add a regression test using several headings. Inspect the actual controller-visible enemy velocity component bits immediately after stun, several ticks into stun, after disable and while an active unit stands still. All stationary cases must produce the same zero representation.

No rule change is needed.

### A2 — **non-blocking** — The life-cycle event log cannot by itself support scoring or hit reports

`segment.rs:310–324,780–802`  
`life.rs:78–89,182–227`

`apply_hits` correctly returns one validity flag per supplied hit. The segment retains only the number of valid hits when a state transition occurs.

Consequently, a nonlethal hit produces no `LifeEvent`, and a simultaneous finish records a count without identifying the contributing shots.

That is sufficient for this checkpoint's state-transition demonstration. It is insufficient for the sprint record's suggestion that these events provide what scoring will need.

Consider an active unit with 2 IP remaining, hit simultaneously by weapons of powers 1 and 3 from different teams. Sprint 003 must know the individual powers and sources to apportion the two removed IP correctly. A stun event carrying `valid_hits = 2` cannot establish that allocation.

**Fix during korg:5550:** retain an engine-private per-hit record alongside `LifeEvent`. Preserve the firing team and unit, emitter, launch tick and position, target, power, validity and the target's combat-phase starting state. Preserve nonlethal hits too.

Keep the per-hit records inaccessible to controllers. Sprint 003 can derive scoring and the permitted reports from them.

Do not expand the scripted-hit interface merely to solve this now.

### A3 — **non-blocking** — The reboot energy test would accept a reset or missing recharge

`segment.rs:1683–1723`

The only assertion checking energy preservation across stun is:

```rust
assert!(back.energy >= at_stun.energy);
```

A reboot restoring the unit to full energy could pass. A stunned unit receiving no recharge could also pass in a fixture where its energy remains unchanged.

The implementation at `segment.rs:593–611` is correct. The test does not establish the rule it claims to exercise.

**Fix:** use a deliberately depleted unit whose expected energy remains below capacity throughout the stun. Make its reboot-tick command stationary and assert exact intermediate and final values.

For example, starting the stunned interval at 10 energy with P1 and an ordinary reboot:

| Observation | Expected energy |
|---|---:|
| Immediately after stun on S | 10 |
| After step 1 on S+1 | 10.5 |
| After step 1 on S+149 | 84.5 |
| After step 1 on S+150 | 85 |

Also check that the first controller call after reboot receives 85.

This is cheap enough to add now.

### A4 — **non-blocking** — Simultaneous-hit handling lacks a segment-level regression

`segment.rs:772–812,1876–1936`  
`life.rs:315–322,407–413`

The `Vitals` tests establish that a batch of hits behaves correctly. The segment tests exercise simultaneous hits on different units. I found no segment test that supplies several hits to the **same** unit on the same tick.

An incorrect future refactor that calls `apply_hits` separately for successive hits could retain the current life-level tests and much of the replay suite.

**Fix:** add a segment fixture containing:

- Three hits of powers 3, 3 and 1 against a 6 IP Trooper on tick 5. Expect one stun and three valid hits.
- Several finishing hits against that unit on tick 65. Expect one disable and every finishing hit valid.
- A second unit rebooting and being reduced to zero again on its reboot tick. Expect the reboot event before the subsequent combat transition.

Run it with the script reversed and the engine units permuted.

I would add this before the beam checkpoint because it protects the shared resolution machinery.

### A5 — **non-blocking** — The pad sweep is not independently tested at the new radius

`validity.rs:382–412,1263–1348,1385–1397`

The implementation applies the same radius correctly to pad sweeps and the grid. The new tests strongly exercise the grid. The existing pad-sweep test uses either an ordinary clear case or an artificial 20 m radius.

An implementation that accidentally reverted only the pad sweeps to 12 m could still pass.

**Fix:** use the existing open field. Move the outermost column of gate 1's pads from `x = 45` to `x = 43`, leaving the gate's west edge at 30. Place a static wall immediately outside that edge, ending at `x = 30`.

The pads remain legal under the 12 m reservation rule. Their centres have 13 m clearance from the wall.

Assert that a 12 m route test passes, while the ordinary ref-8 field check reports `PadNotConnected` for the affected pads. The gate centre and gate-to-gate route should remain usable.

### A6 — **non-blocking** — The scripted demonstration silently accepts incompatible rosters

`crates/krobots-run/src/main.rs:35–75`  
`crates/krobots-run/src/lib.rs:154–183,253–256`  
`segment.rs:772–785`

The demonstration hard-codes positions belonging to Balanced and Scout net. The CLI permits other rosters in conjunction with `--scripted-hits`.

I exercised this using Beam batteries on both gates. The result reported nine scripted hits and five life events, although several target roster indices do not exist.

That is misleading evidence when somebody is investigating the life-cycle demonstration.

**Fix:** restrict the CLI's named demonstration to Balanced at gate 1 and Scout net at gate 2, with an explanatory error for incompatible selections. Leave the general engine scripting API available for arbitrary test fixtures.

Alternatively, make the demonstration select targets from the actual roster and describe the resulting script in the result record. The first fix is smaller.

### A7 — **non-blocking** — Configurable life-cycle arithmetic can overflow

`config.rs:85–89`  
`life.rs:148–159,215–218`  
`unit.rs:234–288`

The reference values are safe. Some other configurations accepted by `Rules::check` are not.

For example, a reboot duration of 107,374,183 ticks with 40% grace overflows the `u32` multiplication before `div_ceil`. Debug builds panic. A wrapping release calculation produces one tick of grace instead of 42,949,674.

Likewise, `since + reboot_ticks` and `since + stun_grace_ticks` can overflow.

**Fix:** calculate percentage products in `u64`. Reject rules whose resulting grace or latest possible scheduled return cannot be represented by the chosen tick type, or store those deadlines in `u64`.

This can wait until configurable rules receive their next validation pass. It does not affect ref-8.

### A8 — **non-blocking** — R8 tests should exercise the actual salt derivation

`segment.rs:513–530`  
`sensing.rs:2357–2438`

The two coincident-marker tests convincingly demonstrate that manually supplied salts can produce both orderings and that reversing units does not change an ordering.

They would still pass if segment construction accidentally supplied every observing team with salt zero.

**Fix:** add a segment-level test that exercises the actual salt derivation. Verify that it is reproducible for the same assignment and seed, independent of entry and gate-array order, and varies across observing teams and changed segment seeds.

For the ordering assertion, exercise several seeds. Two different salts can legitimately produce the same order for one pair.

## Correctness checks that passed

### Life cycle

`life.rs:99–246`, `segment.rs:571–816`

I agree with the implementation of R1, R3 and the life-cycle portion of R4.

| Rule | Result |
|---|---|
| Full starting IP and reboot count | Correct |
| Simultaneous active-life hit aggregation | Correct |
| Excess hits cannot finish a newly stunned unit | Correct |
| Ordinary grace from stun tick 100 | First finish 160, last 249, reboot 250 |
| Fast-boot grace from stun tick 100 | First finish 136, last 189, reboot 190 |
| Grace hits affect neither timer | Correct |
| Reboot IP uses original full IP, rounded up | Correct |
| Reboot consumption | Once per completed reboot |
| Three reboots with two R1 | Correct |
| Zero IP with no reboot remaining | Direct disable |
| Reboot-tick controller execution | Correct |
| Protected-unit immunity | Correct |
| Stunned bodies stationary and blocking | Correct |
| Disabled markers excluded from movement | Correct |

The controller object survives reboot. Position, heading and stored energy remain with the existing body. No deployment protection is restored.

Emitter cooldown and order preservation must be checked when those facilities exist.

### Tick and ordering

The sequencing is correct. Step 1 completes reboots before observations. Step 2 constructs a shared snapshot. Active controllers receive friendly reports from that snapshot. Step 4 resolves all participating bodies together. Step 6 checks protection after movement and aggregates by target.

Reboots precede combat transitions in the event log, with gate and roster position providing canonical ordering within each phase.

I found no new dependence on team, body or script iteration order in these operations.

### Controller information boundary

The friendly report variants are correctly restricted:

- Active units report current IP and the other agreed fields.
- Stunned units report scheduled return.
- Disabled units report their final state change.
- Waiting units retain their deployment information.

The enemy observation type contains no IP, remaining reboots, reboot deadline or stun-start field. `ScriptedHit`, `LifeEvent`, `Vitals` and complete unit summaries are available to the simulation driver, with no live reference to them in `View`.

A1 is the information-boundary exception.

### Starting survey

`segment.rs:515–531`, `sensing.rs:1333–1418`

The survey uses the gate-area centre, one all-round eye, the configured radius and static obstacles alone. It shares ordinary visibility and permanent obstacle identity allocation.

Crossroads discovers exactly the expected three, three and five blocks. Gate 3's fifth block correctly depends on tangential sight. The tests cover inclusive range, an empty result, friendly-pad exclusion, later extension of an existing discovery, array reversal and availability on the first controller call.

I accept this implementation.

### State hash

`life.rs:229–246`, `segment.rs:920–966`, `sensing.rs:981–1021`

The hash covers the new persistent engine state under fixed match inputs:

- Life variant and transition tick.
- Current IP and remaining reboots.
- Survey discoveries and their private associations.
- Observer salt.
- Pending scripted hits in canonical order.
- Life events in canonical order.
- Existing controller, movement, protection and picture state.

Reboot and grace deadlines can be derived from the stun tick and fixed unit specification. They need no additional stored hash fields.

I found no material omission for this checkpoint.

## Council rulings

### Q1 — Accept `ROUTE_TOLERANCE = 1e-9 m`

The convention is appropriate. Its effect on route width is at most two billionths of a metre across opposing surfaces. It resolves the representation problem without materially weakening Ken's 10% margin.

The implementation correctly confines it to route certification. I would document it in ref §9.1, adjacent to the grid paragraph, because that is where a second validator needs to reproduce it.

> [council] For V0 route certification, a clearance shortfall of at most `1e-9 m` is treated as tangential contact. This numerical tolerance applies to the test disc's clearance from static obstacles and the field boundary, including pad-to-centre sweeps. It does not change the test radius or the physical movement rules.

Retain the integer-percentage calculation of the test radius.

### Q2 — Accept the observer-local salted tie-break

The actual salt is derived at `segment.rs:520` from the segment seed, a dedicated purpose word and the observing team's stable gate number. The segment seed already incorporates the competition seed, field name and canonical gate-to-entrant assignment.

The salt and hidden identities remain inside `TeamPicture`. Controllers receive the resulting local labels and contacts. Identical match inputs reproduce the ordering, which replay requires. Different observers have different derivation inputs, and different assignments change the segment seed. The rules already prohibit controller memory across segments.

Using a hidden identity internally to produce a reproducible ordering is consistent with R8. I found no direct controller route to that identity or a common cross-team ordering.

One qualification: the comment at `sensing.rs:1080–1087` overstates the guarantee. A deterministic salted hash is a tie-breaking mechanism, not a proof of information-theoretic secrecy. I would replace its final claim with:

> The rank is private to the observing team's picture. Controllers receive only the resulting local identities. The ordering does not follow the numerical order of engine identities or the order of the input collections.

No ruleset amendment is necessary.

### Builder's readings

| Reading | Ruling |
|---|---|
| Disabled units recharge | **Accept.** Step 1 permits it. The value is unavailable to controllers and has no gameplay consequence. It remains visible in driver summaries and affects the hash, so preserve the convention consistently. |
| A stunned unit hides a disabled marker directly underneath it | **Accept.** The open sight segment enters the stunned footprint. The disabled marker has no privileged visibility through an occluder. |
| Survey discoveries carry no tick | **Accept.** The survey's observation time is tick 0. Permanent blocks need no individual timestamp in the current interface. |
| Scripted hits are engine test inputs | **Accept.** Keep them separate from controller commands and ordinary competitive runs. A6 concerns the runner's demonstration. |
| Disabled units block nothing | **Accept.** Explicitly required by ruleset §4, including movement, vision and beams. |

## Disposition

Fix A1 before proceeding to beams. I would include A3–A5 and A8 in the same correction pass. A2 belongs with the first actual weapons implementation. A6 and A7 can follow without delaying combat.

The underlying life-cycle design is good. The remaining blocking issue is small, reproducible and confined to the representation of stationary velocity.

CHECKPOINT 1: FIX FIRST