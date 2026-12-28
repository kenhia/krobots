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
time, so a new use is noticed. The lint runs in `just check`, not in a bare
`cargo build`.

**Left alone, and why each is exact:**

- `+ - * /`: IEEE 754, correctly rounded; Rust never fuses or reorders
  them.
- `sqrt`: guaranteed correctly rounded.
- `rem_euclid`: guaranteed correctly rounded. `%` underneath may be the C
  library's `fmod`, whose result is exact by definition; checked against
  `libm::fmod` on two million inputs, and pinned in the module's test.
- `floor`, `ceil`, `round`, `abs`, `copysign`, `total_cmp`, casts to and
  from integers: exact, or defined for every input.
- `mul_add`: not used; guaranteed if it ever is.
- `min`, `max`, `clamp`: exact, except that the documentation lets a tie
  between `0.0` and `-0.0` go either way. Measured: 23 such ties in a
  segment, and forcing them all one way or all the other leaves the hash
  of seeds 1, 12 and 19 unchanged.
- Printing and reading numbers: Rust's own code, not the platform's. The
  draw and order records also carry the exact bits.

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

Not covered by any of this, and unchanged: team code could still use a
`HashMap`, whose order changes on every run even on one machine. The replay
contract forbids it; nothing enforces it.

**Built at this checkpoint:** the module with its pinned-bits test, the
dependency, the boundary test, the lint, the window's exemptions, and
`forbid` in the scout and run crates. The calls themselves are not replaced
yet, so api, sim and teams carry a temporary `allow` and no result has
moved.
