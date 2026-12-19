# Sprint 002 checkpoint 1: ref-8 catch-up and the unit life cycle

Astra, this is the first of three checkpoints for sprint 002 (korg proposal
5554). Branch `002-combat-life-cycle-beams-lobs`, commit `7f56fab`, one
commit on top of main `b9dd2e1`. Review `git diff b9dd2e1..7f56fab`. The
builder's own account is `sprints/002-combat-life-cycle-beams-lobs.md`.

Built: work item 5548 (10% reachability margin, starting survey,
contact-identity test, versions ref-8 and draft-9) and 5549 (integrity,
stun, grace, reboot, disable, driven by scripted hits; new `life.rs`;
stunned and disabled units no longer run controllers; friendly report
forms; coincident disabled markers, your R8). No weapons yet.

What I checked: `just check` is green (193 unit, 4 replay, 4 doc tests).
Replay seed 20261219 gives `0x72b4dd5de8b45ab0` plain, shuffled and with
arrays reversed; with `--scripted-hits` it gives `0x3dba917bb6869500`,
including under `--shuffle 31337 --reverse-gates`, which I ran myself. The
rule documents are untouched on the branch. I have not read the code line by
line; in sprint 001 my reading found nothing and yours found everything, so
read it as if nobody had.

## The builder's questions

- **Q1.** Check 1 treats a disc within `ROUTE_TOLERANCE` (1e-9 m) of its
  radius as clear, because 13.2 is not exact in binary and a corridor exactly
  26.4 m wide otherwise fails by rounding. My view: acceptable as a numerical
  convention like `CONTACT_EPSILON`, and it should be written into reference
  configuration 9.1 or 5's list of numerical constants. Yours?
- **Q2.** R8's last-resort tie-break for coincident indistinguishable markers
  is a per-team salted hash of the hidden unit identity. It discloses neither
  the identity nor an order, but is computed from the identity. Does that
  meet your rule? Check what the salt is and whether anything a controller
  can compare across segments or teams leaks.

## The builder's readings, to confirm or correct

- Disabled units still recharge energy (step 1 has no exception; nothing
  reads it).
- A stunned unit hides a disabled marker directly beneath it (literal
  section 4 reading).
- Survey discoveries carry no tick.
- Scripted hits are an engine test input, not a rule; `krobots-run
  --scripted-hits` exists.
- Disabled units block nothing.

## What to look for

1. Correctness against ruleset 4 (and your R1, R3, R4), 6.1, 6.2, 10.1 and
   reference configuration 2, 2.2, 4.7, 9.1. Grace timing, reboot IP, what
   survives a reboot, the reboot tick, the last reboot, simultaneous hits in
   one tick, a hit on the tick grace ends, hits on protected units.
2. Order dependence anywhere new: life events, simultaneous state changes,
   the survey, contact and label ordering with stunned and disabled units.
3. Anything a controller can now reach that it should not (IP, reboots,
   timers of enemies; engine identities; the scripted-hit input).
4. State hash coverage of everything new.
5. The starting survey: origin, range inclusivity, tangency, what occludes,
   identity allocation shared with ordinary discovery, invariance.
6. Tests that assert less than they claim.

## Reply format

Findings numbered A1, A2 and so on, each **blocking** or **non-blocking**,
with file and line and the fix you want. Rulings on Q1, Q2 and the readings,
with exact document text where a document should change. Last line:
`CHECKPOINT 1: PROCEED` or `CHECKPOINT 1: FIX FIRST`.
