CLEAR WITH FIXES

A1–A7 and rulings 5a–5c are implemented as requested. I found no remaining platform-dependent maths call in the result-producing code. The four pinned Windows segments and the selected replay, maths, dependency, records and viewer tests passed in the existing test binaries. Clearance remains conditional on Claude’s independent Linux results matching.

## Findings

**B1 — should-fix. `crates/krobots-shell/src/main.rs:10–13,59–83,750–765`.** The whole-crate exemption is broader than the justification. The viewer constructs the match itself. Its parity test passes that same constructed match to the headless runner, so a platform-dependent change to match construction could pass the test.

No such calculation exists today. Narrow the exemption as described under item 6.

**B2 — should-fix. `crates/krobots-run/tests/lint-fixture/src/bin/banned.rs:65–71,94`.** The negative fixture exercises `HashMap` but misses `HashSet` and `RandomState`. Removing either ban would leave it green. Add marked examples of both, plus `f32::max` and `f32::clamp`. I independently confirmed that the installed Clippy rejects the collection types.

**B3 — should-fix. `crates/krobots-run/tests/machines.rs:9–13,27–29,94`.** The four seeds are well chosen. Pin the exact raw score fractions directly instead of their three-place presentation. The hash already covers their exact components, but the explicit score comparison should be independent of display formatting.

Replace the re-pin comment with:

> Re-pin only after explaining an intentional change to simulated behaviour or replay encoding, updating affected versions where applicable and reproducing the new figures on supported platforms. Never re-pin to resolve a disagreement between platforms. A failing maths vector helps locate a discrepancy. Passing vectors do not rule one out.

**B4 — should-fix. `crates/krobots-teams/src/internal/hunter/controller.rs:282–290`.** The `powi` replacement moved the teammate distance calculation ahead of both projection tests. Hunter now computes a `hypot` even for teammates behind the shooter or beyond the target. Restore short-circuit evaluation by computing `off` inside the final condition. Hoist `maths::max(len, 1e-9)` outside the iterator.

## Confirmation

- **A2 and A3.** Canonical NaN handling, signed-zero ties, single-NaN extrema and strict-bound `clamp` semantics are correct. Raw order records retain their original bits.
- **A5 and A6.** All six result-producing crate roots are covered. Release Clippy, the negative fixture and resolved-feature checks are present.
- **Fixtures.** No behavioural assertion weakened. Seeds 3, 12, 19 and 109 cover the configured limit, tick-limit ending, original divergence and elimination with outstanding lobs.
- **Versions.** `krobots-maths-1` is recorded and tested in both outputs. Seed derivation is unchanged.
- **Documents.** The operative sentences are verbatim. The expanded attribution is accurate, the `[council]` markers are correct and the superseded passage is clearly historical.

## 6. Viewer exemption

Narrow it. Allow exemptions on drawing-only modules and individual presentation functions. Keep option handling, match construction and segment control under the lint. Construct the expected headless match independently in the parity test.

## 7. Cost

The helpers already have inlining and fast unequal comparisons. I would try one further exact specialization for the frequent `maths::max(x, 0.0)` case:

```rust
#[inline]
pub fn positive_part(x: f64) -> f64 {
    if x > 0.0 { x } else { 0.0 }
}
```

This preserves the agreed result for both zeros, NaNs and infinities. Use it only where the other operand is **positive** zero. Start with `geom.rs:129–130,177,182` and `clearance.rs:268–269`. Require unchanged pins and a measurable improvement on repeated benchmarks.

Otherwise accept the cost. Machine independence is worth more than recovering that percentage. ARM remains unverified.