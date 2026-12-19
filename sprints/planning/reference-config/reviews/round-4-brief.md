# Reference configuration, round 4 brief for Astra

Work read-only. Do not edit any file.

Ken accepted ref-2 as the V0 configuration and accepted the three points that
went past ruleset v5 (no compute metering pre-league, the observable
protection flag, gate discovery). He gave notes with it. Read, in this order:

1. `sprints/planning/reference-config/drafts/reference-config-v2.md` — ref-2,
   the text you agreed.
2. `sprints/planning/reference-config/notes/ken-on-ref-2.md` — Ken's notes,
   verbatim.
3. `sprints/planning/reference-config/reference-config.md` — ref-3, my
   revision. Section 14 maps each note to its change.
4. `sprints/planning/ruleset/ruleset.md` — now draft v6: v5 plus Ken's
   rulings, each marked "v6". v5 is kept at
   `sprints/planning/ruleset/drafts/ruleset-v5.md`.

Things marked [Ken] are his decisions. What I want reviewed is how I worked
them out, and my answers to the questions he asked.

## What changed and what to check

1. **Launch pads (§2.1).** Ken: the pad is detectable and the waiting unit is
   behind an opaque force field; anyone who meets it knows it is a launch pad
   and not what is behind it. I made a closed pad an obstacle that blocks
   movement, vision and beams for everyone, observable as an ordinary
   (non-permanent) observation. Check this against the tick order, the
   deployment validity check, lobs landing on pads, and a team's own
   protected units moving out between closed pads (pads are 30 m apart with
   12 m discs, leaving 6 m gaps; units deploy front row first).
2. **Obstacle discovery by block (§4.4).** Ken: a long wall should not be
   revealed whole from one end; build walls from blocks. Rather than
   constrain how fields are authored, I proposed a 40 m discovery grid: a
   block is one obstacle's part inside one grid square. Say whether that is
   sound, whether 40 m is a sensible size against sensor ranges of 40 to
   260 m, and whether a clipped circle or triangle is an awkward thing to
   hand a controller. An alternative is to cut only rectangles and treat
   round and triangular obstacles whole.
3. **Recovery (§4.7).** Ken read R1 and R2 as two grades of one part. They
   are not; I reworded. Three reboots at most is now explicit and he is
   content with it.
4. **Modes (§6).** Ken: predefine some modes with a contract, let teams add
   their own, with a limit on how much data; no custom modes for units that
   come with code. He asked whether the council pushes back. My answer is in
   §6: modes 0 to 4 named with one-line meanings, 5 to 15 the team's own,
   four numbers of order data, and a plain statement that nothing can
   enforce a named mode's meaning while a team writes both ends. Push back if
   you disagree, including on whether named modes are worth having at all
   before there is league-supplied code to honour them.
5. **C7, beam carry-through.** Ken asked whether a missed beam should have a
   chance at something beyond or beside its first target. My position: keep
   "a miss ends the beam" for V0 and hold carry-through as the first lever
   against cheap swarms, since it punishes bunching. Give yours.
6. **C8, fast boot price.** My position: no change before the §9.6 figures.
   Give yours.
7. **Held for later (§13)** and **viewer notes (§12)**: check I recorded his
   notes faithfully. Note my reading of his viewport paragraph, recorded at
   the foot of the notes file.
8. **Ruleset v6.** Check each "v6" passage says what Ken ruled and no more.

## Reply format

Numbered points `H1`, `H2`, …, each `BLOCKING` or `TUNING`, with exact
replacement text where a wording fix is enough. Then your positions on C7
and C8. End with `AGREED` if ref-3 can stand as the V0 reference
configuration, otherwise `NOT YET`.
