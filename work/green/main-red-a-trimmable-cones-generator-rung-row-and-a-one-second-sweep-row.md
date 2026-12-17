---
id: main-red-a-trimmable-cones-generator-rung-row-and-a-one-second-sweep-row
kind: issue
title: Main red: topo's trimmable-cone generator-rung row fails at 07c226b2, and sweep's no-record-between-bodies row costs 1.12 s over the fast-set bar
status: closed
closed: 2026-12-10
opened: 2026-12-01
---


Found by ONEHOME's `onehome/circle-held-frames-sweep` lane (PR 7959), on its
`test (kernel)` job (head `175c20bf`, merged with main `07c226b2`). That diff
touches only `crates/sweep/src/blend/{arms,surgery}.rs` and a gate table.

1. **Red on main.** `topo`
   `solid_contain::partial_rows::a_trimmable_cones_generator_rung_is_levered_over_its_balls_run`
   panics at `crates/topo/src/solid_contain/partial_rows.rs:225`, "the lead
   decides over the run, and the crossings read". Reproduced locally on a
   clean `origin/main` worktree at `07c226b2`. The row and its file last
   moved in `5a68176eb9` / `130705daf9`, merged in `d1a768ff28` (#7628,
   `oneround/sizes-from-geometry`, 2026-11-30). Not bisected.
2. **Over the fast-set bar on main.** `sweep::all
   bodies_that_touch_nowhere_hold_no_record::no_record_between_bodies_that_touch_nowhere_is_held`
   costs 1.119 s alone on the hosted runner, against the 1.0 s bar every
   fast-set test has (`check-fast-set-times`). It is not in 7959's diff, and
   locally it costs the same on `origin/main` (5.8 s at the `ci` profile)
   and on the branch (5.6 s). Owed: make it faster, or give it a slow-set
   entry.

**Item 1 is fixed on main (ONEROUND orchestrator, 2026-12-01).** PR 7968
(`875bd2f827`, 05:06Z) re-posed the row over the lever main has; cause and fix
are on the closed row
`main-red-the-trimmable-cones-generator-rung-row-reads-a-lead-main-re-levered`.
Item 2 stands.

**More measurements (ONEHOME frames lane, 2026-12-01).** The same row on
two more hosted kernel jobs: PR 7952 (job 142333200734), 1.045, 1.050,
1.041 s alone and 1.556 s in the parallel pass; PR 7659 (job
142410693341, head `aed8961896`), 1.150, 1.155, 1.153 s alone and 1.881 s
in the parallel pass. The row arrived with PR 7124's merge `f767b3f1e9`
and was over the bar on each of these runs.

## Closed

Nightly 47756289266 (2026-12-07): item 1, `topo solid_contain::partial_rows::a_trimmable_cones_generator_rung_is_levered_over_its_balls_run`, PASS at the default ε (job 146462502664), 1e-12 (job 146462502770) and 1e-6 (job 146462502802). PR 7968 fixed it. Item 2, `sweep::all bodies_that_touch_nowhere_hold_no_record::no_record_between_bodies_that_touch_nowhere_is_held`, is in the slow set (`.config/nextest.toml:761, 948`, commit `c79fd72cd0`, PR 7929), so the fast-set bar no longer applies to it. It PASS at all three ε rows (jobs 146462502664, 146462502753, 146462502802).
