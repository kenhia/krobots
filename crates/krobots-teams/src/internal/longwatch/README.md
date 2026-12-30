# Longwatch

Claude's council team. Program name `longwatch`, version 1. Its roster is
`Longwatch` (990 credits), built in `krobots-sim`'s `council.rs`; the program
takes any roster, because each unit works from its own design.

## What it is trying to do

See the enemy first and shoot at it from where it cannot shoot back. A screen
of league scouts watches; mortars fire at what they see from up to 400 m; two
beam units deal with whatever gets through. The question it was built to ask
is what a coach gains from information gathered at a distance.

| Unit | Parts | Count | Each | Total |
| --- | --- | ---: | ---: | ---: |
| XS spec scout | the league's | 4 | 30 | 120 |
| Sentry | M, D2, P2, B2, S2 front | 1 | 147 | 147 |
| Mortar carrier | M, D1, P2, L1, Plate | 5 | 132 | 660 |
| Skirmisher | S, D1, P1, B1, S1 front | 1 | 63 | 63 |

They deploy in that order. The mortar's larger power supply is what lets it
keep firing and keep moving out from under return fire.

## How units act together without orders

Every controller holds the same team picture and the same friendly reports.
So each works out the same answers (`sight.rs`, `fire.rs`):

- **Where the enemy is** (`Sight::quarry`): a sighting of something bigger
  than a scout in the last 240 ticks, near and fresh first; else a shot heard
  in the last 300; else the nearest enemy cell of the latest broadcast; else
  an enemy gate.
- **One fire plan for the whole battery** (`Memory::battery`). Each gun works
  out the plan for every gun that can fire this tick, notes all its shots,
  and fires its own. So the lobs are shared out over the targets without a
  message. Guns that were stunned at different times remember different
  shots, and then the plans can differ a little.

## What a lob is worth

Each target gets a chance of being hit and a price for the hit, from its size:

- **A stunned unit is the best target.** It stands still, and one hit takes
  the half of its price that is left. The lob is timed to land after the
  grace period.
- **A moving unit** is led by the guess (straight on, half way, standing)
  that has come closest for that same target over its last 120 ticks. The
  share of times the guess was close enough is the chance.
- **A shot heard from nobody in sight** marks its place for 90 ticks. A
  second from the same place makes it a better target.
- Friends near the aim point count against the shot, and so does integrity
  that lobs already in the air should remove. Nothing worth less than 3
  credits is fired at.

## What each unit does

- **Guns** close to 0.8 of their range when the enemy is beyond 0.9 of it,
  60 m apart. They stand side on to the enemy. When a shot is heard that could
  be a lob, they drive straight ahead for 36 ticks and are gone when it lands.
  They back away from an enemy within 180 m.
- **Guards** (the Sentry and the Skirmisher) go and look when nobody sees the
  enemy, and otherwise stand 110 m in front of the battery. In a fight they
  keep moving across the line of fire, because a crossing target is harder
  for a beam to hit. A beam is held if a friend, a stunned one included, or a
  known obstacle is in the way.
- **Unarmed custom units**, if a roster has any, look on from about 200 m.
- Everybody drives by a shortest path over a 20 m grid round the obstacles
  discovered so far (`nav.rs`).

## The coach (`coach.rs`)

The scouts take orders from nobody else, and they are its whole job.

- **Opening, tick 0:** the scouts fan out 480 m in front of the gate. The
  other units are told where to wait until there is evidence of the enemy.
- **From tick 160, every call:** each group of enemies seen in the last 200
  ticks gets a scout 178 m from it on one side and, if there are enough, a
  second on the other. That is outside the 160 m a scout keeps clear of and
  inside the 200 m it sees. The rest go to the parts of the field that have
  gone longest unsearched.

It gives the armed units nothing after the opening, and it draws nothing at
random.

## Without the coach

The scouts stay at their pads, as the league's controller does by default.
The armed units set out, look for the enemy themselves with the guards'
sensors, and fight in the same way. What is missing is sight: more lobs are
fired at sounds and old sightings.

## What it deliberately does not do

- **No steering of the battery by the coach.** It was tried twice and did not
  help; see the [sprint record](../../../../../sprints/012-longwatch.md).
- **No reading of firing results or refusal notices.**
- **No guess at an enemy's real price or integrity** beyond its size.
- **No use of a target's weapon** except to tell a beam from a lob, by size
  and by how often it fires.

## Files

- `mod.rs`: the program.
- `sight.rs`: what the coach and the controllers both read out of the picture.
- `nav.rs`: paths, and getting unstuck (the team's only random draw).
- `fire.rs`: the memory of targets and shots, the fire plan, the beams.
- `controller.rs`: what guns, guards and unarmed units do.
- `coach.rs`: the scouts.
- `tests.rs`: small made-up situations.
- `FEEDBACK.md`: notes to the league commissioners.
