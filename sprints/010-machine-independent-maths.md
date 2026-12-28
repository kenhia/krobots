# 010 — machine-independent maths

korg proposal 5619, work item 5617. Branch
`010-machine-independent-maths`. Overseen sprint: Opus implements as a
background subagent, unattended, with two checkpoints (design; wrap-up).
Astra reviews both read-only, the overseer runs the gate and the pinned
seeds on Linux, and the ship waits for the overseer's clearance.

## Goal

The same build and seed played out differently on Windows and Linux: seed 19
ended early on one and at the tick limit on the other. Results must not
depend on which machine played them. Ken chose the fix on 2026-12-20
("Schedule the fix"): one shared pure-Rust implementation of the
trigonometric functions, not one named platform.

**Not in this sprint:** any rule, any scout or team behaviour, the
evaluation harness, the two council teams.

## Premise check (start of sprint)

- 5617: premise holds. At `512f368` the simulator, the api and Hunter still
  call the standard library's sines and their relatives. The scout crate
  calls none directly; it gets them through `heading_to` and
  `Vec2::from_heading` in the api.
- The cause was "likely, not yet proven". Now shown for the functions: the
  same million inputs through Windows' library and through glibc 2.39 (a C
  program under WSL on cleo) give different bits for all six functions the
  code calls (`sin`, `cos`, `asin`, `acos`, `atan2`, `hypot`), and the same
  bits for `sqrt`, the control. Against the `libm` crate, Windows differs on
  19% of `atan2`, 10% of `hypot` and 1 to 3% of the others. That the whole
  segment then agrees is the Linux run's to show, at checkpoint 2.

## Log

### Checkpoint 1: design

**Which functions.** Rust's documentation for 1.98 draws the line itself. It
gives `powi`, `powf`, the exponentials and logarithms, `cbrt`, `hypot`, all
the trigonometric and hyperbolic functions, `to_degrees` and `to_radians`
"unspecified precision"; it guarantees `sqrt`, `mul_add`, `rem_euclid` and
`div_euclid` correctly rounded. The ban is the first list, whole.

**Where they are called** (at `512f368`):

| Crate | Production code | Tests |
| --- | --- | --- |
| api | `geom.rs`: `cos`, `sin` (`from_heading`), `hypot` ×2 (`len`, `Rect::dist_to_point`); `helpers.rs`: `atan2` (`heading_to`); `catalogue.rs`: `to_radians` (sensor arcs) | `cos`, `sin` in `clearance.rs`; `to_radians` in `catalogue.rs`; `powi` ×4 in `geom.rs`, `movement.rs`, `random.rs` |
| sim | `sensing.rs`: `atan2` ×4, `asin` ×4, `acos` ×2, `sin` ×3, `cos` ×3; `lob.rs`: `sin`, `cos` (scatter); `field.rs`: `hypot` (diagonal) | `atan2` in `beam.rs` and `combat_tests.rs`; `sin`, `cos` in `sensing.rs` |
| scout | none directly | none |
| teams | Hunter's `controller.rs`: `powi(2)`, the friendly-fire clearance | none |
| run | none | none |
| shell | drawing only: `powf`, `sin`, `cos`, `powi` ×2 | `powf`, `cbrt`, `powi` ×3 |

**The module** is `krobots_api::maths`: `sin`, `cos`, `tan`, `asin`, `acos`,
`atan`, `atan2`, `hypot`, `exp`, `ln`, `pow` and `radians`. The simulator
needs seven of these; the rest are there because a manager's code is banned
from the standard ones and needs something to use instead. `cbrt` is left
out on purpose: it is the one candidate that reaches `libm`'s run-time
processor detection.

**The dependency** is `libm`, rust-lang's pure-Rust port, pinned `=0.2.16`
(already in the lock file through the window's crates), and its features
are named: `default-features = false, features = ["arch"]`.

- Read in its source: for the functions above, `arch` changes one thing on
  x86-64 and ARM64, `sqrt`, from software to the processor's instruction.
  IEEE 754 fixes the answer of a square root exactly, and the simulator
  already relies on that for `f64::sqrt`, so both give the same bits. The
  other architecture code is `fma` (reached by `cbrt` only), WebAssembly
  intrinsics (nightly only) and x86 without SSE2, which the module refuses
  to compile for.
- Features have to be named because Cargo adds them up across a build:
  `num-traits`, through the window, already turns `arch` on in a workspace
  build but not in `cargo run -p krobots-run`. Leaving it out would have
  compiled two different programs.
- `force-soft-floats` would remove even the `sqrt` instruction. Measured:
  the same hashes on seeds 1, 2, 12, 19 and 109, and the same bits over a
  million inputs per function, for about 40% more time a segment. It buys
  nothing.

  The scout benchmark's cached 6000 ticks, run one after another on a quiet
  machine:

  | | std (sprint 009's code) | `libm`, `arch` | `libm`, software `sqrt` |
  | --- | --- | --- | --- |
  | Baseline | 7.87 s | 8.42 s (+7%) | 11.51 s (+46%) |
  | Moving threats | 28.66 s, mean 145.6 µs | 32.82 s (+15%), mean 168.6 µs | 49.92 s (+74%), mean 257.8 µs |

**The lint** is `clippy.toml` `disallowed-methods`: the whole list, for
`f64` and `f32`, each naming its replacement. The crates that decide a
result (api, sim, scout, teams, run) `forbid` it, so an `#[allow]` inside
them is itself an error; team code cannot lift it. The teams and scout
crates also forbid `unsafe`, which closes `extern "C" { fn sin }`. The
window marks each drawing function
`#[expect(clippy::disallowed_methods, reason = "drawing only")]`, one at a
time, so a new use is noticed (changed after review, below). The lint runs in `just check`, not in a bare
`cargo build`.

**Left alone, and why each is deterministic for the inputs and the order of
evaluation used here** (not the same claim as "exact"; the table follows
Astra's review, A7):

| Operation | Why it can stay |
| --- | --- |
| `+ - * /` | IEEE 754 rounding in the order written; Rust never fuses or reorders them. The sign and payload of a not-a-number are the exception (review round, A2). The `algebraic_*` versions give the promise up and are banned. |
| `sqrt`, `mul_add` | Guaranteed correctly rounded. `mul_add` is not used, and is a different calculation from `a * b + c`. |
| `%`, `rem_euclid` | `%` is exact by definition; checked against `libm::fmod` on two million inputs, and pinned. `rem_euclid` can round a tiny negative up to the modulus, which `wrap_heading` handles. |
| `floor`, `ceil`, `round`, `abs`, `copysign`, `total_cmp` | Defined for every input. The last three pass on, or see, the sign and payload bits they are given. |
| `signum`, `recip` | Not used where a result is decided. Both depend on the sign of zero. |
| Casts | Float to integer truncates, saturates and turns not-a-number into zero, everywhere. The width of the target still matters: every float cast to `usize` here is a small table index. |
| `sum()` on floats | Adds in the order of the iterator, and the order is fixed: a polygon's area (`geom.rs`, by vertex) and an attacker's travel (`validity.rs`, by tick). |
| Printing and parsing | Rust's own code. The records carry each float's bits beside its decimal, scores are exact fractions, and the runner parses only whole numbers. |
| Compile-time evaluation | The same rules as at run time, and the lint sees constants too. |
| `min`, `max`, `clamp` | **Not left alone after review.** The documentation lets either zero of a tie come back. Three seeds showed no difference with the ties forced both ways, but that says nothing about other fields and managers. |

**Other ways a result could depend on the machine**, checked in api, sim,
scout, teams and run:

- `usize` in hashes: always widened to `u64` first; scores hash as signed
  bytes, not as machine words.
- `HashMap` and `HashSet`: none. Every map is a `BTreeMap`.
- Sorting on floats: always `total_cmp`, no `partial_cmp`. The two unstable
  sorts are of whole gate numbers.
- Threads: none outside one test's watchdog. Clocks: only the timing line on
  standard error and in tests.
- Scores are exact fractions; displayed scores are rounded in whole numbers.
- Processor detection in `sha2` chooses how to compute an exact integer
  function.
- Line endings are LF everywhere (`.gitattributes`).

Team code could still use a `HashMap`, whose order changes on every run even
on one machine: forbidden by the replay contract, enforced by nothing at this
point.

**Built at this checkpoint:** the module with its pinned-bits test, the
dependency, the boundary test, the lint, the window's exemptions, and
`forbid` in the scout and run crates. The calls themselves are not replaced
yet, so api, sim and teams carry a temporary `allow` and no result has
moved.

### Checkpoint 1 review

Astra: PROCEED WITH CHANGES
([review](planning/ruleset/reviews/s010-cp1-astra.md),
[brief](planning/ruleset/reviews/s010-cp1-brief.md)); Claude agrees with all
of it. The overseer ran the pinned-bits test on Linux at `7fe4996`: it agrees
with cleo. What changed:

- **A1.** The ten `algebraic_*` operators are banned.
- **A2.** A not-a-number result of `maths` is always the same one,
  `maths::NAN`. Infinities and both zeros are kept. Raw order records still
  keep whatever bits a program wrote; the teams README says that duty is the
  manager's.
- **A3.** `maths::min`, `max` and `clamp` settle the zero tie (`min` gives
  `-0.0`, `max` gives `0.0`). Every use on floats in api, sim, scout and teams
  now goes through them, 124 of them, found by the lint and rewritten by a
  script from its positions. The standard ones are banned.
- **A4.** 209 boundary vectors, compared bit for bit. Each was also compared
  with an independent library (Python's): all within two units in the last
  place, with the same signs, zeros and infinities.
- **A5.** `forbid` in the runner's binary as well, and in api, sim and teams
  now that their calls are replaced. `just check` runs clippy again in release
  for the crates that decide results. `tests/lint.rs` runs clippy on code
  that breaks the bans on purpose, in both profiles, and expects exactly the
  marked lines.
- **A6.** A test reads the features `libm` is really built with, for the
  runner and for the workspace.
- **Hash collections.** `HashMap`, `HashSet` and `RandomState` are banned in
  teams and scout.
- **Versions.** `draft-12`, `ref-12` and `scout-2` stay. New:
  `MATHS_VERSION`, `krobots-maths-1`, in the report (`maths:`) and the JSON
  Lines header (`"maths"`). It is not part of any seed.
- **Rule text**, Astra's, marked [council], for Ken to rule on: ruleset §10.3
  (machine-independent replay, the maths version) and reference configuration
  §6 (portable arithmetic). The old §10.3 bullet said identical results across
  architectures were *not* required; it is kept below its replacement.

One change of my own (undone at the next review, B1): the window is exempt from the ban as a crate rather
than function by function, because banning `min`, `max` and `clamp` would
have meant a mark on some thirty drawing calls. It reads the segment and gives
nothing back.

### Fixtures

Every behavioural assertion is kept.

| Fixture | Was | Now | Why |
| --- | --- | --- | --- |
| Early ending with lobs in flight, loser down to scouts | 109 | 109 | Still ends after tick 3755, its last weapon lost on 3725, five scouts worth 75 left. |
| Tick limit, both teams scoring | 1 | 12 | Seed 1 now ends after tick 5871. |
| Same ending under limits of 5500 and 6000 | 2 | 3 | Seed 2's ending now moves with the limit. Seed 3 ends after tick 4601 under both, with 11 and 9 broadcasts. |

`tests/machines.rs` pins seeds 3, 12, 19 and 109: ending, last tick, bonus,
scores and final state hash. Seed 19 is work item 5617's own evidence.

### What it costs

Release builds on cleo, the same hour, nothing else running. "Before" is
`512f368`, sprint 009's code rebuilt.

| Scout benchmark, cached, 6000 ticks | Before | After | |
| --- | --- | --- | --- |
| Baseline | 7.91 s, mean 33.6 µs a call | 9.19 s, mean 39.5 µs | +16% |
| Moving threats | 28.04 s, mean 142.9 µs | 34.90 s, mean 179.2 µs | +24% |

Sprint 009 recorded 7.96 s, and 28.9 s with a mean of 146.7 µs. Scout calls
in the uncached 1000-tick runs cost a mean of 1431 µs (before: 1069) and
1542 µs (1129), about a third more. The moving-threat runs do not play the
same positions before and after, so that comparison is looser.

Whole segments with `krobots-run`: seed 19, which plays 3806 ticks both
times, takes 2.34 s against 1.93 s (+21%). Seed 12 takes 4.43 s for 6000
ticks, against 3.55 s for the 3819 it used to play.

Roughly half of that is `min` and `max`: with the standard ones put back for
a trial, seed 19 took 2.08 s and played out identically. Two other ways of
writing them were no faster. This adds to the scout cost question of work
item 5606.

### Checkpoint 2 review

Astra: CLEAR WITH FIXES
([review](planning/ruleset/reviews/s010-cp2-astra.md),
[brief](planning/ruleset/reviews/s010-cp2-brief.md)).

**Linux agrees.** The overseer ran `be35e73` on 64-bit x86 Linux and it
matched Windows exactly: `just check` with 548 passed and 0 failed; the
endings and final state hashes of seeds 1, 3, 12, 19 and 109; the final state
hashes of a further 41 seeds, 20 to 60; and the scout benchmark's six final
state hashes and its counts of moving enemies.

- **B1.** The window's exemption is now two drawing-only modules (`palette`,
  `viewport`) and eight single functions, one of them a test. Options, match
  construction and playback are under the lint, and `tests/lint.rs` holds
  that. The test that the window plays what `krobots-run` plays now writes
  its expected match out itself.
- **B2.** The lint fixture also covers `HashSet`, `RandomState`, `f32::max`
  and `f32::clamp`.
- **B3.** `tests/machines.rs` pins scores as exact fractions, and states
  Astra's rule for re-pinning; CLAUDE.md repeats it.
- **B4.** Hunter again measures the distance to a teammate only when that
  teammate is between it and the target.
- **Cost trial: not kept.** Astra suggested a `positive_part(x)` for
  `max(x, 0.0)`. Tried at the six places named, with identical results in every
  run, and no gain: three alternating benchmark runs each gave means of 38.6
  to 38.7 µs with and without it (baseline), and 173.6 to 174.0 µs without
  against 173.8 to 174.4 µs with (moving threats). Five runs each of seeds 12,
  19 and 109 differed by less than 1%. So the cost above is accepted. This
  code runs the two cached workloads in 9.0 s and 33.8 s.

No pinned hash, ending or score changed.

The overseer then ran `just check` on this code (`62fa9eb`) on Windows and on
Linux: both passed, and seeds 3, 12, 19, 33, 47 and 109 gave identical final
state hashes on both.

## Repaired in passing

- `krobots-run/build.rs` did not watch `krobots-scout/src` or `Cargo.lock`,
  so a build could keep an old commit hash after only those changed.

## State

`just check` on Windows: 549 passed, 0 failed, 1 ignored (the benchmark).

## Follow-ups

- Ken to rule on the wording marked [council] above.
- ARM is untested. By reading, the same bits are expected there.
