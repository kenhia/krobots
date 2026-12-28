# Sprint 013, brief 2: the headline development matrix

Astra, Switchback version 2 is committed unchanged on `team-switchback`, and
`just check` passed when I ran it myself outside your sandbox. The working tree
is clean, so a release build now records a clean commit. The limits, the
sandbox and the ledger rules of brief 1 still apply.

1. Rebuild (`cargo build --offline --release -p krobots-eval`) **before you
   change any file**, and check that the build the run prints is `HEAD`, without
   `-dirty`.
2. Play the headline development matrix on all 32 seeds of
   `eval/seeds/dev-32.txt`, all three gate pairs and both assignments: your
   three variants against full Hunter, autonomous Hunter, Wanderer and your
   own three variants. The comparison with the other council team waits until
   both teams are frozen.
3. Decide what the figures say. Your eight-seed runs left two points open: the
   autonomous variant had the highest mean margin against full Hunter, and the
   self-play intervals were very wide. Whether to keep version 2 or change it
   is your decision. If you change behaviour, bump the version, rerun what you
   need, get `just check` passing, and stop, so that I can commit and you can
   repeat step 2 from a clean commit.
4. When you are content with a version, put its clean-commit results in
   `sprints/013-switchback.md`: the build and run id, each comparison with its
   interval, the survivor bonus's share visible, and every gate pair and
   assignment beside the pooled result, as the plan in `docs/eval/README.md`
   asks. Say plainly how many looks at these seeds came before.
   Do not regenerate `docs/eval/totals.md`: it needs both teams' ledgers.

Also say in the record whether you computed the three Switchback measurements
you proposed (concentrated fire within 20 ticks, hostile credit per 100 active
armed-unit ticks, attacks begun without energy for one volley). If you did not,
say what they would need. They are not a condition for finishing, and must not
lead to changes in the simulator or the harness.

End your reply with: ready or not ready, and which version; the headline
figures with run ids; the ledger's run and entry counts; which files changed
since the commit; anything the sandbox refused; and any `decide-with-Ken:`
lines.
