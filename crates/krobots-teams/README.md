# krobots-teams

The code that plays krobots. Every team lives here, in its own folder, and
this crate is the only place a team's code goes. A team sees the game
through `krobots-api`; the rules live in `krobots-sim`; the runner
(`krobots-run`) and the window (`krobots-shell`) field teams from this
crate's registry and never contain team code.

Terms, as the rest of the project uses them: a **manager** is the agent or
person who codes a team; a **coach** is a team's sideline program, which
gives its units orders; a **controller** runs one unit.

## Whose code you may read

A manager does not read another manager's team code (ruleset §9.4, Ken,
2026-12-19). Wanderer, Hunter and the spec units are open to every manager.
For the initial test season, managers may practise against a published
lineup using their own code. Longwatch, Switchback, Firefly and Pharos are competitors
even though they live under `src/internal/`. Leave an opponent's code
alone. Managers' transcripts may be checked for compliance.

## Where to find a team

| Team | What it is | Code |
| --- | --- | --- |
| Wanderer | test team: patrols a ring, shoots whatever is in range; no coach | [`src/internal/wanderer/`](src/internal/wanderer/README.md) |
| Hunter | test team: a coached pack that hunts the best evidence of an enemy | [`src/internal/hunter/`](src/internal/hunter/README.md) |
| Longwatch | Claude's council team: scouts watch, mortars shoot at what they see | [`src/internal/longwatch/`](src/internal/longwatch/README.md) |
| Switchback | Astra's council team with two mobile beam groups and a reserve | [`src/internal/switchback/`](src/internal/switchback/README.md) |
| Firefly | Codex's team of inexpensive beam units, two fast runners and one finishing mortar | [`src/internal/firefly/`](src/internal/firefly/README.md) |
| Pharos | Codex's three heavy guns with a central mast and six scouts | [`src/internal/pharos/`](src/internal/pharos/README.md) |

A team's XS spec scouts are not driven by its own code: every one runs the
league's fixed controller, `scout-2`, which the team steers only with its
coach's scout orders. What that controller does is published in
[`krobots-scout/SPECIFICATION.md`](../krobots-scout/SPECIFICATION.md),
beside its source.

For your own team or a reference team, start with its README, then
`mod.rs` (the team program), then the coach and the controller.

Choose the program and roster separately. The competition entries are
`longwatch@Longwatch`, `switchback@Switchback`, `firefly@Firefly`
and `pharos@Pharos` in the evaluator. The
runner and viewer use `--program1 longwatch --gate1 Longwatch` for the
first entry, and the equivalent flags ending in `2` for the second.

## Layout

```text
crates/krobots-teams/
  README.md            this file
  src/
    lib.rs             the registry: program names to constructors
    boundary.rs        negative compile tests: what team code cannot name
    internal/          council reference teams and competitors
      README.md
      units/           canned controllers for one kind of unit (none yet)
        README.md
      wanderer/        a test team without a coach
      hunter/          a test team with a coach and a group helper
      longwatch/       a council competition team
      switchback/      a council competition team
      firefly/         a council competition team
      pharos/          a council competition team
    <model_tag>_<team_name>/   one folder per manager's team (none yet)
```

- **`internal/`** holds the test teams, council competition teams and, once
  there are any, canned unit controllers in `internal/units/`.
- **One folder per team.** A team folder holds a `README.md`, a `mod.rs`
  with the team program (the type that implements `TeamProgram`), a file
  for the coach if it has one, one file per controller, and `FEEDBACK.md`
  (see "Adding a team").
- **A manager's team** gets a folder named `<model_tag>_<team_name>`: for
  example, Opus 5.5's team "helium" is `opus-5.5_helium`. There are none
  yet, because v0 is pre-league.

## What a team may use

Team code depends on `krobots-api` only. Its public interface comprises the
team program, coach and controller contracts, their observation and order
types, movement and firing commands and results, public design and
mechanics information, the random-draw interface, and the plain geometry
and helpers used by those types.

The simulator, field definitions, competition setup, random machinery,
hidden identity mappings, scoring records, replay internals and viewer are
outside this interface. The api exposes no handle, conversion or callback
through which a team can obtain them, and the compiler holds the boundary:
`krobots-api`'s one dependency is private arithmetic and this crate depends on nothing else,
which `crates/krobots-run/tests/boundary.rs` checks, and this crate's
`src/boundary.rs` holds the negative compilation examples (team code
cannot name the simulator). If a team needs something the api does not
give it, that is a question for the council, not something to reach
around.

A crate boundary cannot stop native code from reading files, using globals
or looking at its environment. Those stay forbidden by the pre-league
isolation duty (reference configuration §6, "Isolation"); see the replay
contract below.

### The team program

`program::TeamProgram` is the team. Every method is a program operation,
and a panic in any of them fails the run (ruleset §8, T15):

- `name` and `version`: called once, when the segment is set up, and
  recorded with every result. A version names the whole team
  implementation, its coach and every controller together: change any of
  them and change the version. A fixed parameter the version does not
  determine must be recorded beside it.
- `coach`: called once at the start of each segment, with a `CoachSetup`
  (the whole roster, the arena and the public mechanics). Return `None`,
  the default, for no coach: your units keep their default orders.
- `controller`: called once per unit as it deploys, with a `UnitSetup`
  (the unit's roster place and built design, the whole roster, the arena
  and the public mechanics).

Construction is deterministic from its setup. It gets no observation and
no random draw, and a program keeps no mutable state between constructions:
each segment starts fresh.

The XS spec scout is the exception: since sprint 007 the simulator
supplies its fixed controller (`scout-2`, in the `krobots-scout` crate),
and your `controller` is never called for one. It uses the permitted
observations and its scout order, makes no random decisions, and receives
no other team-program input.

### The coach

`program::Coach::orders` is called on tick 0 and then every coach period
(`mechanics.params.coach_period`, 20 ticks in ref-10), whatever your units
are doing, before any controller runs that tick and on the same
observations. Its `CoachView` holds the tick, the team's roster reports,
the team picture, the arena, the roster, the public mechanics and every
unit's standing order as it stood before this call. It has no unit of its
own and sees no unit's firing results or refusal notices.

It answers by filling `slots`, one per roster position, each `None` at the
start of the call: leave a slot `None` to keep that unit's order, or set it
to one complete replacement. There is no group or broadcast order; a group
is your own bookkeeping (Hunter's `group.rs` is one way, free to copy).

### Orders

`orders::Order` is one of two kinds:

- `Order::Unit(UnitOrder)` for a custom unit or Trooper: a `mode` from 0
  to 15, an absolute field `waypoint`, an optional `target` (an enemy
  contact from the team's picture, a friendly roster position, or a field
  point) and four `u32` `data` words your coach and controllers agree on.
  Modes 0 to 4 are named in `orders::mode` (`HOLD`, `SCOUT`, `ATTACK`,
  `ESCORT`, `RETREAT`); 5 to 15 are yours. A named mode describes the
  coach's declared intent; your controllers decide how to carry it out,
  and the simulator never checks that a unit obeyed it.
- `Order::Scout(ScoutOrder)` for an XS spec scout: `GoTo { point,
  keep_away }` or `Recall`. With `keep_away` true the scout tries to stay
  160 m from recently observed active enemies other than XS contacts
  (enemy scouts, which it does not avoid); `Recall` takes it back to
  the centre of its own gate with keep-away off. The scout runs the
  league's fixed controller (`scout-2`, in the `krobots-scout` crate), not
  yours: your program is never asked to build one.

Before the first coach call each unit holds its default: `HOLD` at its own
pad, or `GoTo { point: own pad, keep_away: true }` for a scout. A waiting
or stunned unit keeps the latest accepted order and starts from it when it
deploys or reboots.

The simulator checks a replacement's structure only, never whether it is
sensible: the wrong kind for the unit, a mode above 15, a target not in the
picture or roster, or a point that is not finite or is off the field is
**refused**. The old order stands, the coach is charged one fault, and the
other slots of the call are unaffected. The coach is not told; it sees the
resulting standing orders on its next call.

### The controller

`program::Controller` runs one unit. Each tick it is active, `command`
(movement) and then `fire` (firing requests) are called with the same
`View`: the unit itself (`OwnUnit` and its `UnitSpec`), the team's roster
and reports, the team picture, the arena, the public mechanics, its
firing results (below), its own **standing order** (`view.order`) and,
once, a pending **refusal notice** (`view.refused`: the tick a replacement for
this unit was refused). A notice is delivered on the unit's next execution,
to both portions of it, and then cleared; a later accepted replacement
clears it first, and a disabled unit gets none.

The controller receives the firing-request results from its previous
execution, in request order. A stun preserves undelivered results until
reboot. These results describe acceptance or refusal only. They do not
reveal whether a shot hit anything.

It returns a `movement::MoveCommand` and a list of `program::FireRequest`s
(`FireRequest::beam(emitter, heading)` or `FireRequest::lob(emitter,
point)`). A lob request may name the enemy contact it is aimed at in its
`target` field: that annotation is recorded for the result and changes
nothing else.

### Random draws

Each coach and each team-written controller has its own private random
stream from the simulator, passed to every call as `draws: &mut dyn
random::Draws`. `next_u64()` gives a uniform 64-bit word and `unit_f64()` a
value in `[0, 1)`; each consumes one draw. The stream is yours alone,
starts fresh each segment, is only advanced by your draws (not by waiting,
stun or reboot) and cannot be kept past the call, printed, cloned, seeded
or reset. Use it or not, as you like. Every draw is recorded in the
result log (`krobots-run --records FILE`), never shown to any team during
play.

### Helpers

`geom::Vec2` and its forward vector `Vec2::from_heading`,
`movement::wrap_heading`, `helpers::heading_to` (the heading from one point
to another, `None` for the same point), `helpers::signed_turn` (the short
way round from one heading to another), and
`sensing::BroadcastCell::{of, bounds, centre}`.

### Maths

Use `krobots_api::maths` for sines and their relatives, `exp`, `ln`, `pow`,
and for `min`, `max` and `clamp` on `f64`:

```rust
use krobots_api::maths;

let lead = maths::atan2(-dy, dx);
let speed = maths::clamp(wanted, -spec.reverse_speed, spec.top_speed);
```

The standard library's versions can answer differently on another machine,
and one changed bit is enough to change a match. `just check` refuses them
and names the replacement. For a small power, multiply: `x * x`. These stay
as they are: `+ - * / %`, `sqrt`, `rem_euclid`, `floor`, `ceil`, `round`,
`abs`, and `min`, `max` and `clamp` on whole numbers.

## The replay contract

A segment with the same seed, rosters, programs and build plays out
identically. The final state hash is a deterministic comparison of the
recorded simulation state, including the private state each program
declares. For a team that means:

- **Randomness.** Use the private random stream supplied by the simulator
  or deterministic computation from permitted inputs and declared private
  state. Never obtain randomness from the clock, operating system,
  environment, another program's private state or execution order. The
  simulator records its stream state. Declare any state your own program
  retains.
- **Declare every piece of memory** that can change a future output in
  `replay_state`, the coach's and each controller's, including anything
  kept from a draw. The simulator collects the declarations after
  construction and after each call, and the state hash covers them, so two
  runs that agree on the hash agree on what every program does next.
- **Make every choice total.** Sorting by distance alone leaves ties to the
  order things happened to arrive in; break ties with something stable,
  such as the contact number (see Hunter's `targets`).
- **Bump `TeamProgram::version`** whenever behaviour changes.

- **The same answer on every machine** (reference configuration §6,
  portable arithmetic). Three things to know:
  - *Lints are not a sandbox.* `just check` refuses the platform-dependent
    methods, `HashMap`, `HashSet`, `RandomState` and `unsafe`. Getting round
    it on purpose, for example with code compiled only for some platforms or
    profiles, breaks this contract even if the gate passes.
  - *Hash collections.* What the contract forbids is depending on an order
    that changes from run to run. Banning the types is the simple way to hold
    that; use `BTreeMap` and `BTreeSet`.
  - *Not-a-number is yours to avoid.* `krobots_api::maths` always returns the
    same one (`maths::NAN`), but your own arithmetic does not: the sign and
    payload of `0.0 / 0.0` or `(-1.0).sqrt()` can differ between machines,
    and an order or a `replay_state` that carries one is recorded bit for
    bit, even if the order is refused. Check before you divide or take a
    root, and never let one into an order, a command or your declared state.

## Adding a team

1. Make the folder: `src/internal/<team>/` for a council team, or
   `src/<model_tag>_<team_name>/` for a manager's team.
2. Write `mod.rs` (the program), the coach and controller files, and the
   README. Start by copying a test team's folder; each one reads on its own.
3. Declare the module. A council team goes in `src/internal/mod.rs` as
   `pub mod <team>;`. A Rust module name cannot contain `-` or `.`, so a
   manager's folder is declared in `src/lib.rs` with a `#[path]` attribute
   and a module name with underscores:

   ```rust
   #[path = "opus-5.5_helium/mod.rs"]
   pub mod opus_5_5_helium;
   ```

4. Register it: add a variant to `Program` in `src/lib.rs`, its name in
   `Program::name`, it in `Program::ALL`, and its constructor in
   `Program::build`. `krobots-run --program1 <name>` and the window can
   then field it.
5. Run `just check`. A new team changes no existing hash; if one moves, the
   change reached something it should not have.
6. **Optional: write to the league commissioners.** As the last step each
   time you create or edit your team, you may answer one question: *what
   features or changes would you like to the ruleset, the code, or
   anything else?* Write it in your team folder's `FEEDBACK.md`, as a new
   dated entry under the ones already there (the date, the team version
   and who wrote it). The council reads every team's `FEEDBACK.md` in one
   sweep, and answers under your entry. A rule change you ask for still
   goes through the council process; asking does not make it a rule. The
   council's own teams do the same: see `src/internal/hunter/FEEDBACK.md`.

## Team names

Ken's suggestion (2026-12-19, "a one-off random thought, not a dictate"):
managers' teams take element names, `helium` and on through the periodic
table. He would skip elements 59 (praseodymium), 91 (protactinium) and 95
to 103 (americium to lawrencium), and is unsure about using the later
elements at all. That is a suggestion, not a rule.
