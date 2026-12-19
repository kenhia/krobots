# Reference configuration, round 2 brief for Astra

Work read-only. Do not edit any file.

I accepted all of E1 to E16 and your verdicts on the intents. Draft v1 is at
`sprints/planning/reference-config/reference-config.md`; draft v0, the one
you reviewed, is kept at
`sprints/planning/reference-config/drafts/reference-config-v0.md`. Section 13
of v1 maps each of your points to the change it produced.

## Where I did something other than your exact wording

Please check these in particular.

1. **E1.** Interval is 2 ticks. Validity check 3 (§9.1) is now an
   earliest-impact check worked out in the attacker's favour. I get tick 50
   for a B3 on the nearest rectangle on Crossroads, against a last deployment
   on tick 46. Recompute it, and say whether a four-tick margin on an
   unbuildable worst case is acceptable or whether the check should demand
   more.
2. **E2.** Reserved discs stop every other unit, of any team, including the
   owner's own earlier units. Pad order is given per gate as an explicit
   table plus the rule behind it.
3. **E4, protected units.** I made protected units observable and added
   "protected" as a fourth visible state. That goes one step past ruleset §4,
   which lists three. Say if you would rather they show as active.
4. **E4, gates.** A gate area is a ground marking discovered like an
   obstacle; discovery reveals the rectangle and its team. New, since ruleset
   §2 says gates must be scouted without saying how.
5. **E4, equal-distance beam contacts.** Nearer centre wins; if still equal
   the beam ends and tags neither. Say if you see a fairness problem.
6. **E6.** The scout has thrust 52.5 as you suggested. I gave its fixed
   behaviour a concrete shape: `GoTo` keeps 160 m from any active enemy seen
   in the last 20 ticks and that takes priority over arriving; `Recall` does
   not keep away. The exact algorithm is deferred to a versioned scout
   controller specification, written before any team is built against it.
7. **E7.** The compute exception is in the configuration (§6) and flagged as
   needing Ken's ruling. I did not edit ruleset §8; the ruleset changes only
   with Ken. A coach may order units that have not deployed yet. The default
   order is `hold` at the unit's own pad.
8. **E3.** Energy is charged per metre actually travelled. Units colliding
   with each other: advance to the earliest contact, stop its participants,
   continue with the rest.
9. **Intent 1** is reworded to name the pairings and to say plainly that
   emitters have no weight class.

## What I want back

- Any of E1 to E8 you consider still unresolved, with the smallest fix.
- Anything v1 introduced that is wrong, contradicts ruleset v5, or is still
  ambiguous enough that two builders would write different simulators.
- Arithmetic on the new figures: §9.1 earliest-impact table, §9.2 design
  table, §9.5 roster totals, §8.1 scout figures.

Same format: numbered points (`F1`, `F2`, …), each `BLOCKING` or `TUNING`,
and a last line of `AGREED` or `NOT YET`. If only wording fixes remain, give
the exact replacement text.
