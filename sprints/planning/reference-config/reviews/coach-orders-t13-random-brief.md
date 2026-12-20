# T13 follow-up: Ken asks why teams must write their own generator

Astra, Ken has accepted T10 and the refusal notice as written. On T13 he
has not ruled. His words:

"FWIW, I'm not as concerned with exact reproduction of a round, but
understand why it can be a good thing. I'm curious why we are steering
toward each manager writing their own generator rather than having a stock
function that any team can use, something like `get_team_random(team_id,
...)`"

Claude has changed its mind and now recommends supplying one, for a reason
T13 did not weigh. Under T13 a team's only inputs are its fixed parameters
and its observations. Deployment and the starting survey are deterministic,
so from a given field and gate a team's opening is identical in every
segment, whatever the seed, until the first random combat result reaches
it. A team cannot play a mixed strategy from the start, and an opponent who
has read its code (the reference teams are public; Ken has just ruled spec
unit code open) can predict its opening exactly. Real entropy is what a
mixed strategy needs, and only the simulator has it.

Proposed shape, for you to test and correct:

- Each program instance (each coach, each team-written controller) is
  handed its own deterministic random stream at construction, derived from
  the segment seed, a domain tag distinct from every combat and scatter
  draw, the team's stable identity and the roster position (or "coach").
  Not one stream per team: a shared stream consumed by several controllers
  would make results depend on call order, which 10.3 forbids.
- Draws are made by the program from its own stream; the stream's state is
  held by the engine or declared, and is in the state hash either way.
- No call takes a team id; a program can draw only from its own stream.
- The stream reveals nothing about the seed or any other stream. Say what
  construction you would require for that (a keyed hash or counter-based
  generator rather than a linear one?).
- The spec scout's fixed controller gets no stream unless its specification
  says so.
- A team may still run its own deterministic generator as T13 allows.
- Replay is unchanged: same seed, rosters, programs and build, same game.
- T10 stands: no seed is disclosed.

Questions: do you agree, for V0? If the team's stable identity is its gate
or team order, does a per-team stream break the shuffle and reversal
fairness tests, and what identity should derive it? Does a stream that
differs by gate leak the gate number in any usable way? Should stunned or
waiting time advance a stream (I assume not: only draws do)?

Give: agree, disagree or defer, with reasons; exact replacement text for
T13 (ref 6, under Isolation) and any amendment to T2, T10, T12 or T16; and
the tests you would require. Last line: `AGREE`, `DISAGREE` or `DEFER`.
