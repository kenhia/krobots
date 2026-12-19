## Part 1 — Confirmation of fixes

I reviewed `a9a9dcb..854cfde` against the checkpoint 3 findings and the builder's report in korg:5541.

| Finding | Verdict | Assessment |
|---|---|---|
| N1 | **fixed** | The same approach components determine acceptance and stopping. Every solver round must make progress. |
| N2 | **fixed** | Original trajectories are retained, spatial endpoint tolerance is applied, and travel time is capped at one tick. |
| N3 | **fixed** | Controllers receive a detached observation-only `Picture`. Private identity maps and update machinery are inaccessible. |
| N4 | **fixed** | Published arcs and chords describe the clipped block. The parent circle remains private. |
| N5 | **partly** | Gate-array dependence is removed. Two problems remain with the new identity scheme, P1 and P2 below. |
| N6 | **fixed** | Projection-based intersections and tangency handling address the inclusive-range counterexample. |
| N7 | **fixed** | Public segment construction validates the field. The bypass is confined to tests. |
| N8 | **fixed** | The hash covers the missing engine state, observation geometry, associations, collection lengths and declared controller state. |
| N9 | **fixed** | Both the result record and executable output carry the required unmetered label. |
| N10 | **fixed** | The ordering compares complete newly observed geometry. Field validation rejects positive-area obstacle overlap. |
| N11 | **fixed** | Stable entrant identities participate in seed derivation independently of roster names. |
| N12 | **fixed** | Gate and former-pad containment are handled explicitly. |
| N13 | **fixed** | The stronger sensing controls, moving snapshot test and deliberately simultaneous contact fixture address the reported weaknesses. |
| K7 residue | **fixed** | The revised `(120.4,450.4)` fixture obstructs the node selected by the old rounding implementation. |

### Verification

I ran the existing compiled executables read-only.

| Check | Result |
|---|---|
| Simulation unit tests | 159 passed |
| Runner replay tests | 3 passed |
| Release run, seed 20261219 | `0x1af96b74913a806c` |
| Same, shuffle 4242, gates and obstacles reversed | `0x1af96b74913a806c` |
| `git diff --check` | Passed |

Both release runs identified build `854cfde16787`, completed 6000 ticks and recorded zero controller faults. The working tree remains clean.

I did not rebuild, rerun the historical failing versions or compile additional regression tests. The new counterexamples below follow from the source.

## New findings

### P1 — **blocking** — A valid gate number can panic the simulator

`crates/krobots-sim/src/segment.rs:379,460,736–739`

The change to stable internal team identities introduces an undocumented 16-bit limit on gate numbers. `TeamId` now contains the gate number, but `unit_uid` constructs a `u32` identity using:

```rust
team.0.checked_mul(1 << 16).expect("gate numbers are small") | index
```

Take Crossroads, renumber gate 1 to 65536 and update its assignment. Every geometric and numbered-field validity requirement still holds. The public constructor accepts the field. The first deployment attempts to represent `65536 × 65536` in a `u32` and panics.

**Fix:** use a `u64` unit identity with the gate number in the upper 32 bits and roster index in the lower 32 bits, or use the pair directly. Preserve the full existing gate-number domain.

Exercise public construction and first deployment with gates numbered 65536 and `u32::MAX`, in both array orders.

### P2 — **blocking** — An exact discovery tie exposes hidden gate-number ordering

`crates/krobots-sim/src/sensing.rs:1123–1154`

The new label assignment collects teams in a `BTreeMap<TeamId, Vec2>` and performs a stable sort by position. Equal positions therefore retain internal team identity order.

Two active units cannot occupy the same centre. A unit centre and another team's gate corner can coincide.

Consider a three-team Crossroads snapshot with neither enemy previously discovered:

- The observer has only proximity sensing and is at `(1151,390)`.
- One enemy's XS unit is at `(1190,390)`.
- The other enemy owns gate 2, whose minimum corner is `(1190,390)`.

The XS is 39 m away. The gate point `(1190,398)` is also within 40 m, and the sight line clears the XS footprint. Both enemies can therefore be discovered on this tick with identical ordering keys.

The lower hidden gate number gets the earlier public label. Reversing field arrays will never reveal this defect because the internal numbers are now stable.

**Fix:** include observation kind in the ordering key, both when selecting each team's minimum and when sorting newly discovered teams. Use `(x, y, kind)`, with unit centres preceding gate corners at equal coordinates.

Add this fixture and exchange the hidden gate numbers while retaining the observed geometry. Compare the public pictures.

This is a narrow case, but it is directly within N5's information-boundary requirement and cheap to close now.

### P3 — **non-blocking** — The N11 integration test would survive the original defect

`crates/krobots-run/tests/replay.rs:82–94`

The exchange test uses Balanced and Scout net. Exchanging different roster names would also change a seed derived by the old name-based implementation.

The separate seed-function test is sound, and the implementation correctly passes entrant identities through setup.

**Fix:** use two copies of the same named roster with distinct entrant identities in the integration test. Exchange their gates and require different seeds. This can wait for sprint 002.

### P4 — **non-blocking** — A complete circle needs an explicit arc convention

`crates/krobots-sim/src/sensing.rs:154–164,308–315,450–459`

A circle wholly inside one discovery square produces a single arc spanning `TAU`. Its two endpoints mathematically coincide, and the midpoint is the antipode. A controller fitting a circle through three distinct points cannot use its ordinary calculation here.

The geometry is recoverable. This is an interface clarification.

**Fix:** publish a complete circle as two semicircular arcs. Add a fixture with centre `(100,100)` and radius 10. This can wait for sprint 002.

## Other checks

**N2 tolerance.** I accept `(at - 1) * rate <= CONTACT_EPSILON`. The rate is the mover's speed against fixed geometry and relative speed for a body pair. It bounds the additional path distance needed to reach the computed contact. Accepted endpoint events cannot extend travel or energy expenditure beyond the tick. I found no new tunnelling or termination problem.

**N3 boundary.** I found no safe-Rust route from the supplied `View` to the running segment's private identity maps, opposing roster positions, gate numbers or storage indices. The public driver necessarily retains access to setup and result information. The controller receives no such handle. P2 is the remaining indirect disclosure.

**N8 hash.** The implementation now provides useful replay evidence for a fixed build and fixed match inputs. I accept the declared-state limitation under T4. The complete picture and controller comparisons in the replay test are particularly worthwhile.

## Document audit

S1, S2, S3, T1, T2, T3, T4, M6 and the §10.2 replacement match my checkpoint 3 wording, allowing for line wrapping and the new attribution markers.

The obstacle sentence was the overseer's wording, as §14 correctly records. I endorse it as written:

> No two static obstacles overlap in positive area.

No existing `[Ken]` or `[agreed]` marker moved. Both archived predecessor documents are byte-identical to their previous versions.

**S2 is correctly replaced in place.** Ken decided the opaque launch-pad behaviour. The observation bookkeeping falls under `[council for the detail]`. The replacement preserves his decision and resolves the timing ambiguity. There is no need to restore the old sentence or demote S2 to a proposal.

One editorial correction can wait. In ref-7 §14's M6 summary, change “becomes speed zero” to “becomes target speed zero”. The normative §6 wording is already correct.

## Council rulings

### Enemy TeamLabel numbering — agree, subject to P2

Add to ruleset §6.1:

> Each team uses label 0 for itself and assigns enemy labels 1, 2, and so on in order of first discovery. For enemies first discovered on the same tick, order each by its least observed key `(x, y, kind)`, comparing coordinates in that order and placing a unit centre before a gate's minimum corner at equal coordinates. A team's label applies to all its observed units and gates and remains fixed for the segment.

### Controller replay state — accept the declaration contract

This belongs in the controller interface documentation. No additional gameplay rule is needed.

> A controller must declare all persistent private state that can affect a future command. Its replay-state operation must be deterministic and side-effect-free. The empty default is for stateless controllers. Replay comparisons assume identical fixed match inputs and complete declarations by team authors.

The controller factory must likewise have no mutable state affecting future deployments outside that declaration contract. General serialization and enforcement can wait.

### Three-point circular arcs — agree

Three samples on a real discovered arc permit exactly the curvature inference ref-7 §4.4 allows. Clipped chords are legitimate block geometry. An isolated tangent supplies one repeated point. The parent circle remains private.

No rules amendment is needed. P4 is a representation detail.

## Disposition

Fix P1 for korg:5525 and P2 for korg:5524 before shipping. Both are small consequences of the identity refactor. P3, P4 and the editorial correction may follow in sprint 002.

SPRINT 001: FIX FIRST