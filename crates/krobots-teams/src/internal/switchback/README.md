# Switchback

Switchback fights with two mobile groups of beams. Each group has its own
eyes. A ninth unit trails the search and joins the closer group when there
is a fight. The question for the coach is whether to spend a Runner's
charge now or save it for a closer fight.

Field program `switchback` with roster `Switchback`. The evaluation selector
for the complete team is `switchback:full@Switchback`. The tactics assume
this roster and deployment order.

| Unit | Design | Count | Credits each | Role |
| --- | --- | ---: | ---: | --- |
| Lookout | M, D2, P2, B2, S2 front | 4 | 147 | Search to 260 m, engage to 220 m |
| Twin-beam runner | S, D2, P1, B1, B1 | 5 | 80 | Close fast, cross the line of fire and shoot to 150 m |

Total 988 credits. Deploy two Lookouts, two Runners, two Lookouts and
three Runners. Counting from zero, positions 0, 2, 4 and 6 form one wing,
1, 3, 5 and 7 the other. Position 8 is the reserve.

## What the coach changes

[Captain](coach.rs) uses one private draw at tick 0 to assign sides.
Every 20 ticks it uses the active Lookouts' mean positions as anchors.
It can redirect a separated member or attach a wing without eyes to the
other wing. During search it spreads the wings across lanes and prefers
distinct enemy broadcast cells. A recent launch can attract both.

The coach ranks contacts by size, age, state, existing commitment and
how many of its own guns can reach them soon. It gives the nearer wing
a tighter approach and the second a wider flank. It reconsiders the lead
on a target change or after 100 ticks. A distant Runner gets a sprint if
it can reach 135 m in time and budget 0.62 energy per tick of sprint plus
36 for a twin volley and withdrawal. Otherwise it approaches at cruise.
Below 22 energy the coach withdraws it until it has 60.

| Order | Intent |
| --- | --- |
| Default hold | Let the pilot operate autonomously |
| Search (5) | Take a first leg toward the assigned sector, then investigate locally |
| Stage (6) | Approach a flank at cruise and save charge |
| Attack (2) | Favour the nominated contact and close during the commitment |
| Retreat (4) | Drop back behind the group to recharge |

The four data words give the exclusive expiry tick, a spare zero, the
commitment end tick and the flank sign (1 for positive). Search lasts
360 ticks and tactical orders last 40 unless replaced. Expiry is local
to the pilot. The engine retains the standing order. Opening-only gets
the same first leg as full, then the pilots continue on their own.

## What a pilot does without a coach

[Pilot](controller.rs) patrols paired lanes, follows shared sightings,
investigates firing reveals and hit reports, and sweeps broadcast cells.
It cruises a Runner at 1.4 m per tick, sprints on close contact, and
turns across the target while fighting. Every pilot can disengage below
17% charge and resume at 55%. It still takes affordable shots on retreat.

[Chart](navigation.rs) tries a straight path first. Around discovered
walls it searches a 20 m grid from the destination and cuts across clear
sections. Pilots steer around nearby bodies and waiting pads. A pilot
that fails to move for four attempts draws a turn direction and backs out.

The pilot estimates its launch position and usable charge after movement.
It leads recent observations, estimates stun grace from first sight of a
stun, and checks beam readiness, obstacles and friendly interception.
A launch position up to two ticks old can justify a blind shot. A broadcast
cell alone never does. The coach cannot require a particular shot.

## Limits

There is no artillery, dedicated scout, stationary defence or map script.
The coach prices straight-line travel and cannot guarantee a flank will
arrive on time around cover. The grid can miss narrow routes. A stunned
friend's last reported position can be stale, and movement or collisions
can spoil a clear shot. Enemy energy, integrity, weapons and reboot timers
are unknown. The grace estimate assumes the ordinary reboot duration.

Start with [the program and shared evidence helpers](mod.rs). The
[tests](tests.rs) build decisions from public views. The coach and pilots
declare their private state for replay. A pilot can regenerate its chart
from the permanent observations and its route from the destination cell.
