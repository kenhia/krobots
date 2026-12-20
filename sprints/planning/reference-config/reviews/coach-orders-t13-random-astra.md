**Agree for V0.** Ken's question exposes a weakness in my original T13. I was treating randomness as a convenience a manager could implement independently. I overlooked that a manager cannot independently supply fresh entropy while obeying the isolation and replay rules.

Claude's opening-strategy argument changes my recommendation. A coach should be able to choose, on tick 0, between sending its artillery left or right with equal probability. An opponent who has studied its code may know the probabilities without knowing which choice it made this time.

We can have that and retain exact replay.

## The service I recommend

One private, simulator-supplied stream per coach and per team-written controller. The engine owns the state. The program receives temporary access to draw from its own stream during execution.

| Question | Ruling |
|---|---|
| Shared team stream? | No. It creates an execution-order dependency and a communication channel. |
| Team identity | The stable entrant identity, `TeamEntry::entrant`. |
| Controller identity | Its zero-based deployment roster position within that entrant. |
| Coach identity | A distinct role tag, separate from every controller. |
| When can it draw? | During ordinary coach and controller execution, starting with the first call. |
| Waiting or stunned? | No advancement. Only actual draws advance a stream. |
| Reboot? | Continue the existing stream. |
| New segment? | Fresh streams derived from that segment's inputs. |
| Spec scout? | No stream in the current specification. |
| Manager-written generator? | Still permitted under the deterministic private-state rules. |
| Compute charge? | None in the unmetered build. |
| Replay? | Engine-owned stream state enters the state hash. |

I would expose two operations initially:

- `next_u64()` returns a uniformly distributed 64-bit unsigned integer.
- `unit_f64()` returns a uniform value in `[0, 1)`, using the upper 53 bits of one `next_u64()` draw.

Both consume exactly one draw. That is enough to implement weighted decisions, randomized patrols and tactical variation without committing to a large distribution library.

A coach wanting coordinated randomness can draw once and communicate the resulting plan through its ordinary orders. That preserves the purpose of the coach.

## Identity, fairness and disclosure

The existing code already supplies the identity we need.

`segment.rs:287–298` defines `TeamEntry::entrant` specifically as an identity independent of roster, program, listing order and gate. `segment_seed()` at line 2543 sorts the gate–entrant assignments before deriving the segment seed.

Use that entrant identity.

- **Team array position** would break shuffle fairness.
- **Gate number** would survive array reversal, provided it really is the gate number rather than its array index. It would nevertheless couple a team's stream unnecessarily to its location.
- **Entrant identity** survives both and distinguishes two entries running identical programs.

The current headless runner happens to assign entrant 1 to gate 1 and entrant 2 to gate 2. Tests must include entrants whose numbers differ from their gates.

A genuine reassignment of teams to gates already changes the segment seed. That is intentional under §10.3. Consequently, even with entrant-based stream identities, exchanging gates changes the draws. Reversing the storage array containing the same gates must leave them unchanged.

### Does that disclose the gate?

A properly derived opaque stream does not encode a directly readable gate number. There is, however, a qualification worth making explicit.

The runner currently defaults to competition seed 1 and accepts a `u64` seed. Its derivation algorithm and Crossroads are public. A known or easily guessed competition seed cannot support a strong promise of unpredictability. This is true regardless of whether the generator is linear, counter-based or cryptographically keyed.

For V0, I accept the existing reproducible fixture seeds. For competition where unpredictability matters, the competition seed must be unpredictable before play and kept out of team-accessible material until play is complete.

The distinction matters for T10. The simulator can guarantee that it supplies no seed or gate identifier through the interface. It cannot guarantee that no manager can infer information from a deliberately public test fixture.

## Generator construction

I would require a **keyed, counter-based construction with independent stream keys**. Use an established implementation of HMAC-SHA-256, with a versioned encoding of its inputs. [RFC 4231 provides implementation test vectors](https://www.rfc-editor.org/rfc/rfc4231.html).

The existing `derive_seed()` uses the simulator's FNV-based hasher followed by a SplitMix64 mixer. It serves the existing replay and event derivation purposes. I would keep team-visible random output on a separate implementation designed for that interface.

The construction should have these properties:

1. Derive each private stream key from the segment's private seed material, a unique versioned team-randomness domain, the entrant identity, the program role and, for a controller, its roster position.
2. Generate each output from that private key and a monotonically increasing 64-bit draw counter starting at zero.
3. Specify a fixed byte encoding, byte order and output-word selection. Use distinct, unambiguous encodings for coach and controller identities.
4. Never wrap a counter. Exhaustion is a failed run.
5. Keep keys, counters and generator internals inaccessible to team code. The manager-facing interface has no seed, stream-selection, cloning, seeking or reset operation.

The important distinction is that a counter-based generator solves draw independence, while appropriate keyed derivation provides separation between the values exposed to different programs. A counter alone does not provide both.

For the pre-league build, the existing segment seed can serve as the private seed material, subject to the qualification above. I would require stronger, sufficiently large private seed material before claiming cryptographic unpredictability for league competition. There is no need to redesign combat randomness in this sprint.

## Exact document text

### Reference configuration §6 — replace T13

> **Randomness for team programs.** The simulator supplies one private deterministic random stream to each coach and each team-written unit controller. Programs may use their streams from their first execution, including tick 0. Use is optional.
>
> Each stream is derived independently from the segment's seed material, a distinct team-randomness domain, the team's stable entrant identity and the program's role. A controller's stream additionally uses its zero-based deployment roster position. A coach has its own role distinct from every controller. The stream identity is independent of storage order and execution order.
>
> A program may draw a uniform unsigned 64-bit integer or a value in `[0, 1)` obtained by taking the upper 53 bits of one such integer and dividing by `2^53`. Each operation consumes exactly one draw from that program's stream. No operation selects a team or another program's stream.
>
> Only draws advance a stream. The passage of ticks, waiting for deployment, stun and reboot do not advance or reset it. A rebooted controller continues its existing stream. Each segment begins with fresh streams.
>
> The simulator owns the streams and makes them available only during the corresponding program's ordinary execution. Their seeds, keys and internal state are inaccessible to team code. The streams are independent of the random draws used for combat, scatter and observation tie-breaking. The current XS spec scout controller uses no random stream.
>
> A program may also generate a deterministic sequence from its fixed parameters, permitted inputs, supplied random draws and private state. Any retained state of its own generator is declared for replay. It may not obtain randomness from the host, another program's private stream, execution order or any other external source.

### Ruleset §6.2 — amend T2

Add after the paragraph specifying controller and coach inputs:

> In addition to their observations, coaches and team-written controllers may draw from their own simulator-supplied random streams as specified in the reference configuration. A random draw is private to the program drawing it. It is not an observation, a friendly report or an entry in the team picture. A program may use a draw in any decision it is otherwise permitted to make.

### Ruleset §6.2 — clarify T10 and the earlier prohibition on random state

Keep Ken's accepted T10 wording. Add:

> Access to a private random stream supplies draw values only. It does not disclose a competition seed, segment seed, stream key, engine identity or the state of any simulator random generator. The prohibition on receiving random state does not prohibit the private draws specified above.

That also resolves the corresponding wording in ruleset §1 without weakening the segment-reset rule.

### Ruleset §10.3 — amend the existing random-outcome bullet

The current bullet describes stable event identities exclusively in terms of firing units and emitters. Generalize it.

> Simulator random outcomes are derived from the segment's seed material and stable identities appropriate to their purpose. Combat draws use the shot and draw identities specified in the reference configuration. A team program's draws use its private stream identity and successive draw numbers. Observation tie-breaking, combat outcomes and team programs use distinct randomness domains. No shared sequence of draws determines outcomes across programs or purposes.

### Ruleset §10.3 — add to T12

> Drawing from one program's stream cannot advance or alter any other program's stream or change the random value assigned to a given simulator event. The movement and firing portions of a controller's command use the same private stream, in that order. Program construction, replay-state inspection, result collection and rendering consume no team-program draws.

I prefer supplying access during execution over handing a program a generator it can retain at construction. The stream may be initialized at construction, but borrowing it during calls makes engine ownership and replay inspection considerably simpler.

### Ruleset §10.3 — add to T16

> Record the random-service version and the seed material required to reproduce the segment in the engine's replay record. Deterministic state comparison includes each program's stream identity and current draw position, and any additional generator state required to reproduce its next draw. Compare streams in stable entrant and program order. Team programs remain responsible for declaring any private state they retain from their draws.
>
> The random service uses a versioned keyed derivation with separate program identities and draw counters. Its construction, input encoding and conversion to returned values are fixed for a build and covered by reproducibility tests. Replay records containing seed material are outside the live team interface.

There is no need to record every individual draw. The derivation, seed material and counter reproduce them.

### `crates/krobots-teams/README.md` — amend the replay contract

Replace “No randomness of its own” with:

> Use the private random stream supplied by the simulator or deterministic computation from permitted inputs and declared private state. Never obtain randomness from the clock, operating system, environment, another program's private state or execution order. The simulator records its stream state. Declare any state your own program retains.

## Required tests

| Test | Required result |
|---|---|
| Known answers | Fixed seed material, entrant, role, roster position and counters produce pinned output words. The float conversion includes zero and excludes one. |
| Opening variation | A coach can make different tick-0 decisions across selected seeds with identical starting observations. Replaying each seed reproduces its decision. |
| Independent programs | A coach and two controllers on the same team receive distinct expected sequences. Two entrants running the identical program also receive distinct sequences. |
| Extra draws | One controller consumes 1,000 additional draws and returns identical commands. Every other program's draws and every corresponding combat and scatter draw remain unchanged. Its own stream position and the state hash change. |
| Call order | Reverse team execution and permute unit storage. Compare per-program sequences, orders, commands, score and final hash. Use entrant identities unrelated to gate numbers. |
| Gate storage | Reversing gate and obstacle arrays preserves all streams. Reassigning entrants to gates reproduces the independently expected new segment streams. |
| Waiting and stun | A controller's first draw is draw zero regardless of deployment tick. After stun and reboot its next draw continues the previous sequence. |
| Controller phases | Draws in `command` and `fire` consume consecutive positions in the same stream. |
| Replay inspection | Calling `state_hash`, collecting results or rendering repeatedly between ticks consumes no draws and changes no outcome. |
| Reset | A fresh segment with identical inputs reproduces every stream from its beginning, including after a previous segment consumed different numbers of draws. |
| Interface isolation | Team code cannot obtain stream keys, choose an entrant or another stream, reset a stream, or inspect engine generator state through `Debug` or other public methods. |
| Fixed scout | The current fixed scout receives no random service. Adding a scout cannot advance another program's stream. |

One testing distinction is important. The extra-draw test must expect a different complete state hash because one stream's position changed, even when every physical action and score remained identical. The shuffle test must still expect identical complete hashes.

This is a better V0 design than my original T13. It makes mixed strategies available to every manager without requiring generator expertise, preserves the coach's coordination role, and retains the replay and fairness properties the simulator already depends on.

AGREE