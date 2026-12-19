# Ken's notes on draft v3

Recorded verbatim from the planning session, 2026-12-18. Section numbers refer
to draft v3 (frozen as [drafts/ruleset-v3.md](../drafts/ruleset-v3.md)). Ken
read some of Astra's round 1 review and the v3 ruleset.

---

My thoughts as I read through some of Astra's first review (things may have changed since!) and the final ruleset. I may mix some things up, so if what I say is already covered, it can be ignored.

* There should be a scoring penalty for FF. The penalty should be higher for beam than for lob (yeah, I want to encourage some indirect fire within the teams)...may need to adjust this if we see a dominant tactic that "abuses" this.
* Not a ruleset thing, but something I want to make sure we preserve/incorporate. We need the equivalent of "box scores" from baseball for our rounds. I want to be able to watch the rounds and enjoy, but I also want to be able to see what worked and where the surprises are with both tactics and strategy. Suspect we will have a couple sprints tuning this.
* From §1 "segment reset" - later, V1+...likely heavy on the `+` might have "known fields" where the commanders are know where the obstacles are...thinking it could be interesting to have a "season" where there is a mix of known and unknown fields.
* From §1 "Season" - again later, but might be interesting to allow "scouting reports" where an agent "manager" gets to see the results so far from a season and make adjustments to the team
* From §2 first bullet, not sure what's implied by "continuous coordinates" the field should be bounded, you stop at an edge rather than translating to other side (that is not saying it has to fit in the window, if it doesn't we should have an inset map showing the whole field with heatmap of where each team has units)...the bounded seems to be implied by "know the field boundary" in the fourth bullet, so we are probably good on this point.
* From §2 "Deployment", thinking we should add an additional thing here, after the initial protection lapses, commanders should have means of creating a short deployment safety where they can send out their reserves/bench. Probably something we would want to tune, but give commanders two "safe deploys" that reestablish the safe zone; this could wait for V1+ and could be enhanced by the commander "popping smoke" so that enemy units cannot see in the protected area during the duration (my $0.02 is that they would still be able to move through it...this does open up an issue that a team could place units completely around a gate an block it...thoughts?). Next bullet means this is defferred to V1+.
* Detail - from §4, being "stunned" with no reboots should get the "disable" bonus.
* §5.2 first bullet - we may need to watch how blind fire is used. I could see a tactic where lobs are made in front of a team that is advancing to soften the field...and I see that as both a cool thing and a potentially problematic thing. [Note: we need to think about what information we give to the agents that write the code for the commanders and the team robots, including discussion of rules that aren't in place yet but where we see a future problem might have the agents trying to exploit a potential problem before it becomes illegal]
* §5.3 to make this note make sense, beam attacks cannot be (theoretically, we don't have to actually model it) light speed events. A unit that localizes a fire, then is stunned, this reboots should still know where coords of the fire localization...I think 5.3 covers this, just adding a bit of weight that a unit should at minimum know where the round came from that hit it.
* §6.1 sensed enemy contact should be a location and a vector indicating direction and speed
* §6.2 "Controllers and coaches get no..." - they do get info on a disabled/stunned enemy *if* one of their units scans it, so a coach could maintain a reasonable sense of the enemy's condition (but would cost them processing cycles)
* §7 "a disabled unit reports nothing further" - think already noted, it does report (or we can infer it) that it is disabled.
* §9.7 - we may need to tune this. When first presented I envisioned each broadcast giving a clearer picture, first broadcast shows which large area within the field has units from which team (10% - 25% of the field broken into sections), each subsequent broadcast would refine by splitting the zones from the initial. My idea here may not be needed, let's see how the current thinking works in practice and tune if needed.
* §9.6 I think we may need a provision that a team must have an active unit on the field and if they don't they have N ticks (we'll need to figure out the right value for N, you can put an initial guess in) to deploy one from their reserve.
* §9.6 also has me thinking that being the final survivor should carry with it a steep bonus. It should be rare that in an A-B-C match that C still has survivors but doesn't win on points.

I alluded to it above, but I think we will (once we hand rules and reference to agents to be controllers for a team) need the "Team Ruleset" which is a "sanitized" copy of the complete ruleset.

One bit that I didn't see covered and I think we figure it out once we assign agents to build teams is how much practice and data they get. I do think it would be interesting to have each "team controller" having a repo where they build their team and into which we give results...the results could just be the commander's log and general stats of the round, but it could also include detailed information (game films for the analogy)

My gut is that we have enough ruleset wise to build out a V0 POC. We will probably come across some things we need to tweak as we begin implementing.

Thinking add in my notes as/if needed, do another Fable-Astra round, then if nothing new needs my call, we start working out first steps toward implementation.

Note: I'm thinking V0 should be devoted to "pre-league" teams (we don't hand things off to "controllers" yet) and both you and Astra should code up some teams (both individually and collaboratively) that you think will be interesting or instructive (minimal swarm, very heavy, balanced, etc.). This will also let us spend some time focusing on what the UI and the "box scores" wrap-up should look like and give us the first pass on "did we write the reference material where another agent can field a team?".
