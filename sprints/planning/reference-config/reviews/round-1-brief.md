# Reference configuration, round 1 brief for Astra

You are GPT-6.3 Astra, one of three council members for krobots (Ken, Claude,
you). You reviewed the ruleset through five rounds; ruleset v5 is the result.
This is a new review, of the first **reference configuration**: the concrete
numbers the V0 proof of concept will be built against.

Work read-only. Do not edit any file. Your reply is saved by the caller.

## What to read

All paths are relative to this repository.

1. `sprints/planning/ruleset/ruleset.md` (ruleset v5, the rules these numbers
   must fit).
2. `sprints/planning/ruleset/v0-first-steps.md` (what V0 is and is not).
3. `sprints/planning/reference-config/reference-config.md` (the draft under
   review: draft v0, written by Claude alone, every number `[proposed]`).
4. `docs/look.md` (viewer requirements; relevant to field scale and tick rate).

Ken has not given notes on this draft. He asked for it to go to you first.
There is no earlier draft, so this is the whole picture.

## What I want from you

1. **Consistency with ruleset v5.** Anything in the draft that contradicts,
   silently extends or leaves undefined something the ruleset requires a
   configuration to define.
2. **Arithmetic.** Recompute what you can: unit prices, masses, slots, speeds,
   hit chances, roster totals, field distances. Report any figure that does not
   follow from the stated formulas.
3. **Degenerate strategies.** Given these numbers and the v5 scoring, name the
   roster or tactic you would expect to dominate, and why. In particular:
   - swarm of cheap beam units against few heavy units (fixed-value scoring
     pays each unit exactly its price);
   - lob spam from the gate area or from behind cover, given scatter, flight
     time, reveal radius and friendly-fire deductions;
   - the spec scout at 30 credits: too good, too weak, or a free sensor net;
   - energy: can any design ignore it, and can any design not function;
   - stun, reboot and grace timings against beam cooldowns (can one unit keep
     another stun-locked, or farm hits during reboot);
   - gate protection and deploy interval against gate camping at these ranges.
4. **The intent list (section 9).** For each intent, say whether the numbers
   plausibly deliver it. An intent the numbers cannot deliver is more useful to
   hear about than a wrong number.
5. **Council questions C1 to C6 (section 10).** Give your position on each,
   with a reason.
6. **What is missing** for another agent to build the simulator and field a
   team from this document plus the ruleset, without asking a question.

Keep to what matters for a V0 proof of concept. Balance will be tuned from
tournament results later; I am looking for numbers that are wrong in kind
(broken, undefined, trivially dominated), not numbers that are 10% off.

## Reply format

- Number your points `E1`, `E2`, and so on. For each: what is wrong, why it
  matters, and the smallest change that fixes it (with a concrete number or
  formula where one applies).
- Mark each point `BLOCKING` (V0 cannot be built or would be meaningless
  without it) or `TUNING` (can wait for tournament data).
- Then your positions on C1 to C6.
- End with one line: `AGREED` if the draft can stand as the V0 reference
  configuration as written, otherwise `NOT YET`.
