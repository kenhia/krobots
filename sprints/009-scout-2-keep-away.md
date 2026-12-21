# 009 — scout-2: keep-away ignores extra-small contacts (ref-12)

korg proposal 5616, work item 5615. Branch
`009-scout-2-keep-away-ignores-xs`. Overseen sprint: Opus implements as a
background subagent, unattended, with one checkpoint (the wrap-up
handoff); Astra reviews it read-only and the ship waits for the
overseer's clearance.

## Goal

Ken's proposal of 2026-12-20, concurred by Claude and Astra
(`planning/ruleset/notes/ken-on-sprint-007-008-council-text.md`, on
clarification 4; Astra's text and acceptance table in
`planning/ruleset/reviews/ken-1220b-astra.md`, section B): with keep-away
on, the XS spec scout no longer backs away from extra-small contacts.
Keep-away from an unarmed unit protects nothing, and it let a team herd an
opponent's scouts with a scout of its own. Every non-XS active contact is
still a threat (the scout cannot see emitters); a stunned XS contact is
still a blocker.

Released as `scout-2` with ref-12; the ruleset stays draft v12. One
predicate, eight acceptance cases, re-chosen replay seeds, the benchmark
re-run.

**Not in this sprint:** any other scout behaviour, the pre-season text,
the two council teams and the evaluation harness.

## Premise check (start of sprint)

- 5615: premise holds. `world::threats` (`crates/krobots-scout/src/world.rs`)
  kept every contact whose latest observation was active and younger than
  `AGE`, whatever its size class; escape selection (`lib.rs`, the mode)
  and planning (`World::threats`, the heat map and its cache key) both
  read that one function, as Astra said. The versions were `scout-1` and
  `ref-11`.

## Log

### The documents

- **Frozen first:** `planning/scout-controller/drafts/scout-controller-scout-1.md`
  (the released `scout-1` text, draft 4 with its [agreed] clarifications)
  and `planning/reference-config/drafts/reference-config-v11.md`, both
  byte-for-byte copies.
- **Scout specification → `scout-2`, draft 1.** New header (what changed,
  why, whose proposal). §4 *Threats* and §10's first and keep-away bullets
  are Astra's text verbatim, marked `scout-2` [Ken] (his proposal of
  2026-12-20, concurred by Claude and Astra; confirmed as released
  behaviour the same day). See the review round for how the marker
  settled. §12 gains Astra's eight-case table under a lead-in
  naming the source. Mentions of `scout-1` as the current version (§1
  item 6, §2) now name `scout-2`; the "sits under ... ref-11" sentence now
  says ref-12.
- **Reference configuration → ref-12.** New status header, the version
  line, §8.1's enabled *Fixed behaviour* bullet and T18's enabled
  paragraph replaced with Astra's text (marked "ref-12 [Ken]"), including
  the sentence that the exclusion is reviewed before another XS design is
  admitted or custom XS designs are permitted. The disabled paragraph is
  unchanged. A §14 entry records the change.
- **Ruleset** stays draft v12; only the header sentence naming what the
  simulator implements changed (ref-12, `scout-2`).
- **Published copy** `crates/krobots-scout/SPECIFICATION.md`: the new
  body word for word, with a publication header naming `scout-2` and the
  one rule that differs from `scout-1`. The drift test holds it.
- Roadmap, CLAUDE.md, the teams README, Hunter's and Wanderer's READMEs,
  the scout crate's README and description, the justfile's benchmark
  comment, and the API's `ScoutOrder` documentation follow.

### The code

One predicate, in `world::threats`
(`crates/krobots-scout/src/world.rs`): `&& c.size != SizeClass::XS`.
Escape selection (the mode, in `lib.rs`) and planning (`World::threats`,
the heat map and its cache key) both read that function, so neither
changes. The stunned-contact blockers in `World::new` are untouched: a
stunned XS still blocks with the scout's catalogue radius for the
ordinary reboot time. No new state, order format, random draw or cache
key.

Versions: `krobots_scout::VERSION` `scout-2`, `CONFIG_VERSION` `ref-12`,
`RULES_VERSION` `draft-12` unchanged; the version, records-header,
report-line and league-failure attribution tests follow.

### The eight acceptance cases, and what each catches

In `crates/krobots-sim/src/segment/scout_cases.rs`, on the existing bench
(every call runs the cached controller and the uncached reference side by
side). The bench gained `watched_xs`, enemy scouts observed active afresh
on every call. Each was checked by mutation (the runs are in the git-ignored `.scratch/`):
the mutation was applied, the scout cases run, and the source restored.

| Case | Test | Wrong implementation it catches (mutation that fails it) |
| --- | --- | --- |
| Active XS 100 m away | `an_active_xs_100_m_away_changes_nothing` | XS counted as a threat (`scout-1`'s predicate) |
| Active S at the same position; protected S and protected XS (and M and L, protected or not, from the review) | `an_s_at_the_same_position_drives_the_scout_off_and_a_protected_xs_does_not` | `scout-1`'s predicate; no threats at all; protected contacts dropped; only unprotected XS excluded; only S contacts kept |
| XS alongside an S threat | `an_xs_alongside_an_s_threat_leaves_the_escape_node` | `scout-1`'s predicate (the escape node moves); no threats at all |
| Herding | `an_enemy_scout_cannot_herd_the_scout` | `scout-1`'s predicate (the follower herds it) |
| Stunned XS | `a_stunned_xs_still_blocks_and_an_active_one_neither_blocks_nor_threatens` | `scout-1`'s predicate (active XS escapes); XS dropped from blockers too; a chassis radius for XS |
| All-hot component | `xs_contacts_do_not_move_the_all_hot_target` | `scout-1`'s predicate; no threats at all |
| Yield | `an_enemy_scout_does_not_cancel_a_yield_and_a_threat_does` | `scout-1`'s predicate (the XS cancels the yield); no threats at all (the S no longer does) |
| Cached and uncached | `cached_and_uncached_agree_through_xs_contacts_coming_and_going` | a layer cache keyed on blocker words that leave stunned XS contacts out (the cache holds a stale layer when the stunned XS appears); also `scout-1`'s predicate |

Mutation results (the 34 scout cases each time):

| Mutation | Failing tests |
| --- | --- |
| `scout-1` predicate (XS exclusion removed) | 8: all eight new cases |
| no threats at all | 13: four new (S, XS alongside S, all-hot, yield) and nine existing keep-away cases |
| protected contacts dropped | 2: the S/protected case, the existing stunned-enemy case |
| only unprotected XS excluded | 1: the S/protected case |
| stunned XS not a blocker | 2: the stunned XS case, the existing stunned-enemy case |
| XS blocker with the S chassis radius | 2: the same two |
| stunned XS left out of the layer cache key | 1: the cached and uncached case |
| only S contacts are threats (review round, A1) | 1: the S/protected case, once M and L were added (before, none) |

The first version of the cached-and-uncached case survived the cache-key
mutation: by the time the stunned XS appeared the scout had rounded the
wall onto a direct route, where no cache is used. It now holds on a grid
route (an unreachable destination inside rectangle 1) throughout, and the
mutation fails it.

### Replay fixtures

No hash is pinned in the replay tests (they compare runs with each other),
so nothing was re-pinned. Three fixtures lost a behavioural property and
got a new seed; every behavioural assertion is kept.

- **The early-ending scored fixture (seed 12 → 109).** Under `scout-2`
  seed 12 still ends with Scout net reduced to scouts, but its firing
  closes on the last tick (3818): no lobs are in flight after the
  elimination, so "lobs were in flight" could no longer hold. Of seeds 1 to
  160, those ending with lobs in flight after the elimination are 63, 88,
  108, 109, 110, 116, 119 and 140; 63, 108, 110 and 140 leave the loser no
  units in play. Seed 109: Scout net loses its last weapon on tick 3725
  with five scouts in play (value 75), and the segment ends after 3755.
  The pinned elimination values moved from `(2, 3784, 6, 120)` to
  `(2, 3725, 5, 75)`.
- **The exact-fraction credit test (seed 12 → 109).** Seed 12's survivor
  credits became whole (808 and 106), which no longer distinguishes a
  fraction from an integer. Seed 109's are 1775/2 and 53/2.
- **The configured-tick-limit fixture (seed 19 → 2).** Seed 19 now ends
  after tick 3805, before the 5500 and 6000 broadcast schedules differ
  (5500 broadcasts at 4125 and 4225, 6000 at 4200), so the broadcast
  counts were equal. Seed 2 ends after tick 4303 under both limits, with
  different broadcast counts.
- **The tick-limit fixture (seed 1)** still plays to 6000.

### Benchmark

`just bench-scouts`, release build on cleo, beside sprint 007's:

| Run | Ticks | Wall | Mean | Median | p99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `scout-1` (sprint 007), cached | 6000 | 56.3 s | 302 µs | 29 µs | 1.33 ms | 5.4 ms |
| `scout-2`, cached | 6000 | 7.97 s | 33.7 µs | 12.0 µs | 0.53 ms | 5.9 ms |
| `scout-2`, cached | 1000 | 2.65 s | 77.3 µs | 12.0 µs | 1.45 ms | 3.4 ms |
| `scout-2`, uncached | 1000 | 32.4 s | 1074 µs | 1396 µs | 2.55 ms | 4.7 ms |

Seven times faster, and not because the controller got cheaper. The
benchmark is three Scout net teams; the only moving enemies are the thirty
scouts, which are no longer threats, while the Minimum armed units hold
still. The heat map now rarely changes, so most searches are reused. The
benchmark no longer measures keep-away against moving threats (see
decide-with-council below).

### Decide-with-council (all four settled in the review round, below)

- **The benchmark's threats.** §12's benchmark ("ten scouts a team") now
  exercises keep-away only against stationary units. Whether it should
  gain moving non-XS threats (for example ordering the Minimum armed
  units about) is the council's call; nothing in this sprint changes it.
- **A dropped sentence in ref-12 §8.1.** Astra's replacement bullet omits
  the old bullet's last sentence, "160 m is outside B1 range and inside
  its own 200 m sensor." It was explanatory, not a rule; the replacement
  is verbatim, so it is gone. Restore it as a note if the council wants
  it.
- **Section citations left at ref-11 and `scout-1`.** In the `scout-2`
  body, citations such as "(ref-11 §8.1)" for order-refusal notices and
  "at ref-11 values" in §7 cite passages ref-12 did not change, and were
  left; only the "sits under" sentence names ref-12. In code comments,
  `scout-1 §4.1` (the clearance helper, unchanged) and the `ref-11 §…`
  citations are likewise left.
- **The `[Ken]` marker.** Astra's review ended "Needs Ken: confirmation
  that this proposal should become the released behaviour"; the proposal
  directs the passages to be marked `[Ken]` (his proposal, concurred by
  Claude and Astra), and they are. §10's bullets carry no marker in
  Astra's text and have none here; the header says which sections
  changed.

### Repaired in passing

- `crates/krobots-scout/src/lib.rs`'s crate documentation still said the
  specification was the council's draft "until sprint 007 publishes the
  manager-facing copy"; it now points at the published copy. (Text only;
  `just check` green with it.)
- The crate documentation of `krobots-api` named draft v11 and ref-10,
  and `krobots-sim`'s ref-11, as the documents they follow; both now say
  draft v12 and ref-12. (Text only; `just check` green with it.)
- Astra's note that `SPECIFICATION.md`'s header still called the sprint
  007 clarifications `[council]` was already fixed on `main` before this
  sprint (commit `5712892`); nothing to do.

### Gate

`just check` green: 536 tests passed (528 at the end of sprint 008, plus
the eight cases), one ignored (the benchmark).

### The overseer's ruling on the pre-season text (folded in)

The overseer posted Ken's ruling on the proposal (korg comment 5822,
2026-12-20): he said "Accept additions" to the pre-season text. The
ruleset §8 **Pre-season** marker now reads `v12 [agreed]` (his proposal
with Claude's and Astra's additions, accepted the same day), and his words
are appended to `planning/ruleset/notes/ken-on-sprint-007-008-council-text.md`
under "On clarification 3". The "Not yet written" sentence about a
regular-season league failure is unchanged. This is outside the sprint's
own scope (the brief put the pre-season text out of scope); it is a
separate commit so it can be dropped on its own.

### Review round (Astra and the overseer: clear with fixes)

Astra's review and its brief are kept at
`planning/scout-controller/reviews/s009-astra.md` and `s009-brief.md`.

- **A1, test gap.** A predicate keeping only S contacts passed all eight
  cases. The S/protected case now also runs M and L, protected and not;
  the `size == S` mutation fails it (and nothing else).
- **A2, benchmark.** The Scout net benchmark is kept as the baseline, and a
  second run with moving threats added: same seeds, scout orders and
  timing. Per team, Minimum armed units at roster positions 10 to 15 patrol
  (`Patrol` in `scout_tests.rs`); 16 to 22 hold. Patrol `i` crosses between
  the quarter lines of the field (x at 1/8 and 7/8 of the width, or y at
  1/8 and 7/8 of the height), horizontally for even `i` and vertically for
  odd, on lines staggered at a quarter, half and three-quarters of the
  other dimension; the starting end alternates with the patrol and the
  gate. It reverses on arrival (within 10 m) and, after 100 ticks without
  getting 1 m closer, moves to a line 60 m on. No firing, no draws (both
  asserted). Each run counts, per team, the keep-away-enabled scout calls
  whose picture holds a non-XS active enemy with a non-zero velocity
  observed on that tick, and the moving-threat runs require it positive
  for every team. The specification's §12 says only "a benchmark with ten
  scouts a team before any finer grid is considered", which states no
  workload, so it is unchanged.
- **Ruling 2.** The explanatory sentence is restored beneath ref-12 §8.1's
  enabled bullet, in Astra's precise form, as "Note, ref-12 [council]".
- **Ruling 3.** Citations of unchanged passages are left.
- **Ruling 4, marker.** Astra held that `[Ken]` overstated the record:
  Ken had proposed the change and invited pushback, not confirmed its
  release. The passages were changed to `[council]`; the overseer then
  asked Ken, "Do you confirm keep-away ignoring enemy scouts as the
  released scout-2 behaviour?", and he answered "Confirm scout-2"
  (2026-12-20, recorded in
  `planning/ruleset/notes/ken-on-sprint-007-008-council-text.md`). Every
  `scout-2` and ref-12 passage is therefore `[Ken]` (his proposal of
  2026-12-20, concurred by Claude and Astra; confirmed as released
  behaviour the same day): the council text, the published copy, the
  reference configuration and the code comments. The restored §8.1 note
  stays `ref-12 [council]` (Astra's wording, not ruled on by Ken).
- **CLAUDE.md.** The "one clone" gotcha was no longer true (a temporary
  second clone exists for Ken's December trip) and is replaced; a new
  gotcha says results differ between Windows and Linux until sprint 010
  (korg work item 5617).

Benchmark, release build on cleo, beside sprint 007's:

| Run | Ticks | Wall | Mean | Median | p99 | Max | Keep-away calls with a fresh moving non-XS enemy, by team |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `scout-1` (sprint 007), cached | 6000 | 56.3 s | 302 µs | 29 µs | 1.33 ms | 5.4 ms | — |
| baseline, cached | 6000 | 7.96 s | 33.5 µs | 12.3 µs | 0.50 ms | 3.3 ms | 0, 0, 0 |
| baseline, cached | 1000 | 2.68 s | 77.8 µs | 12.4 µs | 1.45 ms | 2.9 ms | 0, 0, 0 |
| baseline, uncached | 1000 | 33.1 s | 1096 µs | 1387 µs | 2.85 ms | 6.7 ms | 0, 0, 0 |
| moving threats, cached | 6000 | 28.9 s | 146.7 µs | 18.9 µs | 1.04 ms | 6.3 ms | 23520, 20425, 17410 |
| moving threats, cached | 1000 | 5.05 s | 154.9 µs | 15.3 µs | 1.55 ms | 3.1 ms | 3015, 3365, 3200 |
| moving threats, uncached | 1000 | 35.1 s | 1162 µs | 1593 µs | 2.60 ms | 8.0 ms | 3015, 3365, 3200 |

With moving threats the cached mean is about half of sprint 007's (147
against 302 µs): enemy scouts no longer count, and six moving units a
team are fewer threats than thirty roaming scouts were. The caches still
buy about seven times over the uncached reference.

## Follow-ups

- **Platform dependence (korg work item 5617, sprint 010).** Results
  currently differ between Windows and Linux for the same build and seed.
  The seeds re-chosen here (109 for the scored early ending and the
  exact-fraction credits, 2 for the configured tick limit) were chosen on
  Windows and may not hold on Linux; recheck them once 5617 is fixed.
