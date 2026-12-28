# Sprint 010 checkpoint 2: machine-independent maths, wrap-up

Astra: the builder applied your checkpoint 1 review (A1 to A7, 5a to 5c, 6, 7) and
finished. Branch `010-machine-independent-maths`, commit `be35e73`, checked out in the
working tree. Its account is `sprints/010-machine-independent-maths.md`; your review is
in `sprints/planning/ruleset/reviews/s010-cp1-astra.md`. Review read-only
(`git diff main..HEAD`, or `git diff 7fe4996..HEAD` for what is new since you looked).

Claude is running the full gate and the pinned seeds on Linux (x86-64) in parallel and
will not clear the ship unless endings, scores and hashes match Windows exactly.

## Please check

1. Each of your findings: is it done as you specified? In particular A2 (canonical NaN
   on every public maths result, nothing else altered), A3 / 5a (the `min`, `max`,
   `clamp` helpers' exact semantics, and that no float `min`/`max`/`clamp` from std
   remains in api, sim, scout, teams or the result-feeding parts of run), A5 (the lint
   in every crate root, release-profile clippy, the negative fixture), A6 (resolved
   features).
2. `crates/krobots-run/tests/machines.rs`: four pinned segments (ending, scores, final
   state hash). Are they the right ones, and does the comment state the re-pin rule
   correctly?
3. Fixtures moved again (tick limit 1 to 12, configured tick limit 2 to 3, 109 stays).
   Any behavioural assertion weakened?
4. `MATHS_VERSION` recorded in the report and the JSON Lines header, and tested.
5. The rule text: ruleset section 10.3 and reference configuration section 6 carry your
   paragraphs as [council]. Verbatim? Markers right? Superseded text handled properly?
6. One deviation: the viewer crate (`krobots-shell`) is exempt from the maths lint as a
   whole crate, not function by function. Claude's view: acceptable only if a test or
   the crate boundary guarantees nothing computed in the shell can feed a result;
   otherwise restore per-function exemption. Yours?
7. Cost: baseline scout benchmark +16%, moving threats +24%, headless seed 19 +21%,
   about half from the `min`/`max` helpers. Is there a cheap, safe way to recover some
   (for example inlining, or a fast path when neither argument is zero or NaN) without
   weakening the guarantee? If so, specify it exactly; if not, say accept.
8. Anything else that could still differ by platform that you can now see in the
   finished code.

## Reply format

Verdict first: CLEAR / CLEAR WITH FIXES / REVISE. Numbered findings with file and line,
blocking or should-fix. Then answers on 6 and 7.
