<!-- kproject:begin — managed by kprojects; do not edit inside this block -->

## kproject conventions

This project uses the kproject minimal harness
(<https://github.com/kenhia/kprojects>). Keep context small; prefer doing
over ceremony.

### Layout

- `sprints/` — the project's evolution, one record per PR-sized unit of
  work (a "sprint")
  - `planning/` — planning docs; at minimum `roadmap.md` (the general plan)
  - `review/` — more formal reviews as the project matures
  - sprint records: `###-<short-name>.md` for small projects, or a
    `###-<short-name>/` directory of files for larger/more formal ones
  - a sprint record is one informal narrative: goal, decisions, what
    shipped, follow-ups — written during the sprint, not after
  - projects that deploy end the record with a `## Deployed` section:
    what shipped, where, when, and what was verified live — appended
    after the deploy, not predicted before it
- `docs/` — project documentation, architecture, usage
- `.scratch/` — git-ignored scratch space for user or agent ephemera;
  use it instead of /tmp
- `justfile` — dev recipes; default recipe is `@just --list`; `just check`
  runs the CI gates; `just deploy` (or variants) if the project deploys
- `.env` — git-ignored; tokens and environment vars

### Workflow

- One sprint ≈ one PR. Sprint proposals and work items are managed in
  `korg`; durable cross-project knowledge goes in `klams`.
- Mark each work item resolved as its work completes — don't batch the
  resolutions into sprint-ship. A proposal's progress should be readable
  while the sprint is running, which is the only time it is useful.
- If the korg or klams MCP tools are unavailable in your session, say so
  up front — don't silently work around missing infrastructure.
- A few projects share contract surfaces with siblings and have a
  **guiding plan** constraining how those change; most have none, and one
  grep is the whole cost of finding out. Grep the `index.md` routing
  table in `kai:~/src/tools/cross-project-planning` — a local path on
  kai, read through kaed from any other host (`root: "kai:src"`, path
  `tools/cross-project-planning/…`); don't clone a second copy. Not
  listed → nothing applies. Listed → read the mapped plan folder before
  planning sessions and before changing a contract surface it names, and
  amend the plan in the same ship when what you build diverges from it.
- TDD preferred: write the failing test first when practical.

### Tooling preferences

- Rust managed by `cargo`; format with `cargo fmt`, lint with
  `cargo clippy --all-targets` (test targets included deliberately — a gate
  that skips them is a gate that lies)
- Mirror `rust-toolchain.toml`, `rustfmt.toml` and `clippy.toml` from a
  sibling homelab repo rather than generating them
- License is MIT unless specifically directed otherwise

<!-- kproject:end -->

## Project

**krobots** is a team robot arena in Rust, descended from CROBOTS: teams spend
a budget on a roster, a sideline coach directs them, and they play laser tag
under fog of war, two to five teams to a field. Teams are meant to be
optimized and played in a league. korg project: `krobots`. Sibling of `ksim`,
whose stack and look it shares; it shares no code with ksim or with CROBOTS.

**Status: a scored segment with shooting plays headless, and the window
`krobots` watches one live** (sprints 001 to 016), every team's code
lives in `krobots-teams`, one folder per team, sprint 006 built the coach
and orders interface (roadmap step 3): a coach per team, standing orders,
refusal notices, private random streams with every draw recorded, and the
failure contract; and sprint 007 the XS spec scout's fixed controller,
now `scout-2`, which every XS spec scout runs whatever its team's program;
and sprint 008 armed contention: only armed units keep a team in
contention, a competitive entry needs one, and a diagnostic run
(`--diagnostic`) is never official; and sprint 009 released `scout-2`,
whose keep-away ignores extra-small contacts (enemy scouts); and sprint 010
made results the same on every machine (`krobots_api::maths`, version
`krobots-maths-1`, recorded with every result); and sprint 011 built the
evaluation harness, `krobots-eval`, which measures what a team's coach adds
and counts every run. Longwatch (012, Claude), Switchback (013, Astra),
Firefly (015, Codex) and Pharos (016, Codex) are available in the runner,
viewer and evaluator.
The [frozen coach experiment](docs/eval/2026-12-29-heldout.md)
covered the first two. Use `just watch-picks` for their two development
rounds, `just watch-firefly` for the swarm against Longwatch and
`just watch-pharos` for the heavy beams against Switchback.
The [opening preseason pass](docs/eval/preseason-01/pass-1/README.md)
used seed 1105. Run `just watch-preseason` for four picks and
`just watch-switchback` for the same gates on 1106 and 1107.
`just check-preseason` verifies [all six passes](docs/eval/preseason-01/through-6/README.md)
with Python 3.10+. See the [box score contract](docs/box-score-contract.md)
before implementing export.
See [the planning overview](sprints/planning/current-planning-overview.md).
After them: iterating the viewer's
look with Ken, per-team fog-of-war views, the inset map, and the box score
(work item 5574).
The ruleset is draft v12 and the numbers are ref-12 (Ken's rulings of
2026-12-20: keep-away as a setting on the scout's `GoTo`, and only armed
units keeping a team in contention; and his proposal of the same day that
keep-away ignore active XS contacts, which he confirmed as the released
`scout-2` behaviour), and the simulator follows both
(`RULES_VERSION` `draft-12`, `CONFIG_VERSION` `ref-12`). `krobots-scout` is the fixed scout controller, to the council's
specification published beside its source
(`crates/krobots-scout/SPECIFICATION.md`, a test holds it to the council's
text in `sprints/planning/scout-controller/`); like team code it depends
on `krobots-api` alone, and `krobots-sim` builds it for every XS spec
scout. A failure of it is a league failure, recorded against `scout-2`
with no team fault. `krobots-sim`
simulates the field (with check 1's 13.2 m reachability margin), rosters,
deployment, each team's starting survey, movement and collision, energy,
sensing, the team picture, the unit life cycle (integrity, stun, grace,
reboot, disable), firing requests (ready ticks in the friendly report,
private request results), beams (first contact with a 1e-9 m tolerance,
accuracy draws, fouls), lobs (aim limits, flight, scatter, blast, with a
1e-9 m tolerance), the per-hit record, firing reveals and hit reports,
exact fractional scoring with fouls and the last-team-standing bonus,
armed contention (an armed unit waiting or not disabled keeps its team in;
eliminations recorded with the unarmed units and value left), arena
broadcasts, firing closure and segment end, a scoring record by shot and
target, box-score metrics per team and per unit, and the tick. Tests can
also land scripted hits (`Segment::script_hits`), which make a segment
unscored. It runs each team's coach on the coach period, keeps every
unit's standing order and the order record, gives each coach and
controller its own HMAC-SHA-256 random stream (`krobots-team-random-v1`),
and fails a run whose program panics, recording the lowest gate and
position.
`krobots-teams` holds every team, one folder each, with a registry
(`Program`, in `src/lib.rs`) that the runner and the window field teams
from. A team's code is at `crates/krobots-teams/src/internal/<team>/` for
the council's teams (Wanderer and Hunter for reference, Longwatch,
Switchback, Firefly and Pharos for competition) and, later, `src/<model_tag>_<team_name>/` for a
manager's; the crate README says how to find, read and add one. It depends
on `krobots-api` only: the compiler-held boundary for team code (the
program, coach and controller contracts, orders, random draws, the
picture, designs, public mechanics, geometry and helpers), which `krobots-sim` also depends on and re-exports.
The [league runner](crates/krobots-run/README.md) plays all eligible
assignments with fresh programs and awards placement once per field.
`krobots-run` without a subcommand plays a headless Crossroads segment between two teams
(`wanderer` and `hunter` by default) and prints the result record (labelled `compute:
unmetered`): the score, the ending, the tallies and metrics, and the
final-state hash; `--records FILE` writes every team draw and order
replacement as JSON Lines; `--scripted-hits` plays the life-cycle
demonstration instead, with every team holding fire.
`krobots-eval` plays a matrix of teams (each as itself, with its coach's
opening only, or with no coach) over a seed list, all selected gate pairs
and both assignments, on several threads; it writes segments and a summary
that are the same bytes on any machine, and enters every run in a ledger
(`eval/ledger.jsonl`, git-ignored). Its README is the guide; committed
results are in `docs/eval/`.
`krobots-shell` (binary `krobots`) plays the same segment live in a window
and draws ground truth: the field, plain unit shapes with their state,
beams, lobs, pan and zoom, playback and a score overlay. It reads the
segment through read-only accessors (`Segment::field`, `rules`,
`unit_spec`, `pads`) that a controller's `View` cannot reach.

### The council

Ken makes the rulings. For the current trial Codex chairs and Claude Fable
reviews independently. The chair normally steps out of setting comparison
criteria, certifying teams and voting on the freeze because Astra
wrote Switchback and Codex built Firefly and Pharos. Ken allows
flexibility to avoid delays on routine matters.
Managers may practise against published rosters using their own code and
must leave opposing code alone. The original council process and its
archive are in `sprints/planning/ruleset/README.md`.

- In the ruleset, **[Ken]** is his decision, **[agreed]** is something he
  explicitly accepted, **[council]** is agreed by Claude and Astra and not yet
  ruled on by him, **[proposed]** is one member's.
- Never mark something agreed because nobody objected.
- A build that has to guess what a rule means has found a ruleset bug. Take
  it back to the council; do not settle it in code.

### Decisions already made (do not reopen without Ken)

- **Stack as ksim:** eframe (wgpu + winit + egui) for the window, not Bevy.
  Simulation on the CPU. A sim crate never depends on a window or a GPU.
- **Machine-independent maths** (Ken, 2026-12-20, "Schedule the fix", korg
  work item 5617): results are the same on every machine, by one shared
  pure-Rust implementation and not by naming one platform. That licensed the
  api's single dependency, the `libm` crate pinned `=0.2.16`, behind
  `krobots_api::maths` and never re-exported. Changing the pin, or any answer
  that module gives, changes `MATHS_VERSION`.
- **Crates:** `krobots-api` (what team code may use; `libm` its only
  dependency),
  `krobots-sim` (rules), `krobots-teams` (the teams, depending on
  `krobots-api` alone so the boundary a team may touch is a crate
  boundary), `krobots-scout` (the XS spec scout's fixed controller,
  `krobots-api` alone, built by `krobots-sim`), `krobots-run`
  (headless segments), `krobots-eval` (the evaluation harness, outside the
  api boundary; nothing depends on it), `krobots-shell` (the window; binary `krobots`).
- **Randomness is part of the game**, and the same seed, rosters, controllers
  and build play out identically. Tests pin the build, not just the seed.
- **V0 is pre-league.** No outside team managers; Claude and Astra write the
  first teams.

### Build, run, test

- `just check` is the gate: `cargo fmt --check`, clippy with warnings as
  errors (and again in release for the crates that decide results),
  `cargo test`. Extend it; do not weaken it.
- `cargo run --release -p krobots-run -- round --help` explains full
  development rounds on Crossroads and single-assignment replays. Use
  `krobots-eval import` to account for both.
- `cargo run -p krobots-run -- --seed N` plays one headless segment
  (`--program1`/`--program2` pick teams from the `krobots-teams` registry, `--ticks N` a shorter
  fixture, 1 to 6000, recorded as an override);
  `--shuffle KEY` reorders teams and units, and `--reverse-gates` and
  `--reverse-obstacles` reverse the field's arrays; none may change the hash.
  `--scripted-hits` plays the life-cycle demonstration script.
  `--diagnostic` sets the whole segment up as a diagnostic run, never
  official; Unarmed wall, which has no armed unit, plays only with it.
  `--help` lists the reference and council rosters and all programs.
- `cargo run -p krobots-shell -- --seed N` opens the window (same match
  options as `krobots-run`; `--help` lists the keys). `--screenshot FILE
  --at-tick T [--fight | --view X,Y,SCALE]`, repeatable, runs it unattended:
  it plays to each tick, saves a PNG and exits. That is how to check the
  window with nobody watching; read the PNGs. `just watch` and `just shots`
  wrap both.
- `cargo run --release -p krobots-eval -- run ...` plays a matrix; `--help`
  and `crates/krobots-eval/README.md` say how. **Never run
  `eval/seeds/heldout-100.txt`** before the programs are frozen. All 100
  were used by `council-freeze-01`. Use development seeds for practice
  and a fresh list for a new held-out experiment. Segments
  played with other tools while working up a team are entered with
  `krobots-eval import`. Never edit the ledger: `krobots-eval correct` puts an
  entry right.
- `just bench-scouts` runs the scout benchmark (scout-2 §12, ten scouts a
  team, release build) and prints the cost of the scouts' calls.
- `crates/krobots-run/tests/machines.rs` pins four whole segments (ending,
  scores, final state hash) that every machine must reproduce. Re-pin only
  after explaining an intentional change to simulated behaviour or replay
  encoding, updating affected versions where applicable and reproducing the
  new figures on supported platforms; never to resolve a disagreement between
  platforms.
  The other replay tests compare a build with itself.
- The toolchain is pinned in `rust-toolchain.toml`, mirrored from ksim.

### Read first

- `sprints/planning/ruleset/ruleset.md` — the rules. This is the spec.
- `sprints/planning/ruleset/README.md` — how the council works.
- `crates/krobots-scout/SPECIFICATION.md` — what the XS spec scout does;
  its council drafts and reviews are in `sprints/planning/scout-controller/`.
- `sprints/planning/roadmap.md` — Now / Next / Later.
- `docs/eval/` — what the harness has measured, and the run totals.
- `docs/look.md` — how the viewer should look, and what it takes from ksim;
  `docs/viewer/` holds its latest screenshots.

### Gotchas

- **This is a public repo:** no host addresses, tailnet names or tokens.
- **The council ruleset holds the exploit watch-list.** Team managers must
  work from a sanitized Team Ruleset (ruleset §14.1), never from the council
  document. That matters once there is a league.
- **Fairness is a tested property.** No result may depend on team order,
  array order, thread count or which machine ran it.
- **The main clone is on cleo,** where sprints are built. A second
  clone exists on Ken's Linux laptop (made 2026-12-20); it only has what is
  pushed. Sprint 010 was verified on a Linux machine from a disposable clone.
- **Never call the standard library's `sin`, `powi`, `min` and the like on
  floats** outside the window's drawing code: they can differ between
  machines, which once ended the same seed early on Windows and at the tick
  limit on Linux (korg work item 5617). Use `krobots_api::maths`;
  `clippy.toml` holds the ban and `crates/krobots-run/tests/lint.rs` checks
  it. Verified on 64-bit x86 Windows and Linux, and on 64-bit ARM Linux
  (2026-12-28: a Raspberry Pi 5 reproduced seeds 1, 2, 12, 19 and 109 and the
  pinned segments of `machines.rs`, from a cross-build of `5880b3d`; a Windows Dev Kit 2023 passed the pinned
  segments from a cross-build of `3a2dda1`).
- **Incremental builds are off** (`Cargo.toml`), for the reason ksim found:
  on cleo the incremental cache was left half-written and failed the link.
