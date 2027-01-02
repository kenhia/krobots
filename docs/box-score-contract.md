# Segment box score · council interface decision

1 January 2027 · Work item 5574 · Decision for implementation

Ken chose a separate JSON Lines export and the two-roster display.
The chair accepts the proposed split after independent Fable review.
The producer is future work. The viewer prototype can stay in place
until the library lands.

## Ownership

- **Runner session** owns `krobots_run::box_score`, an owned, exact
  `BoxScore`, the live collector, the JSONL writer and reader, and
  the two CLI entry points. Use read-only simulator accessors. Keep the
  simulator, API, teams, hash and private `--records` stream unchanged.
- **Viewer session** presents the same typed data from a live segment
  or a saved file. It owns colours, layout, rounding, highlights, unit
  numbers and recap prose. No temporary file during live play. Keep
  presentation code in the shell when replacing its prototype timeline.
- This is an internal record. The decision gives managers no new
  scouting access. Keep private draws and orders out of the export.

## Rust boundary

Proposed signatures in the new runner module, with a module-local
`Error`. The caller owns the segment, its stepping and playback speed.

```rust
impl Collector {
    pub fn new(m: &Match, s: &Segment) -> Result<Self, Error>;
    pub fn observe(&mut self, s: &Segment) -> Result<(), Error>;
    pub fn finish(self, s: &Segment) -> Result<BoxScore, Error>;
}
impl BoxScore {
    pub fn write_jsonl(&self, out: impl std::io::Write) -> Result<(), Error>;
    pub fn read_jsonl(input: impl std::io::BufRead) -> Result<Self, Error>;
}
```

Start at tick zero with the match identity, entrant-to-gate mapping
and derived seed. Use a fresh collector for restarts and swapped
assignments. Validate identity and contiguous observation. Call
`observe` immediately after each successful step, including the last,
even for many steps in a frame. No calls while paused. Refuse skipped
or repeated ticks. When `last_score_change == Some(s.tick() - 1)`,
capture each participating gate's exact `net_of_combat()` in entrant
order. Finish only on a completed, nonfailed segment. Preserve official,
diagnostic and unscored labels. Retain exact values with equality on
the owned type so parsed and live cards compare directly.

Contributions belong to the final record. An earlier hit may receive
more credit later. In the reviewed fixture, tick 310 shows a gain of
15, while that hit eventually earns 45/2. Reconstructing payment time
from final hits would put 7.5 points on the chart early. Survivor
bonuses stay outside the combat timeline.

## Wire and CLI

Use `--box-score FILE` for a single segment or `round --assignment`.
Reject the option on a whole round. Reject destinations that alias
the private log before writing either. Complete and validate the card
before publishing via a sibling temporary file and rename. A failed
simulation or write must never publish a partial scorecard.

One UTF-8 JSON object per line tagged by `record`. Use schema
`krobots-box-score-1` and scope `internal`. The viewer study's draft
schema is illustrative. Reject unsupported schemas, missing required
records, broken joins and inconsistent totals. Encode reduced rationals
as strings with the sign on the numerator, omitting denominator one.
Use the existing records conventions for seeds, identities and hashes.
Absent ticks are null.

1. `header`, `segment` carry build, rules, config, controller, maths
   and random service versions, status, field, competition and derived
   seeds, final hash, tick count, first contact, last combat change,
   first elimination and unpaid credit.
2. For each entrant by numeric ID, write `team` then all `unit` records
   by roster slot, including waiting units. Carry assignment, program
   version, roster, credit by weapon and kind, gross, both deductions,
   combat, bonus, final, contact and elimination, tags and hits taken.
   Units include design, armed flag, state, first direct sighting and
   disable ticks, requests, refusals by reason, weapon outcomes, hits
   given and received including friendly hits, effective integrity
   removed, gross and deductions. Join by gate and zero-based slot.
3. Order events by tick, then `shot`, `hit`, `foul`, `stun`,
   `score_change`, then stable source and target keys. Use launch tick
   for shots, impact for hits and start for stuns. Record outcome, lob
   landing and contact at aim, target, validity, contribution shares,
   foul amount, stun resolution and change snapshots as applicable.
   A segment-local shot key uses gate, slot, emitter, launch tick and
   weapon. The simulator rejects duplicate requests for an emitter
   on a tick. Check uniqueness. A shot may have zero or many hits.
   Invalid hits have null contribution.
4. End with the existing `elimination`, `ending` and `team_end` lines
   from `krobots_run::records::result_lines` in their existing order.

## Acceptance

Check live versus parsed equality on Crossroads 1119, Longwatch at 1
and Switchback at 2 with IDs 1 and 2. The reviewed viewer sample has
938 ticks, hash `0x0883b4c55988bf12`, 20 units, 118 shots, 46 hits
(41 valid), 35 changes, team totals 1988 and 1746/5. Longwatch slot 8
earns 2443/8 from six tags on eight lobs. Check the tick 310 distinction.

Gate swaps, three entrants, tied scores, multi-target lobs, waiting
units, fouls, last-tick changes, failure paths and a truncated stream
need tests. Reconcile units to gross and combat plus bonus to final.
Require export on/off parity for hashes and the private record bytes
in the test suite.
