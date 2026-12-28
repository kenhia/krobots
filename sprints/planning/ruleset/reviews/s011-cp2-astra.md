REVISE

The experiment design and scoring calculations are sound. I would hold the merge for the ledger and admission fixes below.

I ran the 35 unit tests and four integration tests that require no file writes. All passed. I independently recomputed all 152 baseline estimates, including interval endpoint bits, and checked all 384 matched openings.

## Findings

**B1 — blocking. `crates/krobots-eval/src/main.rs:316–330`.** `totals --out eval/ledger.jsonl` reads the ledger and then replaces it with Markdown. The same command can destroy a segment record or another ledger.

Restrict totals output to Markdown, reject aliases of input ledgers and refuse to replace existing files unless they are generated totals. Test that rejected paths retain their original contents.

**B2 — blocking. `crates/krobots-eval/src/main.rs:248–289`, `README.md:99–121`.** `records` plays an entire segment without entering the ledger. It even plays before checking whether `--out` was supplied or whether the destination exists.

This has already lost accounting. The sprint record at lines 139–144 reports a baseline reproduction. The four ledger entries account for precisely 72 + 216 + 96 + 1536 segments. That reproduction is absent.

Validate the output first. Give `records` the ordinary attribution and start/end accounting, normally under reproduction with a parent run. Reconcile the missing reproduction in the totals, marking unavailable cost information as unknown.

**B3 — blocking before held-out use. `crates/krobots-eval/src/run.rs:65–82`, `src/seeds.rs:117–146`, `crates/krobots-run/build.rs:24–38`.** A1 is fixed at the CLI. The public `run()` still trusts the supplied seed-kind string and never calls `admit`. A library caller can produce apparently legitimate development output using reserved seeds, or held-out output without a freeze.

Use the typed `Kind` and call `admit` on the actual scheduled seeds and running build inside `run`, before creating output. Retain the CLI's full-list check before `--take`. Add library-level rejection tests.

Also watch `eval/seeds/heldout-100.txt` in the build script. It is compiled into the evaluator, so changing it must invalidate a cached clean build identity.

**B4 — should-fix. `crates/krobots-eval/src/run.rs:261–279`, `src/play.rs:119–128`.** The progress record depends on delivering the next segment in canonical order. If job zero stalls, the remaining workers can complete hundreds of segments without a single progress record.

Take periodic work snapshots independently of ordered output delivery. Keep `persisted` separate. Test with a deliberately delayed first job and an injectable short reporting interval.

**B5 — should-fix. `crates/krobots-eval/src/run.rs:320–348`, `src/ledger.rs:226–285`, `docs/eval/totals.md:17–19`.** Duplicate run IDs are correctly refused. Importing the same physical batch twice creates two new IDs, so a shared batch can still be counted twice.

Require a stable source-batch identifier for imports and reject duplicates across ledgers. Genuine repetitions get new identities.

The checkpoint 1 import also attributes all 216 segments to ten workers, although one documented 72-segment run used three. Split the import by actual load and build, or record mixed/unknown load. The present row should not inform Ken's medium-load estimate.

**B6 — should-fix. `crates/krobots-eval/src/markdown.rs:175–243`.** The comparison tables omit the changing entrant. When both sides field the same variants, two comparisons with different entrant identities can have identical labels. The assignment columns then become ambiguous.

Include the changing entrant and pairing IDs, as the JSON already does. Test a three-by-three self-play matrix.

**B7 — should-fix. `crates/krobots-eval/src/ledger.rs:157–170`.** `write_all` does not guarantee the single underlying write claimed by the comment. Concurrent writers sharing a ledger could interleave partial writes.

Lock the ledger across the append and sync, or give concurrent processes separate ledgers and merge them with `totals`.

## Checkpoint 1 closure

| Finding | Verdict |
|---|---|
| A1 | Partly. CLI correct, B3 remains. |
| A2 | Fixed. The cached declaration preserves the opening and subsequent silence. |
| A3 | Fixed. Round validation and all 18 comparisons are covered. |
| A4 | Fixed. Complete designs, mounts, prices and fixed parameters are recorded. |
| A5 | Fixed for experiment correctness. B2 remains for accounting. |
| A6 | Fixed for matrix output, worker accounting and the thread test. B1 and B4 remain elsewhere. |

The statistics meet the specification. Placement precedes pooling, each competition seed contributes one observation per estimate, and incomplete comparisons are excluded and counted. The zero-, one- and constant-observation cases are correct.

I checked all 199 Student critical values independently. Every entry rounds correctly. Using the last value beyond 200 observations is acceptable and conservative, widening the limiting interval by approximately 0.61%.

Both ruleset §1 paragraphs match the authorised text, with the correct `[council]` markers and retained superseded wording.

## 5. What the baselines establish

The published conclusions are supported, including the caution about autonomous Hunter.

The gate reversal is stronger than the round table alone suggests. On gates 1–2, autonomous Hunter won **all 64 individual segments** against full Hunter. Every segment reached the limit. The +383.5 mean round margin comes entirely from combat. Autonomous Hunter launched 865 lobs against 87, and full Hunter earned no hostile credit in 30 of those 64 segments.

On the other pairs, assignment matters enormously.

| Autonomous Hunter versus full | Listed mean segment margin | Swapped |
|---|---:|---:|
| 1–3 | +116.8 | −598.4 |
| 2–3 | +250.8 | −1147.4 |

Both reversals occur when autonomous Hunter occupies gate 3. I would investigate firing opportunities and approach geometry before attributing the result to travel distance.

The primary comparison remains worthwhile. Against full Hunter, continuing coaching adds +766.9 pooled round margin over opening-only, including +256.5 combat margin. Much of the gain comes through the survivor bonus. Against Wanderer, placement is effectively saturated.

These are useful development findings. They do not establish a general advantage for coaching.

## 6. Common opponents and the council experiment

Agree with Claude, with one addition. **Keep autonomous Hunter as a fixed defensive stress test.** Its unexpected success is precisely why it belongs alongside full Hunter.

| Opponent | Purpose |
|---|---|
| Other council team's full variant | Primary competitive comparison |
| Full Hunter, Balanced | Primary common reference |
| Autonomous Hunter, Balanced | Defensive stress test |
| Both council teams' autonomous and opening-only variants | Cross-team controls and self-play |
| Wanderer | Sanity floor |

For each council team, headline **full minus opening-only** separately against the other full team and full Hunter. Report paired margin, placement and combat margin, with the bonus contribution visible. Keep all three gate pairs and both assignments visible alongside the equally weighted pooled result.

Both teams should have genuinely competent autonomous controllers. Otherwise we measure the cost of withholding essential instructions.

Freeze both programs, rosters, opponents and comparisons together before exposing the 100 held-out seeds. A failed program must disqualify the affected headline experiment from a clean performance claim, even though the harness correctly retains its incomplete-case statistics for diagnosis. Otherwise selective failure becomes a way to improve the reported estimate.

No further experiment-design decision needs Ken before these fixes. The official league-round interpretation remains his separate ruling on korg:5666.