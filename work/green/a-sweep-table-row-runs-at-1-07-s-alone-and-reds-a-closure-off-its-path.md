---
id: a-sweep-table-row-runs-at-1-07-s-alone-and-reds-a-closure-off-its-path
kind: issue
title: sweep's an_arc_verbs_loop_read_as_a_table_over_a_box_reaches_its_pinned_stage costs 1.067 s alone and reds the closure of a PR that does not touch it
status: closed
opened: 2026-12-11
priority: P4
cost: E
closed: 2026-12-11
---


Filed by the ONEROUND orchestrator, 2026-12-11, from PR 8277's closure
(run 48851799070, job 150218914938, head `94d516f1f2`: a comment in
`crates/topo/src/null.rs` and one row of `docs/DESIGN-FORK-LOG.md` on
top of main as of that day).

`sweep::all a_sweep_keeps_the_frame_it_is_handed::an_arc_verbs_loop_read_as_a_table_over_a_box_reaches_its_pinned_stage`
is in the fast set and the closure's step "test (default eps, the
closure less the seeds; a fast-set test costing 1 s alone fails it)"
fails on it: "costs 1.067 s (fastest alone 1.067 s on a runner at 1.000x
the median one; 1.068, 1.067, 1.069 s alone, 1.491 s in the parallel
pass)". Every test passed (8698 of 8698). The row was added on
2026-12-05 (`cb438b1342`) and last edited on 2026-12-06 (`73c8d0d869`);
no row under `work/` and no entry of `.config/nextest.toml` names it.

The fix as the standing rule has it
(`docs/prompts/implementer-discipline.md`, "A fast-set test costs under
0.25 s"): the row goes in the `ci` profile's slow set, or is made
cheaper. Not done here: the PR that met it is a text PR.

## Closed (2026-12-11)

Main moved the row to the slow set in `ef60f61761` (`.config/nextest.toml`); two ONEROUND lanes whose first runs were red on it (PRs 8986 and 8987) went green on the next head with no change of their own. Closed by the ONEROUND orchestrator, who filed it.
