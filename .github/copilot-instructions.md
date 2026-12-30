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

**Status: pre-league.** The simulator plays scored games. Longwatch and
Switchback have completed the first coach experiment. Start with
`sprints/planning/current-planning-overview.md` and `CLAUDE.md` for current
project details. Use development seeds for practice. The 100 seeds in
`heldout-100` have already been used.

### The council

Ken makes the rulings. Codex chairs the current trial and Claude Fable
reviews independently. Managers may practise against published lineups
using their own code. Opposing code stays off limits to managers.
`sprints/planning/ruleset/README.md` describes the process, and every draft,
every note of Ken's (verbatim) and every review is kept beside it.

- In the ruleset, **[Ken]** is his decision, **[agreed]** is something he
  explicitly accepted, **[council]** is agreed by Claude and Astra and not yet
  ruled on by him, **[proposed]** is one member's.
- Never mark something agreed because nobody objected.
- A build that has to guess what a rule means has found a ruleset bug. Take
  it back to the council; do not settle it in code.

### Decisions already made (do not reopen without Ken)

- **Stack as ksim:** eframe (wgpu + winit + egui) for the window, not Bevy.
  Simulation on the CPU. A sim crate never depends on a window or a GPU.
- **Crates.** `krobots-teams` and `krobots-scout` each depend only on
  `krobots-api`. The other crates are `krobots-sim` (rules), `krobots-run`
  (headless games), `krobots-eval` (evaluation) and `krobots-shell` (window).
- **Randomness is part of the game**, and the same seed, rosters, controllers
  and build play out identically. Tests pin the build, not just the seed.
- **V0 is pre-league.** No outside team managers; Claude and Astra write the
  first teams.

### Build, run, test

- `just check` is the gate: `cargo fmt --check`, clippy with warnings as
  errors, `cargo test`. Extend it; do not weaken it.
- The toolchain is pinned in `rust-toolchain.toml`, mirrored from ksim.

### Read first

- `sprints/planning/ruleset/ruleset.md` — the rules. This is the spec.
- `sprints/planning/ruleset/README.md` — how the council works.
- `sprints/planning/roadmap.md` — Now / Next / Later.
- `docs/look.md` — how the viewer should look, and what it takes from ksim.

### Gotchas

- **This is a public repo:** no host addresses, tailnet names or tokens.
- **The council ruleset holds the exploit watch-list.** Team managers must
  work from a sanitized Team Ruleset (ruleset §14.1), never from the council
  document. That matters once there is a league.
- **Fairness is a tested property.** No result may depend on team order,
  array order, thread count or which machine ran it.
- **Incremental builds are off** (`Cargo.toml`), for the reason ksim found:
  on cleo the incremental cache was left half-written and failed the link.
