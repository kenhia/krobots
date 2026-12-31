# 017 · First preseason plan

[Ken] 30 December 2026, work item 5722, proposal 5723.

> Agreed. Ship sprint 016, then let's plan our first preseason with all six two-team matchups and all four three-team combinations.

[Pharos](016-heavy-beams.md) completed the four-team field. This sprint
plans the games and checks the [schedule](planning/preseason-01.csv)
without playing them. The [plan](planning/preseason-01.md) separates
Ken's choice of matchups from the proposed scale and analysis.
The scoring question in work item 5677 stays open until we have data.

## Council review

Fable proposed starting with three passes and comparing each pair
with both possible third teams. Codex proposed six passes to rotate
entrant numbers while keeping pair replays compatible with the viewer.
The review exposed a reporting trap. If the reader treats the first
numeric entrant as the first team in a fixture name, a swap can
reverse the result even while every total and replay still checks out.

The revised proposal starts with three passes. The next three depend
on record integrity and version continuity. Changes between matches
are welcome. Keep the results separate when the build or any team
changes. The plan includes a swapped-ID example to test the eventual
score reader before play.

## Schedule checks

We generated the expected pairs and trios independently from the four
teams, checked the names and development seed list, then expanded each
row into all ordered gate assignments without simulating a game.

- Each opening fixture uses every available ID for every participant
  across three passes. In a single pass every team gets each trio ID
  once and both pair IDs at least once.
- The complete schedule contains 60 unique pass and fixture combinations
  and 360 games. Each team appears at each gate 36 times per format.
  The 36 distinct fixture orders comprise 12 pair and 24 trio orders.
- A synthetic check using the first two LP rows kept Longwatch's
  margin at +30 when the IDs and scores swapped and rejected an
  inconsistent header. The plan does not implement a batch runner.
