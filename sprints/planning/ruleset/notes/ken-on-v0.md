# Ken's notes on draft v0

Recorded verbatim from the planning session, 2026-12-18. Section numbers refer
to [drafts/ruleset-v0.md](../drafts/ruleset-v0.md).

---

0.6 - this can and should be addressed by "new league rules". F1 racing evolves their rules as new ways of bending them come to surface. Note: this will probably make it so a future run of the same "seed" will likely not have the same result and that's okay (something to consider when testing).

2. The field - I see the shape fairness point, but this may make the visual odd. An alternative approach would be an extended "round" where we run the same starting field with each of the combinations (if we have three teams, A B C, and three gates 1 2 3, then we would have round-segments A1 B2 C3, A1 B3 C2, A2 B1 C3, A2 B3 C1, etc.

3. Units and construction - I would add an XS chassis size (specifically thinking scouting drones) that have a set design spec and code (and as already mentioned, would have no emitter). Like in racing where everyone buys the same engine, teams could use their budget to add these to the roster but can't customize them (they are free to design their own scouts, but these would be chassis size S or larger).

5. Weapons - Lobs do friendly fire. An artillery piece might be coded to fire indiscriminately and that would be allowed, but there could be negative consequences for doing so. (you noted this as proposed which I read after typing...so you and I are in agreement here). "Firing gives you away" - radius for Lobs should be greater than for beam. Possibly a reverse-ballistic ability (add later...after POC?) where a unit with that ability "sees" a rounds path can pinpoint where it came from (I was an 11C Mortarman in the army, reverse-ballistic was a concern)

7. Comms - stunned units can no longer "send data" other than their own condition (commander knows they are stunned and when they will come back online)

9. V1 or later - we can add several of the laser-tag/paintball/WoW PVP battlefield things - capture area, capture and return with flag, etc.

10. Fully deterministic - at minimum this should only hold as "two games with starting seed and the same repo githash" should play out the same. My actual thinking is having a bit of randomness will make it more interesting and we figure out best team via more matches and league play where the randomness effect drops.

12. Open questions

Q1 - this sounds like something to take on later. V0/POC single roster. The "council" can review rounds and see if it's worth adding in V1+.

Q2 - I would say no. For "casual" games, let it be unfair. For league play we do the "all combinations" I mentioned above.

Q3 - I like the idea of a bench, but there's probably not an architectural reason that would make it difficult to add in V1+, unless pushback from you or Astra, let's bench the bench for later.

Q4 - I'd like to go down the freeform path, if it causes too much pain we can revisit. That said, I do think we should have some standard units and make them a small bit cheaper on the budget...more units but less freedom; if we go that route, only some percentage of the overall budget should be allowed for the standard units (we might have to some testing to figure out the right sub-budget for standard units, my guess would be 30%)

Q5 - Per your laser tag comment, an enemy that can see a unit can tell if it's stunned or disabled. This, to me, implies that checking should be "cheaper" than just firing another shot...though I suspect the dominant tactic that will emerge is to fire extra shots at each unit, so we will eventually need to figure out how to make "stun and revive" meaningful again.

Q6 - my take is friendly fire only affects lobs (later we could have traps/mines and I think both would have FF, but the "owning team" would know where they were without having to look)

Q7 - Sideline coach. Move to field captain only after we see how V0 plays out

Q8 - As all actions are determined than played, we will have simultaneous hits and we will likely have a team A unit hit some number of times by B and additional times by C. Each hit should generate points and assigned to the team that hit them. The stun and disable bonuses should be split among teams that hit a unit, but we should probably discuss the formula for splitting...if team C is "solo" on the disable shot, it should get more of the disable bonus.

Q9 - I say we allow this and see how much of an issue it is. We can revise the league rules later if this is an issue. Cheating note: clever coding could send signals via specific troop movements and allow "backdoor communication"; this should be against the rules from the beginning. Team B can see that C is attacking A and decide not to target C until A is vanquished, but a temporary alliance with C would be cheating. Suspect we *will* need to address this at some point as there would be dominant strategy of "teaming up" early.

Q10 - krobots (a nod to the lineage from crobots with my standard `k` naming)
