# krobots-eval

Plays teams against each other over many seeds, says what their coaching
added, and keeps account of what the runs cost. The design is Astra's
([ken-1220b-astra.md](../../sprints/planning/ruleset/reviews/ken-1220b-astra.md),
section D); how it was built is in the
[sprint record](../../sprints/011-evaluation-harness.md). It changes neither
the simulator nor any team's code. Results so far are in
[docs/eval/](../../docs/eval/README.md).

## The experiment

Any registered team can be fielded three ways, with the same hardware and
controllers:

| Variant | Coaching |
| --- | --- |
| `autonomous` | none: the program supplies no coach |
| `opening-only` | the team's own coach on tick 0, then nothing |
| `full` | the team as it is |

**Full minus opening-only** is the primary figure: what coaching adds after
the opening. Full minus autonomous and opening-only minus autonomous are
secondary. A team whose controllers do nothing useful without orders makes
its autonomous variant a weak opponent, and says little about its coach.

A **round** is one seed on one pair of gates, played in both gate
assignments. Placement points (ruleset §1) are worked out for each round,
before anything is averaged. The **independent observation is a competition
seed**: each gate pair gives one difference a seed, and a pooled figure
averages the gate pairs within the seed first. Intervals are 95% Student's t
over seeds. A round with a failed segment has no result; its seed is left out
and listed, never counted as zero.

## Run a matrix

Build the release profile from a clean commit, so that the output names it.

```sh
cargo run --release -p krobots-eval -- run \
  --first hunter:autonomous@Balanced \
  --first hunter:opening-only@Balanced \
  --first hunter@Balanced \
  --second wanderer@Balanced \
  --seeds eval/seeds/dev-32.txt \
  --author claude --team hunter --purpose development \
  --label "first look" --machine desktop
```

`--help` lists every option. Every first team plays every second team. The
first team is always entrant 1 and the second entrant 2, whichever gates they
stand at, so a team keeps its random streams when another variant replaces
it. `--take N` uses the first N seeds. `--jobs` is how many segments play at
once (default: half the logical processors) and changes nothing but the time.

A run writes a new directory, by default in `eval/out/` (git-ignored), and
never writes over an old one:

| File | Holds |
| --- | --- |
| `segments.jsonl` | the build, versions and plan; each team's complete roster; every segment |
| `summary.jsonl` | one object a comparison, one a pairing: every figure, exact |
| `summary.md` | the same for reading |
| `SHA256SUMS` | digests of the three; `sha256sum -c SHA256SUMS` checks them |

These hold no clock, thread count or machine, so the same build and schedule
give the same bytes anywhere. Exact amounts are fractions in strings with a
rounded reading beside them; an interval's ends are `f64` bits with a decimal
beside them.

If full and opening-only do not open with the same orders and draws, the run
stops with an experiment error.

In the summary's comparison tables, *Entrant* says which side's coaching
changes and *Pairings* which two pairings are compared. When both sides field
the same variants, the team names alone do not tell the rows apart.

To look into one segment, play it again and write its complete records (every
draw and order, as `krobots-run --records` does). Compare the final state hash
it prints with the segment's line:

```sh
cargo run --release -p krobots-eval -- records \
  --first hunter:opening-only@Balanced --second wanderer@Balanced \
  --seed 1101 --gates 1-3 --assignment swapped \
  --author claude --team hunter --purpose reproduction --parent RUN \
  --label "why did it lose" --machine desktop --out .scratch/one.jsonl
```

It is a run like any other and is entered in the ledger. `RUN` is the run it
repeats; a reproduction must name one.

## Seeds

Lists are in `eval/seeds/`, each marked `kind: development` or
`kind: held-out`.

- `dev-32`: use freely.
- `heldout-100`: **not to be run until the programs are frozen.** The tool
  refuses it unless `--frozen` names the very commit the running program was
  built from (the 12 characters a build records, or the full hash), built
  clean. Its seeds are refused in any development list.

Running part of the held-out list is seeing that part. Do not tune on what it
showed and then report the same seeds as fresh evidence. Repeating a frozen
run confirms it; it is not more evidence.

## The ledger

Every run is entered in `eval/ledger.jsonl` (git-ignored: it changes with
every run): who ran it, for which team and purpose, on what build and
schedule, and what it cost. A line is written before the first segment, every
half minute, and at the end, so a run that failed or was killed still counts.
Processes may share a ledger; each locks it while it writes.

- `--team` is the team under development. A run that serves several teams is
  entered once, as `shared`.
- `--machine` is a class, such as `desktop-20-threads`. This repo is public:
  no host names.
- `--parent RUN` names the run a retry or a reproduction repeats.
- **Runs made with other tools count too.** Enter them with `krobots-eval
  import`, one entry for each batch of the same build and load:

  ```sh
  cargo run --release -p krobots-eval -- import \
    --batch "claude hunter debugging 2026-12-28 a" \
    --author claude --team hunter --purpose development \
    --label "krobots-run while debugging" --machine desktop \
    --build unknown --processors 20 --workers 1 \
    --completed 12 --ticks 61000 --wall-ms 40000 --worker-ms unknown
  ```

  `--batch` is the batch's own name. Choose it once and keep it: the same
  name is refused twice, in one ledger or across several added together.
  Runs played again are a new batch. Say `unknown` for what was not measured;
  do not guess.
- **Never edit the ledger.** Put a mistake right by adding a correction to it:

  ```sh
  cargo run --release -p krobots-eval -- correct \
    --supersedes "import-claude hunter debugging 2026-12-28 a" \
    --by claude --reason "one batch was left out" --completed 13 --ticks 66000
  ```

  Give what changes; the rest stays as it was last entered. For a run that
  never happened, give `--never-happened` instead. `--supersedes` names the run,
  or the last correction made to it: correcting a correction is allowed, and the
  latest counts. A correction that names anything else is refused, and nothing
  is written. Wait until a run has stopped before correcting it;
  `totals` flags one that went on. `totals` counts
  only the last form of each run, and lists every form with its reason, plus
  the number of corrections by each author.
- **Held-out exposure cannot be corrected.** A run saw held-out seeds if its
  first line says so. An import has no seeds: it counts as exposed if its
  purpose is `held-out`, or if it repeats a run that was. If the run it repeats
  is not in the ledger, nobody can tell, and it is treated as exposed. Such a
  run cannot be removed, and only its machine, processors, workers and times
  can be corrected; its work is always what it last reported itself. `totals`
  lists them all, and judges corrections by all the ledgers it is given, in
  any order. Nor can a correction turn another run into a held-out one; import
  that work as itself.
- A line that `totals` cannot use is skipped, and the totals count and list
  what was skipped and why. A run found in two of the ledgers being added
  together is still an error, because its cost would count twice.
- Entering a batch again under another name is not detected. Not doing so is a
  matter of conduct.
- The segments that `cargo test` plays are not counted.

`krobots-eval totals` adds the ledger up by author, team and purpose, and by
machine. Commit the result as `docs/eval/totals.md` now and then:

```sh
cargo run --release -p krobots-eval -- totals --out docs/eval/totals.md
```

Give `--ledger` once for each machine's ledger to add several together.
`--out` takes a `.md` file and replaces only a file that `totals` made.
