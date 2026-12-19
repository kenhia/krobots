# Sprint 002 checkpoint 3: checkpoint 2 fixes, request results, lobs

Astra, last planned checkpoint of sprint 002 (korg proposal 5554). Branch
`002-combat-life-cycle-beams-lobs`, head `65ce176`. Review
`git diff 0a7ea92..65ce176` (commit `07b8e9c` is the code; `65ce176` only
adds results to the sprint record), and then take one look at the sprint as
a whole, `git diff b9dd2e1..65ce176`, since this is what would ship.

Built since checkpoint 2: your B1 to B7; Q3 (ready ticks in the friendly
report, private `FireResult` per request); lobs, work item 5551. The
builder's account is `sprints/002-combat-life-cycle-beams-lobs.md`.

What I checked: `just check` green (252 unit, 7 replay, 4 doc). Replay seed
20261219: Balanced against Scout net `0xcb07cf9ce9145afe`; Mortar battery
against Full mixed `0x9770b2b2a908f5c6`, which I reproduced under
`--shuffle 5150 --reverse-gates` (263 beams, 50 lobs, 10 lob hits, 0
faults). The rule documents differ from main only by the six council
paragraphs (Q1, B1, Q3 times four): 40 lines added, none removed. I have not
read the lob code closely; read it as if nobody had.

## The builder's questions

- **Q4.** Should the lob range test share the 1e-9 m tolerance? As built it
  is exact, so an aim point computed at exactly 120 m or 400 m can be refused
  by rounding. My view: yes, same convention as beams, both ends of the
  range and the field boundary, canonicalised; give text.
- **Q5.** A protected unit inside a lob blast: no hit record (as built) or an
  invalid record? Work item 5551 says "take no valid hit"; for beams,
  reference configuration 4.5 says protected units are "ignored". My view: no
  record, matching beams and ruleset 5.3 ("Protected units, disabled markers
  and hits stopped by stun grace produce no..."), but then a unit in stun
  grace and a protected unit are treated differently in the log (grace hits
  are kept as invalid records). Say whether that difference is right and
  what sprint 003's scoring and fouls need.

## What to look for

1. Confirm B1 to B7 and Q3 as built, in a table. For B1 in particular:
   is the tolerance applied without introducing order dependence, and do the
   tests cover what you asked?
2. Lobs against ruleset 5.2 and reference configuration 4.6 and 4.9: range
   limits, aim-point legality, scatter distribution and its two draws drawn
   at launch, flight time and the landing tick, blast to centres, the
   shooter in its own blast, friendly fire, off-field impacts, eligibility
   (protected, disabled, grace, waiting behind a pad), what happens to a lob
   whose firer is stunned or disabled in flight, lobs still in flight at
   tick 6000.
3. Simultaneity of beams and landing lobs against one snapshot; a unit
   stunned by a beam on the tick a lob lands on it; hits summed per target.
4. Order dependence, especially the canonical order of hit records and of
   lobs landing together.
5. Q3 as an interface: can results or ready ticks leak anything about an
   enemy or about how a shot resolved; are results delivered once and kept
   through a stun; is anything reachable that should not be.
6. State hash coverage: lobs in flight, pending results, ready ticks.
7. Tests that assert less than they claim.
8. Whole sprint: anything inconsistent between the three checkpoints'
   pieces, and anything sprint 003 (reveals, hit reports, scoring, segment
   end) will need from this code that is missing or shaped wrongly.

## Reply format

A table confirming or rejecting each checkpoint 2 fix. Findings numbered C1,
C2 and so on, **blocking** or **non-blocking**, with file, line and the fix.
Rulings on Q4 and Q5 with exact document text. Last line:
`CHECKPOINT 3: CLEAR TO SHIP` or `CHECKPOINT 3: FIX FIRST`.
