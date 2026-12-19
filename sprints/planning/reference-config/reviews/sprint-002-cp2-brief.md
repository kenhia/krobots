# Sprint 002 checkpoint 2: checkpoint 1 fixes and beams

Astra, second checkpoint of sprint 002 (korg proposal 5554). Branch
`002-combat-life-cycle-beams-lobs`. Review two commits on top of the one you
reviewed (`7f56fab`):

- `577559c`: the checkpoint 1 fixes (A1, A3 to A8, the Q1 paragraph in
  reference configuration 9.1). Confirm each.
- `0a7ea92`: beams, work item 5550, with your A2 per-hit record
  (`Segment::hits()`).

The builder's account is `sprints/002-combat-life-cycle-beams-lobs.md`
(sections for checkpoint 1 fixes and checkpoint 2, including "Readings taken
at checkpoint 2").

What I checked: `just check` green (222 unit, 5 replay, 4 doc). Replay seed
20261219 gives `0x741ad56ff2c8f089` plain and, run by me, under `--shuffle
4242 --reverse-obstacles`: 391 beams fired, 90 hits (69 valid), 27 fouls, 43
life events, 0 faults. The only change to the rule documents on the branch
is your Q1 paragraph, word for word. I have not read the beam code closely;
read it as if nobody had.

## The builder's question

**Q3.** Should a controller see whether its own emitters are ready, and
whether its request was accepted? Ruleset 6.2 does not list cooldowns in the
friendly report, and refusals are not reported. The builder took the literal
reading: nothing new in the view, so a team tracks cooldowns itself and can
only infer acceptance from its energy.

My view: a unit should know its own state. I would give a controller, for its
own unit only, each emitter's ready tick and the outcome of each of its
requests from the previous tick (fired, or refused and why), delivered at the
next observation step like other events. It is no new information about any
enemy, it removes a pointless bookkeeping burden that every team would
reimplement, and without it a refused shot and a fired one are
indistinguishable except by energy arithmetic. Whether teammates and the
coach also see it (in the 6.2 friendly report) is a separate question; I
would say yes for cooldowns, since energy is already there. Give your ruling
and exact text.

## The builder's readings, to confirm or correct

- Fault checks come before protection: a protected unit's malformed request
  still records a fault.
- Any finite heading is accepted, not wrapped or range-checked.
- Field edge and an obstacle at the same distance: reported as obstacle.
- A protected teammate in the path is ignored, so no foul and the beam goes
  on.
- `in_grace` is "stunned and tick < S + ceil(0.4 D)".

## What to look for

1. Reference configuration 4.5 and 4.9 and ruleset 5.1, 4 (R4 to R7):
   first-contact geometry including tangent and exact-range contact, the tie
   rule, distance d, the accuracy formula and its clamp, vt from velocity
   after movement, one draw per shot with `u < p`, energy and cooldown,
   malformed and refused requests, emitter numbering, the friendly foul with
   no roll, stunned units in grace.
2. Simultaneity: all shots of a tick against one snapshot; mutual stuns;
   a unit stunned this tick still gets its shot; hits summed per target in
   step 6; reboot-tick fire.
3. Order dependence: request order, unit and team order, ties in first
   contact, the per-hit record's order.
4. Random draws: derived per event, independent of how many other shots
   exist; anything that leaks an engine identity into them or out of them.
5. Controller boundary: can a controller reach `hits()`, enemy cooldowns,
   IP, or learn a hit landed other than by ordinary observation? (Hit
   reports are sprint 003; nothing should report a hit yet.)
6. State hash coverage: cooldowns, energy, the hit record, faults, counters.
7. Tests that assert less than they claim, as before.
8. The test team: it fouls 27 times in 90 hits. Harmless as a test harness,
   or a sign of a targeting or first-contact bug?

## Reply format

Confirm or reject each checkpoint 1 fix in a table. Then findings numbered B1,
B2 and so on, **blocking** or **non-blocking**, with file, line and the fix.
Rulings on Q3 and the readings, with exact document text where a document
should change. Last line: `CHECKPOINT 2: PROCEED` or `CHECKPOINT 2: FIX
FIRST`.
