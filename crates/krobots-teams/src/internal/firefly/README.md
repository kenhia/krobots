# Firefly

A swarm that can finish a fight from outside it. Codex built the team
with a finishing mortar suggested independently by Claude Fable.
Use `firefly@Firefly` for version 2. The reference roster named
`Swarm` is a different lineup.

## Watch the handoff

```sh
just watch-firefly
```

This opens seed 1101 against Longwatch on gates 1–2, paused.
Press Space. Watch for the two last arrivals peeling away from the
pack. Later, look for the single mortar. At tick 752 a Longwatch unit
is stunned. Firefly launches at 844 and finishes it at 884. Press G
to see what happens when the teams swap gates.

## The lineup

| Deployment positions, from zero | Unit | Number | Credits |
| --- | --- | ---: | ---: |
| 0–6 | Fixed XS scout | 7 | 210 |
| 7 | Light mortar | 1 | 108 |
| 8–17 | Minimum armed | 10 | 530 |
| 18–19 | Firefly runner, small with D2, P1, B1 and front S1 | 2 | 150 |
| | Total | 20 | 998 |

The ten cheap shooters see just 40 m themselves. Their beams reach
150 m. The seven scouts spread out to find targets beyond that
proximity range. The runners carry sensors of their own so losing
scouts needn't leave the whole pack blind.

## What to watch for

- **The coach** uses the centre of the active beam group to pick a
  recent contact. It sends the pack down separate lanes and brings
  the scouts round the edges, with keep-away enabled. Until contact
  or tick 360 the runners get reserve positions. On contact they get
  destinations on opposite sides of the target. These are orders.
  Local steering and closer threats can change what actually happens.
- **The pilots** close on their own nearby contacts, then cross the
  line of sight in opposite directions. A distant firing flash could
  be a lob. The beam units weave for 40 ticks after it, staggering
  their turns by roster position. They check for teammates along the
  shot and prefer a vulnerable stunned unit, then the coach's choice.
- **The mortar** follows behind. It tries to land a shot after a
  target's estimated stun grace ends, otherwise leading a moving
  target with a preference for slow ones. A gap in observations
  restarts the estimate. It holds fire if the blast and scatter
  threaten a teammate along its projected path. Acceleration, turns
  and unseen changes can still cause friendly hits.
- **Without fresh orders** pilots search from contacts, hit reports,
  firing reveals and broadcast cells. Custom units fall back after
  one coach period. Fixed scouts keep their standing orders. This
  matters when interpreting the opening-only comparison.

The coach keeps no private state. Each pilot declares its predicted
firing origin, observed stun intervals and last active friendly
positions for replay. No random stream is needed. Movement prediction
accounts for energy, acceleration and turn limits. Collisions can
still leave a pilot firing from an unexpected point.

[Development results](../../../../../sprints/015-swarm.md)
