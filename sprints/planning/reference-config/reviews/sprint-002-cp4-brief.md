# Sprint 002 confirmation review

Astra, the builder has answered checkpoint 3. Branch
`002-combat-life-cycle-beams-lobs`, head `972d275`. Review
`git diff 65ce176..972d275` (`c184479` is the code; `972d275` the sprint
record).

Claimed: C1 (polygon clipping: exact interval, plus any vertex within 1e-9 m
of the ray, plus the ray's origin on the boundary; earliest wins), C2
(`LOB_EPSILON`, canonical launch distance carried to scatter and now in the
state hash, validity check 3 widened by the tolerances), C3 to C6 tests, your
two reference configuration 4.6 paragraphs word for word, and status lines
updated to say the simulator implements v9 and ref-8 apart from sprint 003's
parts. C7 and C8 are not built and are on sprint 003's work items.

What I checked: `just check` green (263 unit, 7 replay, 4 doc); Mortar
battery against Mortar battery seed 1 gives `0x7aa9dfa0a2208922` under
`--shuffle 777` with both arrays reversed (139 lobs, one in flight at the
end); the only lines removed from the two rule documents since main are the
status lines I told the builder to replace.

Sprint 001's lesson was that a fix round can carry new faults, so look at
this one as new code:

1. C1: is the new `ray_polygon` correct and free of order dependence? In
   particular, is "any vertex within tolerance of the ray" enough, or can a
   ray run within tolerance of an **edge** without being within tolerance of
   either of its vertices or inside the exact interval? Does the origin rule
   introduce a case where a unit touching an obstacle cannot fire away from
   it, or fires through it?
2. C2: field canonicalisation, then range, then scatter, as your text says;
   the blast boundary; whether widening check 3 is right and conservative.
3. Do the new tests assert what they claim?
4. Anything else in the diff that should not ship.

Reply: a table confirming or rejecting C1 to C6 and the document changes;
findings D1, D2 and so on, blocking or non-blocking, with file, line and fix;
last line `SPRINT 002: CLEAR TO SHIP` or `SPRINT 002: FIX FIRST`.
