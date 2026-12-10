---
id: main-red-the-dies-two-pips-moved-into-a-neighbour-refuse-at-a-hole-loop-on-the-boundary
kind: issue
title: Main red: the die's pips moved into a neighbour refuse at member 5's fold, every vertex of a hole loop on the piece's boundary
status: closed
closed: 2026-12-10
opened: 2026-11-28
---


Red on main at `0eb5971c29` (`editor-core`'s full suite with the slow
set, CI's profile, run locally by the refute-first lane; red on that
lane's head too, which does not reach it):
`the_tours_die_with_two_pips_run_together_builds::each_pip_moved_into_its_neighbour_builds_its_union_and_meets_a_fillets_door`
(`crates/editor-core/tests/the_tours_die_with_two_pips_run_together_builds.rs`).

The payload, at `#129:767741f704e8ebe6 = 0.5800000000000001`: "the
pips' union builds and names: the fold refused at the step that folds
in member 5 (read 12cdcd2e6d62): the Boolean op refused: the operands'
sections could not be joined: every vertex of a hole loop lies on the
boundary of the piece being divided off, so which piece holds it
cannot be decided." No open row names the test (searched `work/` for
its file and function names). The raising site is not traced.
(boxfinish/refute-first)

## Closed

Nightly 47756289266 (2026-12-07): `editor-core::all the_tours_die_with_two_pips_run_together_builds::each_pip_moved_into_its_neighbour_builds_its_union_and_meets_a_fillets_door` PASS at the default ε (job 146462502693), 1e-12 (job 146462502753) and 1e-6 (job 146462502802). It passes because it is pinned red at every ε row (`crates/editor-core/tests/the_tours_die_with_two_pips_run_together_builds.rs:72-85`, commits `824e810240`/`c39f089c1f`, PR 8085), and the fix is owned by the open row `work/lathe/the-tours-die-with-a-pip-run-into-its-neighbour-refuses-its-fold-at-member-five-since-7414.md`, which traced the red to PR 7414. This row duplicates that one.
