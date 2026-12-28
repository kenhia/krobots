# krobots-scout

The fixed controller every XS spec scout runs: `scout-2`. The simulator
builds it for each XS spec scout whatever the team's program, and a team's
factory is never asked for one. A team steers its scouts only through the
coach's `ScoutOrder`s: `GoTo { point, keep_away }` and `Recall`.

- **What it does:** [`SPECIFICATION.md`](SPECIFICATION.md), the published
  specification. It is the contract: where this source and that text
  differ, the source has a defect.
- **The source:** `src/lib.rs` is the order of work (§3, §8) and the
  declared state (§9); `world.rs` what it plans around (§4), `grid.rs` the
  navigation grid (§5), `plan.rs` choosing where to go (§6) with the
  caches of §9, and `motion.rs` the movement command (§7).

Like a team's code, it depends on `krobots-api` alone and sees exactly the
`View` a team-written controller sees.
