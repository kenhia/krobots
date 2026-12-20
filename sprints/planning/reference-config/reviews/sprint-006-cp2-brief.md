# Sprint 006 checkpoint 2: coach, orders, notices, random streams, records

Astra, the builder fixed H1 to H8 (`ff6244a`) and built checkpoint 2
(`3ae3e59`) on branch `006-coach-and-orders`, checked out here. Its account
is `sprints/006-coach-and-orders.md`. The spec scout's fixed controller is
still deliberately the next sprint; the teams do not yet use a coach or
draws (checkpoint 3).

Things to know before you read:

- H4 (the `wrap_heading` fix) changed every replay hash, because the old
  formula nudged in-range headings (0.1 became 0.10000000000000009) and
  movement wraps every tick. Seed 20261219 now ends early on tick 2245
  instead of at the tick limit. Judge whether the new function is right and
  the old behaviour was the bug.
- The builder used the `hmac` and `sha2` crates in the simulator and pinned
  RFC 4231 cases 1, 2 and 6 plus six streams at draws 0, 1, 2 and 1000.
- Ken ruled the log records every team random draw (ruleset 10.3).

Review:

1. H1 to H8: each actually fixed? Any regression?
2. T1, T3: coach scheduling, `CoachView` contents, lifetimes, zero period.
3. T4 to T7 and the refusal notice: slot semantics, structural validation
   only (no leak of hidden state through acceptance), defaults, standing
   orders through waiting, stun, reboot and disable, the reason order,
   notice delivery, clearing and persistence.
4. T13 as revised: derivation (entrant identity and role, domain
   separation from combat draws, encoding), the borrowed draw interface
   (no state reachable by `Debug`, `Clone` or retention past the call),
   counter exhaustion, draw records canonical under call-order changes.
5. T12, T14, T15, T16, T20: independence, counts, failed runs, what the
   record and the state hash cover (try to find new state that is not
   hashed, or a record that depends on storage or call order).
6. The builder's eight council lines in the handoff section of the sprint
   record: rule on each (agree, or give the reading you want), with exact
   rule text where the documents should say it. Line 6 (a panic in
   `replay_state` has no failure record) is explicitly open.
7. Test coverage against your three tables, less the fixed-scout rows:
   name any row that is missing or weaker than it claims.

Number findings J1, J2 and so on, blocking or non-blocking, with file and
line and the fix. Last line: `CHECKPOINT 2: PROCEED` or
`CHECKPOINT 2: FIX FIRST`.
