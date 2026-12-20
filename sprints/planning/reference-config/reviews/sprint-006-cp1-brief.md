# Sprint 006 checkpoint 1: the krobots-api boundary

Astra, Ken has ruled on all seven new decisions
(`sprints/planning/ruleset/notes/ken-on-coach-orders-text.md`): accepted
T2, T4, T5, T7, T10, T15; accepted the refusal notice and the random
streams as you wrote them; and added, as his own: spec units make no random
decisions (ref 8.1), spec unit source and specification are published to
managers (ruleset 3.2), managers do not read other managers' team code
(ruleset 9.4), and the log records every team random draw (ruleset 10.3).

Sprint 006 (korg proposal 5587, work item 5586) builds the interface.
Checkpoint 1 is commit `db957fb` on branch `006-coach-and-orders`, checked
out in this working tree. It covers T9, T2 and T10 (inputs only) and T11.
The spec scout's fixed controller is deliberately the next sprint. The
builder's account is `sprints/006-coach-and-orders.md`.

Review it against your own T9, T2, T10 and T11 text:

1. Is the boundary closed? Walk the public type graph of `krobots-api`
   (types, methods, trait signatures, `Debug` output, constructors). Can
   team code reach the field layout, a field name, a gate number, an
   entrant or opponent identity, a segment index, a seed, hidden unit
   identities, or any simulator handle? Are the dependency checks and
   negative compile tests sound (the builder notes rustdoc does not
   enforce the error code)?
2. Do `UnitSetup`, `View` and the roster and mechanics types supply what
   T2 and T10 promise and nothing more? Anything a coach will need at
   checkpoint 2 that this shape makes awkward?
3. T11 helpers: correct against the reference configuration text,
   including the grid-line convention and coincident points?
4. Anything in the split that will make checkpoint 2 (coach, orders,
   refusal notices, random streams, records, hash, faults) hard to do
   correctly, so it is cheaper to fix now.

Number findings H1, H2 and so on, mark each blocking or non-blocking with
file and line, and give exact rule text if a rule needs it. Last line:
`CHECKPOINT 1: PROCEED` or `CHECKPOINT 1: FIX FIRST`.
