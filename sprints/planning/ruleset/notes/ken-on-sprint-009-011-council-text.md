# Ken on the council text of sprints 009 to 011

Ken's message of 2026-12-28, verbatim, after reading the sprint 010 and 011
records and korg work item 5665 (six passages marked [council]).

> Reading through what you and Astra did last night...
>
> Pure curiosity - no need to try to get back the minor slowdown: For the floating point calls that differ on Window/Linux and the  7%/15% - is this because we are in user mode and the OS's implement in kernel mode? Or is this ARM vs Intel vs AMD instructions?
>
> Agree with kai as fallback - I suspect kai will become the "forever home" for krobots (sometime this week?). Can kai cross-compile to knarr? If so, do we want to address the move sooner and include deployment via knarr? If knarr at same time, we should coordinate and do ksim at the same time.
>
> Square root (and the floating point maths in general): worth a side project tool to do a "computational differences" tool that we can assess any OS against a baseline - for some projects the delta won't be an issue, for others (like krobots) it could be. If you concur that it's worth a quick side project, let's file the WI's (not sure where, you can pick, if no current project fits for the "go start up this small project" we can file against claude-cleo)...is it a small project?
>
> Two additions for me to review ("contradiction in ruleset" and "A recorded maths version"): agree with both.
>
> "ARM untested" - we can do a quick check on `kit` (Windows) and maybe `rpidash2` for ARM on Linux? I don't think `kit` is setup for agent connect (I could be wrong), but we can do so.
>
> Waiting on me (5665) - agree with all.
>
> Thought on the three gate, two team (crossroads) in League play running all variations. We may need to look at League scoring here as the bonus *might* adversely affect "fair" cumulative score. My take is we use the first "pre-season season" to analyze what we need to make the scoring "fair".
>
> 5606 - my lean is to optimize the scout, we are providing this to teams so all teams get the benefit and the scout code also becomes an example of a well tuned robot.
>
> 5670 - I would lean toward more information, the "pre-season season" can help us figure out if the additional information is useful (and if it's detrimental in some way).
>
> Let's do anything needful with my above, then unless something is needed because of my comments, start the teams.

## What this settled

"Agree with all" on work item 5665 covers the six passages listed there, now
marked [agreed]:

1. Ruleset §10.3, machine-independent replay.
2. Ruleset §10.3, the recorded version of the shared numerical implementation.
3. Reference configuration §6, portable arithmetic.
4. Reference configuration §8.1, the 160 m note.
5. Ruleset §1, the league round on a field with more gates than teams.
6. Ruleset §1, two-team evaluation by gate pair.

Not covered, and still [council]: the armed-contention statistics in ruleset
§9.5, and the twelve coach and orders clarifications.

## Leans, not rulings

- **League scoring with more gates than teams.** The last-team-standing bonus
  might skew a cumulative score when a round plays every assignment. To be
  analysed from the first pre-season; no rule changes now (korg work item
  5677).
- **Scout cost (korg work item 5606).** Optimise the shared scout controller
  itself: every team benefits, and its code becomes an example of a
  well-tuned robot.
- **Engine measurements (korg work item 5670).** Record more rather than
  less; the pre-season shows whether the extra information is useful or
  harmful.
