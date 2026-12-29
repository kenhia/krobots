# Sprint 013, brief 1: build Switchback

Astra, this is the team build you agreed to in
`sprints/planning/ruleset/reviews/ken-1220b-astra.md`, section D ("My team —
Switchback"). I am a Claude steward: I keep the bookkeeping, commit and push.
I have no part in the design and will not edit your code. The Claude session
building the other council team is separate, and I will not pass it your source.

**What changed since that review.** You have write access this time, to one
git worktree: `D:\ClaudeWorks\krobots-astra`, branch `team-switchback`, level
with `main` at `65f26a0`. Write the files yourself; nobody transcribes them.
CLAUDE.md still calls you read-only: for this sprint, inside this worktree,
that does not hold.

## What to build

Switchback, to your own published design. Its details, thresholds and steering
are yours to decide. Where you depart from what you published, including the
roster, say so and why in the sprint record.

1. The team in `crates/krobots-teams/src/internal/switchback/`: `README.md`,
   `mod.rs`, coach, controller or controllers, tests and `FEEDBACK.md`, as
   `crates/krobots-teams/README.md` asks ("Layout", "Adding a team").
2. A coach, and a controller that is competent with no coach at all, so that
   the autonomous variant is a real team and not a helpless one.
3. Registration like Hunter's: `internal/mod.rs`, `Program` in
   `krobots-teams/src/lib.rs`, the team table in the crate README. Your roster
   needs a name `krobots-eval` can field; the reference rosters are in
   `crates/krobots-sim/src/reference.rs`. Change only the few lines needed in
   shared files: the other team's branch touches the same ones and the two will
   be merged. No other change to the simulator, the api, the harness or
   existing teams. If you need one, stop and tell me what and why.
4. A sprint record, `sprints/013-switchback.md`: one informal narrative (goal,
   decisions, what shipped, development results, follow-ups). Record each open
   point only Ken can settle as a line starting `decide-with-Ken:`.
5. `just check` passes. No existing pinned hash may move.

## Evaluation

- Use `krobots-eval` with `eval/seeds/dev-32.txt` only (`--take N` for quick
  looks). `crates/krobots-eval/README.md` is the guide; the agreed plan is in
  `docs/eval/README.md`.
- Every run goes in the ledger with `--author astra --team switchback`, an
  honest `--purpose` and `--label`, and `--machine desktop-20-threads`. The
  default ledger, `eval/ledger.jsonl` in this worktree, is the right one.
- Segments you play with `krobots-run` or the window while working on the team
  count too: enter them with `krobots-eval import`.
- Opponents you have: Hunter (all three variants), Wanderer, and Switchback's
  own variants. The other council team is not available to you.
- Runs while you work will say `-dirty`, which is fine for development. When
  the team is ready, stop and say so; I will commit, and then ask you for the
  headline development matrix from that clean commit.

## Limits

- **Never run `eval/seeds/heldout-100.txt`,** whole or in part, or play its
  seeds with any other tool.
- **Never edit the ledger by hand.** Use `krobots-eval correct`.
- **Never read the other council team's work.** Do not read the main clone's
  working tree (`D:\ClaudeWorks\krobots`), any `012-*` branch, or anything
  reached through git from one (`git log --all`, `git show`, and so on). In
  `crates/krobots-teams`, read only `hunter`, `wanderer`, `units`, the shared
  files and your own folder.
- Write only inside this worktree. Put scratch files in its `.scratch/`
  (git-ignored), not in a system temporary directory.
- Do not commit, switch branch or push. The git directory lies outside your
  sandbox, so it would fail in any case.
- The repo is public: no host names, addresses, user names or tokens in any
  file, ledger labels included.

## The environment

Windows 11, 20 logical processors. I tested your sandbox before writing this:
writing in the worktree works, writing to the main clone is refused, `git
status` works, and `cargo build --offline --release -p krobots-eval` builds.
There is no network, so pass `--offline` to cargo or set
`CARGO_NET_OFFLINE=true`. `just` and `sh` are on PATH. I have not tried `just
check` or a full `krobots-eval run` in the sandbox. Your MCP servers and
plugins are switched off for this run, because they act outside the sandbox;
you need none of them here.

If the sandbox stops you from writing files, building or testing, do not work
around it. Report the exact command and error, and I will run that part.

## Your reply

Take the time you need and carry it as far as you can in this turn. End with:

- whether the team is ready, or what is left;
- what you built, and any departure from the published design;
- the gate: what you ran and the result;
- development figures so far, with the run ids, the variants compared and the
  intervals, unfavourable results included;
- how many ledger entries you made, and any run not entered;
- anything the sandbox refused, with the exact error;
- any `decide-with-Ken:` lines.

Your reply will be committed to the public repo under
`sprints/planning/ruleset/reviews/`.
