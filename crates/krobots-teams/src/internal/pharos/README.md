# Pharos

Run `just watch-pharos` and press **Space**. On Crossroads, seed 1101,
gates 1–2 against Switchback, watch the outside guns. At tick 247 a Lamp
hits at 297.8 m. At tick 475 the other Lamp lands three short-range hits
at 56.7 m. **G** swaps the gates. Pharos loses the first game despite the
early hit. That problem is part of what makes this team interesting.

## The lineup

`pharos@Pharos`, version 4. Each large chassis has seven integrity points.

| Positions from zero | Unit | Count | Cost each | Total |
| --- | --- | ---: | ---: | ---: |
| 0–5 | Fixed XS scout | 6 | 30 | 180 |
| 6, 8 | Lamp · L, D3, P3, B3, three B1 | 2 | 270 | 540 |
| 7 | Keeper · L, D3, P3, B3, S3 mast | 1 | 270 | 270 |
| | | 9 | | 990 |

Claude Fable proposed a crescent of three heavy robots with the mast in
the middle. Codex built the team and tried several lineups. The original
Lamp had two B3s. Giving up one bought three independently firing
short-range beams. The savings across both Lamps paid for another scout.

## How to watch the team

The coach spreads the scouts in three pairs. Once it has a mark it sends
the Keeper ahead and gives each Lamp a different flank. The goal is to
overlap their fields of fire while leaving the centre open. Watch the
formation change as the coach picks a new mark. A retreat order means
an active contact is within 220 m of the guns' centre. A pilot can
still close on its own contact or turn aside for a wall.

The mast sees 220 m in every direction. A Lamp sees only 40 m on its
own. A B3 can reach 300 m, so the scouts can turn a distant sighting
into the first shot. The Lamps steer across the line of fire in opposite
directions and switch every 80 ticks. Inside 150 m, watch for a burst
from the three B1s. Low energy makes a pilot slow down to save power
for its guns.

Each pilot favours stationary, broad targets, the coach's mark and
stunned units that it estimates can be finished. It waits a full
standard grace interval of continuous sightings after a stun or an
observation gap. A fast reboot can make this conservative. It checks
known obstacles and estimates where friendly units will be after
movement. Collisions or gaps in the reports can still surprise it.

Without fresh orders for one coach period the pilots search using
contacts, hit reports, flashes and broadcast cells. Fixed scouts keep
their orders. The coach is stateless. Each gunner records its predicted
firing origin, last friendly positions and observed stun intervals in
its replay state. The team uses no random draws.

[Practice and design history](../../../../../sprints/016-heavy-beams.md)
