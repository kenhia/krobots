# 005 — The teams crate

korg proposal 5579, work item 5578. Branch `005-teams-crate`. Overseen
sprint: Opus implements as a background subagent, unattended; the overseer
reviews before the push. No rule changes, so Astra is not needed.

## Goal

Ken, 2026-12-19, after watching two matches in the viewer: he found it hard
to locate the code for the units, and expects the teams Claude and Astra
write now to become reference documentation for team managers. So: create
the planned `krobots-teams` crate with his layout (an `internal/` folder for
what the council builds, later one folder per manager's team), move
Wanderer and Hunter into it, and document them for a manager learning how a
team is written. A move and a documentation job: no behaviour may change.

## Premise check (start of sprint)

- 5578: premise holds. Both test teams lived in
  `crates/krobots-run/src/lib.rs` beside the runner and the result record;
  the reference rosters are in `crates/krobots-sim/src/reference.rs`; there
  was no `krobots-teams` crate.

Results before the move (`cargo run -p krobots-run -- …`):

| Arguments | Final state hash |
| --- | --- |
| `--seed 20261219` | `0x987ea08d31815b85` |
| `--seed 7` | `0xe74e334496dfd69b` |
| `--seed 7 --gate1 "Mortar battery" --gate2 "Unarmed wall"` | `0xbaf19b177d0fc692` |
| `--seed 20261219 --scripted-hits` | `0xe221d742068a0b83` |

## Log

### The crate

```text
crates/krobots-teams/
  README.md            what the crate is, where each team is, the layout,
                       what a team may use, the replay contract, adding a team
  Cargo.toml           depends on krobots-sim only
  src/
    lib.rs             the registry: Program (ALL, name, named, names, build)
    internal/
      README.md
      mod.rs
      units/
        README.md      what belongs here; empty for now
      wanderer/
        README.md
        mod.rs         Wanderer, the team program
        controller.rs  WandererUnit
      hunter/
        README.md
        mod.rs         Hunter, the team program
        controller.rs  HunterUnit, targets, quarry
```

The controllers' code moved statement for statement; only comments were
added. Comments say why: why waypoints are fractions, why the escape turn
depends on roster place, why stale contacts are skipped, why the target
order needs a final tie-break, why every field is in `replay_state`. Each
team README says what the team tries to do, how it decides, and what it
deliberately does not do (no coach, no check or only a partial check for
teammates in the line of fire, no reading of firing results, no leading for
Wanderer, no retreat for Hunter).

Hunter used three of Wanderer's constants (`STUCK_TICKS`, `ESCAPE_TICKS`,
`LOB_MARGIN`). They are now copied into Hunter's controller with the same
values and a comment saying so, so that each team folder reads, and can be
copied, on its own. Sharing them would have meant a module for three
numbers.

`internal/units/` has only a README. Both test teams give every unit one
controller that reads the unit's weapons each tick; nothing in them is
honestly about one kind of unit, so nothing was split out. The README says
what would belong there and what would not (the reference rosters and unit
designs, which are rule numbers and stay in `krobots-sim`).

### The registry

`Program` moved from `krobots-run` to `krobots_teams::Program` and became
the one place that names teams: `Program::ALL`, `name`, `named`, `names`
(for help and error text) and `build` (public now; it was private). The
runner's `--program1`/`--program2` and help text, and the window's options,
help and settings label, read the names from it instead of spelling
`wanderer, hunter` themselves; the window's own `program_name` is gone. The
output text is unchanged. `krobots-run` and `krobots-shell` depend on
`krobots-teams`; `krobots-run` does not re-export `Program`, so a caller
names the registry where it lives. A unit test checks each registry name
against the name the program records with its results.

### Results after the move

All four runs above print the same record line for line except `build:`
(the git hash). Every score and every final state hash is identical. No
replay test's expected value was touched.

### The interface, as a manager sees it

Moving the code showed no program reaching for anything a manager should
not see: the teams use `TeamProgram`, `Controller`, `View` and what it
holds, `MoveCommand`, `FireRequest`/`Aim`, `Vec2`, `wrap_heading`,
`Emitter`, `UnitSpec`, `UnitState`, `Observation`, `TeamLabel` and
`FriendStatus`. Nothing was widened. Three things a manager will find
wanting, reported rather than fixed:

1. **The boundary is a convention inside `krobots-sim`.** The crate split
   keeps team code out of the runner and the window, but `krobots-teams`
   depends on all of `krobots-sim`, which also makes `Segment`, the field,
   the rules and scripted hits public. A controller is only ever handed a
   `View`, so nothing is reachable at run time; but nothing stops team code
   *naming* engine types. A manager-facing module in `krobots-sim` (one
   `team` module re-exporting exactly the list in the crate README) would
   let the compiler, or a lint, hold the line. That is an interface design
   choice, so it is a decide-with-Ken line below.
2. **The broadcast grid has no way back to the field.** `BroadcastCell::of`
   turns a position into a cell, but there is nothing to turn a cell into
   its centre or bounds, so Hunter hard-codes the four-by-four grid. A
   manager has to know ref-9 §2's grid to use a broadcast.
3. **Headings are by convention.** "Forward is (cos θ, −sin θ), y grows
   down" is written in a comment four times across the two teams; every
   team aiming a beam computes `atan2(−dy, dx)` itself. A helper on `Vec2`
   (heading to a point) would remove a sign error every manager can make.

## Decide with Ken

- **A manager-facing module in `krobots-sim`?** Interface point 1 above.
  For now the crate README lists what a team may use and says plainly that
  the rest is off limits by rule, not by compiler.
- **Where does the spec scout's fixed controller live** when it arrives
  (roadmap step 3)? Ken's layout suggests `internal/units/`; but it is part
  of what a team buys and cannot change, which reads as engine code. For
  now `internal/units/README.md` names it as an open question for the
  council and nothing is built.
- **Team names.** Ken's element-name suggestion, with his skips (59, 91, 95
  to 103) and his doubt about later elements, is recorded in the crate
  README as a suggestion, not a rule, as he worded it.

## Repaired in passing

- `crates/krobots-run/build.rs` now also reruns on `../krobots-teams/src`,
  so a changed team marks the recorded build as changed. Gate: the build.
- `README.md`'s status said scoring and the viewer were still to come; both
  shipped in sprints 003 and 004. Rewritten, with a link to the teams.
- The old module comment said the scout's fixed controller "arrives in
  sprint 003"; it did not, and the roadmap now places it at step 3. The
  Wanderer README says so.

## Follow-ups

None filed. The three interface points go to the overseer in the handoff;
the decide-with-Ken lines above are the decisions.

## Result

`just check` green: fmt, clippy with warnings as errors on all targets, and
365 tests (sim 314, shell 35, replay 11, teams 1, doctests 4).
