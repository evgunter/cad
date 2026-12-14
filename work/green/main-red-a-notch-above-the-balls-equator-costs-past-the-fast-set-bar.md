---
id: main-red-a-notch-above-the-balls-equator-costs-past-the-fast-set-bar
kind: issue
title: main red: a fast-set notch-above-the-ball's-equator row costs 2.6 s on the gate's runner
status: closed
closed: 2026-12-10
opened: 2026-12-02
priority: P2
cost: E
---


Filed by GERM's S3c lane (`germ/sizes-s3c`, PR 8043).

## Measured

PR 8043's `test (kernel)` job (head `5ae8f1fba`, job 143713106769) failed
the fast-set cost bar on
`sweep::all a_coaxial_kiss_along_a_circle::a_notch_above_the_balls_equator_subtracts_through_the_nary_fold`:
2.753, 2.663 and 2.657 s alone, 3.984 s in the parallel pass, against the
1.0 s bar every fast-set test meets. The row is not in `.config/nextest.toml`'s
slow set; its siblings in `crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs`
are.

It is main's, not the PR's: the row reads no spindle sheet, and in a debug
build here it runs alone in 20.4 s on `origin/main` (`6a24b174a`) and
20.8 s on the PR's head. The PR gate reaches it only because the PR
touches `sweep`.

## Owed

Move it to the slow set beside its siblings, or make it faster.

## A second row at the bar

On PR 8043's next hosted run (head `1de3a1166`, job 143818800643), the cost bar
named
`sweep::all a_cylinder_resting_on_a_box_top_grazes_along_a_line::a_box_face_ending_inside_the_wall_builds_every_op_at_its_closed_form`:
1.069, 1.065 and 1.063 s alone. On the run before (`5ae8f1fba`) it read
0.656 s, under its bar, so it sits at the bar on the hosted runner and
crosses it run to run. It reads no spindle sheet: its file names none.

## Closed

Both rows are in the slow set, so the fast-set bar no longer applies to them. `a_coaxial_kiss_along_a_circle::a_notch_above_the_balls_equator_subtracts_through_the_nary_fold` is at `.config/nextest.toml:746, 942` (commit `013ec22a14`, PR 8040). `a_cylinder_resting_on_a_box_top_grazes_along_a_line::a_box_face_ending_inside_the_wall_builds_every_op_at_its_closed_form` is at `:1339` (PR 8222). Nightly 47756289266 (2026-12-07): both PASS at the default ε (jobs 146462502664, 146462502693), 1e-12 (jobs 146462502688, 146462502770) and 1e-6 (job 146462502802).
