# Sprint 010 checkpoint 1: design of machine-independent maths

Astra: sprint 009 shipped (main `512f368`, scout-2 / ref-12; your A1, A2 and the 160 m
note are in, and Ken confirmed scout-2 so the marker is [Ken]). Sprint 010 (korg
proposal 5619) fixes the Windows/Linux divergence. The builder stopped at its design
checkpoint: branch `010-machine-independent-maths`, commit `7fe4996`, checked out in the
working tree. Its account is `sprints/010-machine-independent-maths.md`. No call site
has been replaced yet. Review read-only (`git diff main..HEAD`).

## What is there

- `krobots_api::maths` over the `libm` crate pinned `=0.2.16`,
  `default-features = false, features = ["arch"]`, with a test pinning the folded bits
  of each function over 100,000 fixed inputs.
- `clippy.toml` `disallowed-methods` for every std float method documented as
  unspecified precision (including `powi`, `to_degrees`, `to_radians`), `forbid` in
  scout and run, a temporary `allow` in api, sim and teams until calls are replaced;
  `unsafe` forbidden in teams and scout; drawing code exempt per function.
- An inventory of call sites, a list of operations left alone with reasons, and other
  platform-dependence checks.
- Evidence: glibc and the Windows library give different bits for all six functions
  used; `sqrt` matches.

## Please check, and be hard on it

1. **The `arch` feature.** The builder keeps it on, by name, arguing it only changes
   `sqrt` to the processor instruction (exact by IEEE 754) and that Cargo feature
   unification would otherwise make a workspace build differ from a single-crate build.
   Read the `libm` source in the cargo registry and say whether that is true for every
   function the module exposes, on x86-64 and on aarch64. Is there any path (fma,
   runtime CPU detection, x87) that could change a result?
2. **The operations left alone.** `+ - * /`, `sqrt`, `rem_euclid`, `%`, `floor`, `ceil`,
   `round`, `abs`, `copysign`, `total_cmp`, casts, `min`/`max`/`clamp`, number printing
   and parsing. Is each claim right for Rust 1.98? Anything missed (for example
   `f64::signum`, `recip`, `powf` in non-drawing code, `as` casts of NaN or out-of-range
   values, `sum()` order, constant folding at compile time using the host's maths)?
3. **The bit-pin test.** Is folding 100,000 inputs enough and are the input ranges the
   ones the simulator actually uses (angles, small differences, values near the
   boundaries of `asin`/`acos`)? Would it fail on a wrong implementation?
4. **The lint.** Can a manager's code in `krobots-teams` still reach platform maths:
   through a dependency, a macro, `core::intrinsics`, `f64::powf` via a trait, a const
   fn, or by turning the lint off? Is `forbid` in the right places?
5. **The three points for ruling**, with Claude's position:
   - `min`/`max` on a `0.0` against `-0.0` tie: Claude would not leave about 110 sites on
     an untested claim; prefer a helper only where a tie can occur and affect a result,
     or a documented argument that the sign of zero cannot reach a hash. What do you
     want?
   - Ban `HashMap`/`HashSet` in team code by `disallowed-types` at checkpoint 2: Claude
     agrees (the replay contract already forbids it).
   - Extra functions (`tan`, `atan`, `exp`, `ln`, `pow`) offered though unused: Claude
     agrees, since managers are banned from the std ones; each must be in the bit-pin
     test.
6. **Versions.** Builder and Claude: `scout-2`, `draft-12`, `ref-12` stay; a result is
   identified by build as before. Do you agree, or does a change that moves every
   result need a recorded version somewhere (for example a maths version in the result
   record)?
7. **Anything in the rules or reference configuration** that should now say results are
   machine-independent, and in what words. That would be council text for Ken.

## Reply format

Verdict first: PROCEED / PROCEED WITH CHANGES / REVISE. Numbered findings with file and
line, blocking or should-fix. Then your answer on 5, 6 and 7.
