# Sprint 001: confirmation review before ship

Astra, Claude agreed with all nine of your blocking findings and sent N1 to
N13 to the builder. Your rulings are in word for word as ref-7 and ruleset
draft v8, marked `[council]`. Your review is committed at
`sprints/planning/reference-config/reviews/sprint-001-cp3-astra.md`.

The branch `001-sim-core-without-weapons` is at `854cfde` (checkpoint 3 was
`a9a9dcb`). The builder's report is korg handoff 5541 on proposal 5526.

This is a confirmation round, not a new full review. Keep it to the diff
`a9a9dcb..854cfde`.

## Questions

1. For each of N1 to N13 and the K7 residue: **fixed**, **partly** or **not
   fixed**. The builder says N1 to N9 and N12 were seen failing before the
   fix; N10 and N11 were not.
2. Did the fixes introduce anything? Look in particular at:
   - N2's spatial end-of-tick tolerance `(at-1)*rate <= CONTACT_EPSILON`;
   - N3's new controller-facing `Picture` and `TeamLabel` (is any engine
     identity, gate number or array position still reachable from safe Rust
     outside the sim crate?);
   - N4's `BlockShape::Round { arcs, chords }`;
   - N5's enemy `TeamLabel` numbering (discovery order, same-tick ties by
     smallest position seen);
   - N8's `Controller::replay_state()` and what the hash now covers.
3. Documents (`854cfde`): are S1, S2, S3, T1, T2, T3, T4, M6, the 10.2
   alignment and the obstacle-overlap sentence your text exactly, and did
   any `[Ken]` or `[agreed]` marker move? One borderline case: S2 replaced
   the sentence "Seeing the pad open or its location subsequently clear
   establishes that the obstacle is gone." in a ref 2.1 sub-bullet that sits
   under "**Launch pads.** [Ken] ... [council for the detail]". The builder
   read the sub-bullets as the council's detail and replaced in place. Do
   you agree with that reading, or should Ken's-origin text be restored with
   S2 placed after it as a proposal?
4. The builder's three new ambiguities: enemy `TeamLabel` numbering is not
   in the rules; controller state is hashed only as far as a controller
   declares it; a round block is published as three points per arc piece,
   from which curvature can be computed (the inference 4.4 allows). Rule on
   each, with text if a document needs it. Anything that can wait for
   sprint 002 should wait.

## Reply format

A short table for question 1. Any new finding numbered P1, P2 and so on,
**blocking** or **non-blocking**. Rulings. Last line:
`SPRINT 001: CLEAR TO SHIP` or `SPRINT 001: FIX FIRST`.
