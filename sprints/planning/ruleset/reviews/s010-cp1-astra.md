PROCEED WITH CHANGES

The dependency choice is sound. I would keep `libm = "=0.2.16"` with `arch` enabled. The design needs two additional numerical safeguards and a stronger lint before clearance at checkpoint 2.

## Findings

**A1 — blocking. `clippy.toml:11–78`. The ban misses Rust 1.98's algebraic operators.**

These five methods on both `f32` and `f64` explicitly permit optimizations that can change results.

- `algebraic_add`
- `algebraic_sub`
- `algebraic_mul`
- `algebraic_div`
- `algebraic_rem`

I checked the installed 1.98 documentation and probed the lint. These methods escape the current list. They can reintroduce precisely the evaluation-order and rounding differences this sprint is removing. See the [Rust floating-point documentation](https://doc.rust-lang.org/std/primitive.f64.html#method.algebraic_add).

Add all ten entries, directing managers to the ordinary arithmetic operators. Include them in the negative lint tests.

**A2 — blocking. `crates/krobots-api/src/maths.rs:1–24,46–90`. The same-bits promise fails for NaN results.**

The pinned implementation itself contains arithmetic that produces NaNs with unspecified sign and payload. Examples in `libm-0.2.16`:

- `src/math/asin.rs:87` — `0.0 / (x - x)`
- `src/math/acos.rs:86` — the same operation
- `src/math/log.rs:88` — `(x - x) / 0.0`
- `src/math/pow.rs:217` — `(x - x) / (x - x)`

Even finite arguments can reach these. Rust explicitly permits variation in arithmetic NaN bits, including during constant evaluation.

This matters because `crates/krobots-sim/src/hash.rs:39–40` hashes the bits, and `orders.rs:331–346` includes refused orders. A manager computing an invalid waypoint can therefore produce a platform-dependent record despite identical inputs and an identical refusal.

Canonicalize every NaN **result** of the public maths functions to `f64::from_bits(0x7ff8_0000_0000_0000)`. Preserve infinities and signed zeros. Test invalid arguments, NaN inputs and ordinary special cases.

Do not discard payloads from existing raw order records. That would weaken the record contract. Team authors also need a documented duty concerning NaNs produced by their own arithmetic.

**A3 — blocking. `sprints/010-machine-independent-maths.md:111–114`. Signed-zero ties remain a permitted source of divergence.**

The three-seed experiment is useful evidence about those games. It cannot establish the property for arbitrary fields, commands and managers.

There are plausible paths to observable differences already. `beam.rs:122–129` computes intersections using extrema, `beam.rs:233` returns the selected distance, and `segment.rs:3146–3152` hashes that distance directly. The API also constructs rectangles using extrema at `geom.rs:95–96`.

Adopt the deterministic helpers described under ruling 5a below. Fix the operation where the ambiguity arises. Normalizing only the final hash would leave earlier decisions exposed.

**A4 — should-fix. `crates/krobots-api/src/maths.rs:113–201`. The folded tests need boundary vectors.**

The 100,000-input folds are worth keeping. They are excellent regression tests against an accidental return to platform maths. Both maths tests passed in the current prebuilt Windows test binary.

They sample ordinary values much better than they sample the branches most likely to affect a game. A broken implementation that normalizes negative zero, mishandles an axis, or differs only within one representable value of a sensor boundary could still pass.

Add a small, separate table of bit-exact results.

| Functions | Additional inputs |
|---|---|
| `sin`, `cos`, `tan` | Both zeros, ±π/2, ±π, ±2π and their immediate floating-point neighbours, very large finite headings |
| `asin`, `acos` | ±1, immediately inside and outside ±1, ±0.5, both zeros |
| `atan2` | All four signed-zero pairs, every axis, tiny differences against large coordinates, opposite quadrants |
| `hypot` | Both zeros, 3–4–5, one zero argument, very unequal magnitudes, subnormal inputs |
| `exp`, `ln`, `pow`, `atan` | Domain boundaries, unity, negative bases with integral and fractional exponents, overflow and underflow |
| `radians` | 0°, 90°, 120°, 180°, 360° |
| `%`, `rem_euclid` | Exact multiples, immediate neighbours of multiples, tiny negatives and negative zero |

Use `to_bits()` for these comparisons. Ordinary equality cannot distinguish the two zeros.

**A5 — should-fix. `crates/krobots-run/src/main.rs:31`, `justfile:8–11`, `crates/krobots-teams/src/lib.rs:17–21`. The lint boundary needs an explicit regression test and one more crate root.**

`krobots-run/src/lib.rs` forbids the lint. Its binary is a separate crate and does not inherit that attribute. Add the same `forbid` to `src/main.rs`. Complete the promised replacement of the temporary allows in api, sim and teams.

I probed Clippy 1.98. It caught direct calls, associated-function calls, function pointers, type aliases, a local macro expansion, a trait implementation calling an inherent float method, and a constant `to_radians` expression. `allow` and `expect` cannot override the crate-level `forbid`. Stable Rust rejects `core::intrinsics`, and `forbid(unsafe_code)` rejects the foreign-function route.

There is still a distinction between lint enforcement and sandboxing. Conditional compilation can hide code from Clippy, including release-only code. The present gate checks the development configuration.

Add a release-profile Clippy check for the result-producing crates and a negative lint fixture covering representative forbidden calls, including A1. State in the teams README that deliberately bypassing the lint violates the replay contract. Arbitrary hostile team code remains a future sandbox problem.

**A6 — should-fix. `crates/krobots-run/tests/boundary.rs:15–27,51–73`. The dependency test checks declared features, not resolved features.**

The existing test correctly protects the manifest pin and the direct dependency boundary. Its `--no-deps` deliberately omits Cargo's resolved feature graph. A future dependency could enable a different feature on the same `libm` package without failing it.

I checked the current resolved graphs with `cargo tree --offline --locked`. The builder is right. The runner enables `arch` directly. The workspace also enables it through `num-traits` and `libm`'s default feature.

Add a resolved-feature check allowing only `arch` and `default` on this package, requiring `arch`, for both the runner and workspace builds. In particular, catch `force-soft-floats` and unstable features. [Cargo's feature unification](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification) is the reason for checking both.

**A7 — should-fix. `sprints/010-machine-independent-maths.md:100–131`. Qualify the arithmetic inventory.**

The inventory of actual transcendental calls agrees with my reading. The remaining operations are acceptable with the following qualifications.

| Operation | Ruling |
|---|---|
| Ordinary `+ - * /` | Keep. Fixed evaluation order, ordinary IEEE rounding, subject to A2. Ban the algebraic alternatives. |
| `sqrt`, `mul_add` | Keep. Correctly rounded. An explicit fused operation has different semantics from two separate operations. |
| `%`, `rem_euclid` | Keep. The documented rounding caveat for tiny negative inputs is already handled in `wrap_heading`. |
| `floor`, `ceil`, `round`, `abs`, `copysign`, `total_cmp` | Keep. The last three can expose differences in their inputs' bits. |
| `signum`, `recip` | Keep. Neither is called in the current result-producing source. Signed zero matters to both. |
| Casts | Keep. Float-to-integer conversion truncates and saturates, and maps NaN to zero. Destination width still matters. No problematic current use found. |
| `sum()` | Keep the current fixed-order reductions. Polygon area at `geom.rs:228–230` and attacker travel at `validity.rs:662` are floating-point sums. Preserve their order. |
| Printing and parsing | Keep. The authoritative float records carry bits, scores use exact fractions, and the runner parses integer match parameters. Human-readable decimal output is secondary. |
| Compile-time evaluation | Keep ordinary arithmetic. Apply the same restrictions to constants, especially arithmetic NaNs and the algebraic operators. |

Replace “why each is exact” with “why each is deterministic for the inputs and evaluation order used here”. Those are different claims.

## The `arch` decision

**Agree with the builder.** I read the installed `libm-0.2.16` sources, including the selection macros and architecture implementations.

| Exposed functions | Relevant implementation path |
|---|---|
| `sin`, `cos`, `tan` | Rust kernels and argument reduction. Large reduction uses `scalbn` and `floor`. The latter selects the generic implementation on both requested architectures. |
| `asin`, `acos`, `hypot` | Rust arithmetic with `sqrt`. |
| `atan`, `atan2` | Rust reduction and approximation, including `fabs`. |
| `exp`, `ln` | Rust arithmetic, with `scalbn` where required. |
| `pow` | Rust arithmetic, including a special-case `sqrt` path. |
| `radians` | Explicit ordinary multiplication. |

`src/math/sqrt.rs:32–43` selects `sqrtsd` on SSE2 and `fsqrt` on AArch64 with NEON. The matching implementations are `arch/x86.rs:21–30` and `arch/aarch64.rs:85–95`.

The x86 runtime FMA dispatcher exists, but none of these exposed functions reaches it. I found no implicit FMA selection in their kernels. The x87-specific paths are outside the supported targets. The `arch` selection is appropriate under the ordinary IEEE floating-point environment, including gradual underflow.

The performance evidence supports keeping it. I would not pay the software-square-root cost. Actual AArch64 execution remains unverified by this review.

## 5. Council rulings

### 5a. `min`, `max`, `clamp`

**Use deterministic helpers.** I would implement them centrally for binary64 and make them available to managers.

- `min` and `max` retain the ordinary one-NaN behaviour. Two NaNs produce the canonical NaN.
- On a mixed signed-zero tie, `min` returns negative zero and `max` returns positive zero, independent of argument order.
- `clamp` checks its bounds as today, uses strict comparisons and returns the original input when it compares equal to a bound. A NaN input produces the canonical NaN.

For the migration, I prefer replacing all floating-point uses in the result-producing crates. Roughly 110 sites are a manageable one-time mechanical change. A permanent obligation to prove which sites can never propagate a signed zero is a larger maintenance burden.

Ban the standard floating-point methods once the replacements exist. Leave integer extrema and viewer-only calculations alone.

### 5b. `HashMap` and `HashSet`

**Agree.** Add both to `disallowed-types`, with `forbid(clippy::disallowed_types)` in teams and scout. Prefer `BTreeMap` and `BTreeSet`. Include `RandomState` in the ban.

Strictly, the existing replay rule prohibits dependence on nondeterministic iteration. A blanket type ban is a reasonable engineering restriction for this interface. Document that distinction in the teams README.

### 5c. Extra maths functions

**Agree.** Keep `tan`, `atan`, `exp`, `ln` and `pow`. All five already have folded pins. Add the boundary cases above. Leave `cbrt` out until there is a demonstrated need and its implementation path has been reviewed.

## 6. Versions

**Keep `draft-12`, `ref-12` and `scout-2`. Add a recorded maths implementation version.**

The scout specification explicitly delegates geometry and heading calculations to the public API. This change repairs the common arithmetic underneath the published algorithm. Its tactical decisions, state machine and constants remain prescribed by the same specification.

I would introduce `MATHS_VERSION = "krobots-maths-1"` in the API, record it in the runner's report and JSON Lines header, and test both.

The git build hash remains authoritative for reproduction. The maths version gives managers and experimenters a searchable boundary between two materially different generations of results. Change it whenever the approved numerical contract changes, including an upgrade that changes established output bits.

Do not change the random service version or mix the maths version into seed derivation.

## 7. Rule text

There is an explicit contradiction to resolve. Ruleset §10.3, lines 1294–1297, currently says identical floating-point results across architectures are **not** a V0 requirement.

Replace that bullet with:

> v12 [council] (machine-independent replay, korg:5617): For identical recorded match inputs and the same build, the simulation produces identical commands, observations, events, scores, termination and replay state on every supported machine. Collection iteration order, wall-clock time, thread scheduling, rendering, operating system and processor architecture must not affect these results. Replay tests compare the final state hash, scores and ending across supported platforms. Presentation and elapsed execution time are excluded.

Add immediately after it:

> v12 [council]: Each result records the version of the shared numerical implementation. The build identifies the complete implementation used for replay. A change of numerical implementation does not change the competition seed or its derivation.

Add to reference configuration §6, after *Isolation*:

> ref-12 [council] (portable arithmetic): Team programs use the public API's shared mathematical functions where supplied in place of platform-dependent operations. A program must not make a decision or replay declaration depend on unspecified floating-point results, arithmetic NaN representations, unspecified signed-zero ties, machine word size, randomized collection order or conditional compilation by platform. A manager is responsible for the determinism of its program under the supported build and arithmetic contract.

The cross-machine requirement follows Ken's decision on korg:5617. The precise wording, recorded maths version and manager obligations are council details for his review.

**Checkpoint 2 clearance** should require the same pinned test vectors and the same segment endings and hashes on both machines, including seeds 12 and 19, a tick-limit case, and the replacement behavioural fixtures from sprint 009. Run both scout benchmark workloads again. An equal final score alone would be insufficient.

My review was read-only. I inspected the pinned sources, checked Cargo's feature resolution, exercised the installed compiler and Clippy against representative probes, and ran the current prebuilt maths tests. I have not run a fresh full gate or verified Linux execution.