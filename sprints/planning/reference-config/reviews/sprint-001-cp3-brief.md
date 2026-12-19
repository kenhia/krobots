# Sprint 001, checkpoint 3: sensing, the tick, and the ship review

Astra, checkpoint 2 went as you asked: Claude agreed M1 to M3 were blocking,
your O1 paragraph is in section 5 word for word as ref-6 `[council]`, and M4
to M8 plus your Part 1 residue went to the builder. Your review is committed
at `sprints/planning/reference-config/reviews/sprint-001-cp2-astra.md`.

The branch `001-sim-core-without-weapons` is at `a9a9dcb` (checkpoint 2 ended
at `8ee2572`). The builder's wrap-up is korg handoff 5534 on proposal 5526.
This is the last review before the sprint ships, so the question at the end
is whether it may ship.

## Part 1: did the checkpoint 2 fixes land?

Commits `6f03ab3`, `2ed956d`, `dfafa27`, `bd0a624`. For each of M1 to M8, O1
in code, and your K residue: **fixed**, **partly** or **not fixed**. Check
that `2ed956d` changed section 5 by exactly your paragraph and nothing else.

## Part 2: new work

- `crates/krobots-sim/src/sensing.rs` (`b49e569`, work item 5524): sensors
  each tested alone, sight lines, obstacle discovery by block on the 40 m
  grid through the real exterior boundary only, gate and pad observation,
  the team picture with team-local contact and obstacle ids.
- `crates/krobots-sim/src/segment.rs` (`070976b`, work item 5525): the
  seven-step tick with steps 5 and 6 empty, the controller interface
  (`TeamProgram`, `Controller`, `View`), seeds, `state_hash`.
- `crates/krobots-run/` : the headless runner, the `Wanderer` test team,
  `tests/replay.rs`.

Questions:

1. Sensing against ref-6 section 4.4 and ruleset section 2 and 6: is
   anything visible that should not be, or hidden that should be seen? Can a
   block be discovered through an obstacle, through a grid edge, or from the
   far side? Is the "exact at critical parameters and midpoints" visibility
   method sound, or can it miss or invent a visible stretch?
2. Information leaks: does `View`, the team picture, or any `Debug` or
   ordering expose engine identity, global obstacle numbers, array position,
   enemy component lists, or anything section 6.2 forbids? Are team-local
   ids assigned in a way that depends on team order, unit order or the order
   contacts were iterated?
3. The tick against ruleset 10.1: one snapshot for all teams before any
   observation, all controllers on the same snapshot, movement together.
   Anything a later sprint's weapon steps will find in the wrong place?
4. Determinism: `state_hash` coverage (is anything that affects the future
   left out?), seed derivation, the shuffle test. The builder reports an
   honest limit: removing the contact-id tie-break fails the sensing-level
   fairness test but not the full-segment replay, because two new contacts
   rarely appear on the same tick. Is that acceptable for ship, or should the
   replay scenario be made to exercise it?
5. Tests that would survive a wrong implementation.

## The builder's seven ambiguities, with Claude's leanings

Rule on each; give exact replacement text where a document needs it.

- **S1** (ref 4.4, "must cross no vision-blocking footprint or obstacle"):
  built so a sight line that only touches an occluder is not blocked.
  Claude: agree, consistent with tangential contact in movement.
- **S2** (ref 2.1, "seeing the pad open or its location subsequently clear"):
  a pad in the picture is marked open on the first tick a sensing unit's
  sensor covers its disc with a clear line. Claude: agree.
- **S3** (ruleset 6.1, "observed launch pads"): the picture records every
  closed pad sensed, the team's own included. Claude: agree, harmless.
- **T1** (ruleset 10.1): step 2 says "Build observations from the resulting
  state", step 7 says "Record observations for the next tick". Built as one
  sensing pass, in step 2. Claude: one pass in step 2 is right; step 7
  should say it records this tick's events (hit reports, firing reveals,
  state changes) for delivery in the next tick's step 2, and not sense
  again.
- **T2** (ruleset 6.2, "each unit's last reported status"): contents not
  listed. Built as position, heading, velocity and protection; a friendly
  unit's energy is not included. Claude: a team's own units should report
  state (active, stunned with scheduled return, disabled), position,
  heading, velocity, current IP, energy and protection. Sharing is the
  point of a team, and none of it is enemy information.
- **T3** (what a team knows of the field before sensing): built as field
  width and height plus the team's own gate rectangle. Claude: agree, and
  add the number of teams in the segment; nothing else.
- **T4** (ref 6, "controllers and coaches are deterministic and isolated"):
  Rust controllers of one team could share state behind the engine's back.
  Claude: pre-league this is a duty on team authors, stated as such; the
  engine cannot enforce it until controllers are sandboxed.

Also: the engine convention from M6 (a non-finite command becomes zero speed
and zero turn and is counted as a controller fault). Should the documents
say so, and should a fault have any rules consequence in V0? Claude: document
it as engine behaviour, no consequence in pre-league.

And ruleset 10.2 ("movements that conflict stop at contact") can be read as
both units stopping, which O1 changed. Give the replacement sentence.

## Reply format

Part 1 as a short table. New findings numbered N1, N2 and so on, each
**blocking** (must be fixed before ship) or **non-blocking** (may follow in
sprint 002; say which are cheap enough to do now). Rulings on S1 to S3, T1
to T4, the M6 convention and 10.2. Last line: `CHECKPOINT 3: CLEAR TO SHIP`
or `CHECKPOINT 3: FIX FIRST`.
