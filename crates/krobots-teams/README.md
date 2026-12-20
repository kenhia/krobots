# krobots-teams

The code that plays krobots. Every team lives here, in its own folder, and
this crate is the only place a team's code goes. The rules live in
`krobots-sim`; the runner (`krobots-run`) and the window (`krobots-shell`)
field teams from this crate's registry and never contain team code.

Terms, as the rest of the project uses them: a **manager** is the agent or
person who codes a team; a **coach** is a team's sideline program (it does
not exist yet); a **controller** runs one unit.

## Where to find a team

| Team | What it is | Code |
| --- | --- | --- |
| Wanderer | test team: patrols a ring, shoots whatever is in range | [`src/internal/wanderer/`](src/internal/wanderer/README.md) |
| Hunter | test team: moves as a pack toward the best evidence of an enemy | [`src/internal/hunter/`](src/internal/hunter/README.md) |

Each team's folder starts with a README saying what the team tries to do,
how it decides, and what it deliberately does not do. Read that first, then
`mod.rs` (the team program), then the controller.

## Layout

```text
crates/krobots-teams/
  README.md            this file
  src/
    lib.rs             the registry: program names to constructors
    internal/          built by the council, open to every manager as reference
      README.md
      units/           canned controllers for one kind of unit (none yet)
        README.md
      wanderer/        a test team: README.md, mod.rs, controller.rs
      hunter/          a test team: README.md, mod.rs, controller.rs
    <model_tag>_<team_name>/   one folder per manager's team (none yet)
```

- **`internal/`** holds what the council (Claude and Astra) builds for
  everyone: the test teams today, and canned unit controllers in
  `internal/units/` once there are any. Every manager may read it and
  borrow from it.
- **One folder per team.** A team folder holds a `README.md`, a `mod.rs`
  with the team program (the type that implements `TeamProgram`), and one
  file per controller. A team that gives every unit the same controller, as
  both test teams do, has one `controller.rs`.
- **A manager's team** gets a folder named `<model_tag>_<team_name>`: for
  example, Opus 5.5's team "helium" is `opus-5.5_helium`. There are none
  yet, because v0 is pre-league.

## What a team may use

A team depends on `krobots-sim` and nothing else. From it, a team uses only
what the rules give a controller:

- `segment::TeamProgram`: the team. The engine calls `controller` once per
  unit as the unit deploys, with the unit's roster place and built design.
- `segment::Controller`: one unit. Each tick, `command` (movement) and then
  `fire` (firing requests) with the same `View`; `replay_state` declares
  everything the controller remembers.
- `segment::View` and what it holds: `OwnUnit`, `UnitSpec`, the team's own
  roster reports (`FriendlyReport`, `FriendStatus`), the team picture
  (`sensing::Picture` with its `Observation`s, gates, pads, firing reveals,
  hit reports and arena broadcasts), the `Arena`, and last tick's
  `FireResult`s.
- What a controller returns: `movement::MoveCommand`, `segment::FireRequest`
  with an `Aim`.
- Plain helpers: `geom::Vec2`, `movement::wrap_heading`, and the types
  above need (`unit::Emitter`, `sensing::UnitState`, `sensing::TeamLabel`).

`krobots-sim` is one crate, so a team *could* name other things in it: the
`Segment` itself, the field, the rules. **It must not.** A controller is
only ever handed its `View`, so the engine cannot be reached at run time,
but code that names engine types is reading the answer key, and the
boundary is not yet enforced by the compiler. If a team needs something the
list above does not give it, that is a question for the council, not
something to reach around.

## The replay contract

A segment with the same seed, rosters, programs and build plays out
identically, and the final state hash proves it. For a team that means:

- **No randomness of its own** and no reading the clock, the environment or
  anything outside the `View`.
- **Declare every piece of memory** that can change a future command in
  `Controller::replay_state`. The state hash covers it, so two runs that
  agree on the hash agree on what every controller does next.
- **Make every choice total.** Sorting by distance alone leaves ties to the
  order things happened to arrive in; break ties with something stable,
  such as the contact number (see Hunter's `targets`).
- **Bump `TeamProgram::version`** whenever behaviour changes. The name and
  version are recorded with every result.

## Adding a team

1. Make the folder: `src/internal/<team>/` for a council team, or
   `src/<model_tag>_<team_name>/` for a manager's team.
2. Write `mod.rs` (the program), the controller file or files, and the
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

## Team names

Ken's suggestion (2026-12-19, "a one-off random thought, not a dictate"):
managers' teams take element names, `helium` and on through the periodic
table. He would skip elements 59 (praseodymium), 91 (protactinium) and 95
to 103 (americium to lawrencium), and is unsure about using the later
elements at all. That is a suggestion, not a rule.
