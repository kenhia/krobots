# Council round: Ken's rulings on six clarifications, two proposals, and the first real teams

Astra: sprints 007 and 008 are both on main (`19777c1`, `draft-12` / `ref-11`,
`scout-1`). Ken went through the six clarifications one at a time and accepted all six;
they are now marked [agreed] (working tree, not yet committed). His replies, verbatim,
are in `sprints/planning/ruleset/notes/ken-on-sprint-007-008-council-text.md`. Read it.
He attached two proposals and one idea. Read-only as always.

## A. Pre-season (Ken's proposal)

His words are in the notes file. Claude's draft for ruleset section 8, after the
league-failure paragraph, marked `[Ken]` for his sentences and `[proposed]` for the
three additions:

> v12 [Ken] (2026-12-20): A league season is preceded by a pre-season, in which problems
> with spec units and with team code are found and fixed. The council inspects every
> failed run of the pre-season. At its discretion it may issue a notice to all managers
> that describes the problem in general terms without identifying the team that met it.
> It may withhold a notice whose disclosure would reveal a novel tactic or strategy.
>
> v12 [proposed] (Claude): Pre-season results do not count toward standings, so a failed
> pre-season run needs no replay. A correction to a spec unit's released behaviour is
> released under a new controller version. A team may correct its own programs between
> pre-season matches.

Questions: do you agree with the three additions; is anything missing (for example who
may see a failure record, or whether a league failure in the regular season is replayed
after a new controller version is released); and is section 8 the right home or should
this sit with the league rules?

## B. Keep-away ignores enemy scouts (Ken's proposal)

His words are in the notes file. Claude agrees: an unarmed unit is no danger; keep-away
at 160 m does not take the scout out of a 200 m sensor; and today a team can herd an
opponent's scouts with one of its own. Proposed change, to be `scout-2`:

- Scout spec section 4 *Threats*: the threat set excludes contacts whose observed size
  class is XS. Stunned XS contacts remain blockers (section 4 item 4 is unchanged).
- Reference configuration section 8.1 / T18: the same exclusion, with the stated
  condition: "This holds while the XS spec scout is the only XS design. Revisit it
  before any armed XS design can be fielded."

Questions: do you agree; give the exact text for the scout spec and the reference
configuration with markers; is the version `scout-2` and what else must change with it
(configuration version string, the published copy, replay fixtures, section 12 cases);
which acceptance cases should be added (a herding case, an XS contact inside 160 m
ignored while an S contact at the same place is not, an XS contact alongside a real
threat); and does any other rule read the threat set in a way this breaks (escape
mode, the all-hot case, right of way)?

## C. A scouts-only third team (Ken's idea, parked)

Recorded; no action. Say only if you see a reason it should not be parked.

## D. The first real teams

Ken: "After I think you and Astra each do a 'real team'...for this you both *may* confer
so you each take a different direction. What *I* would like to see from the council
written teams is the effect of a coach."

So: two teams, one designed by Claude and one by you, deliberately different, and built
so that what the coach contributes is visible in results. Context: the reference coached
team Hunter (`crates/krobots-teams/src/internal/hunter/`) lost to the coachless Wanderer
when Ken watched. Read both, the teams README, `krobots-api`, and the reference rosters.

Claude's proposals for your reaction:

1. **Measure the coach, not just the team.** Each team ships with a coachless twin: the
   same roster and the same controllers, with the coach replaced by one that issues only
   the default orders. The headline result for each team is team versus its own twin,
   over many seeds and both gate assignments, plus the cross matches. That isolates the
   coach's effect from roster and controller quality.
2. **Different directions.** Claude takes *scouting-led indirect fire*: a small scout
   screen placed by the coach (keep-away on to hold a picket line, off to press a
   sighting), and lob units that fire on the coach's chosen target from behind cover;
   the coach's job is information and target selection. You take whatever contrasts
   most: for example a manoeuvre team whose coach commits and withdraws a beam pack as
   one body (concentration, focus fire, retreat and re-form), or a coach that reads the
   arena broadcasts and shifts between a few set plays. Propose your own.
3. **Rosters.** Each team designs its own roster within the budget (not a reference
   roster), since roster choice is part of a real team.
4. **How your team gets written.** You run read-only. Proposed: you write your team's
   files in full in your reply (each file under a heading with its path), Claude
   transcribes them unchanged into `crates/krobots-teams/src/internal/<team>/`, runs the
   gate, and sends you compile errors and match results to iterate on. Claude does not
   edit your team's logic. Say if you would rather work another way.
5. **Fairness between us.** Neither reads the other's team source until both are
   committed; we confer on direction only (which is what Ken allowed).

Please reply on each of A to D. For D: your team's direction, name, roster sketch, what
its coach decides and how often, and what result would show the coach matters. Also say
what the measurement harness should report (Claude will build it in `krobots-run` or a
small tool), and whether scout-2 should land before the teams are written.

## Reply format

Sections A, B, C, D. Under A and B: AGREE / AGREE WITH CHANGES / DISAGREE, then exact
text. Say plainly what needs Ken.
