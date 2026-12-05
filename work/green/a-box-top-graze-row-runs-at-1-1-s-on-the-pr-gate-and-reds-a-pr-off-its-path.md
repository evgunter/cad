---
id: a-box-top-graze-row-runs-at-1-1-s-on-the-pr-gate-and-reds-a-pr-off-its-path
kind: issue
title: sweep's a_box_face_ending_inside_the_wall_builds_every_op_at_its_closed_form ran 1.10 s against the fast set's 1.0 s bar on a hosted runner and redded a PR that changes no source
status: closed
opened: 2026-12-01
closed: 2026-12-04
refs: [the-one-second-bar-reds-prs-off-their-path-several-times-a-day]
---


## Finding

From GERM `[sizes]` S6 (PR 7999, 2026-12-01). On head `3142e5b210`
(main `0acca4242` merged in), CI run 46652933394, `test (kernel)`
failed at the fast-set time bar with that row passing:

`sweep::all a_cylinder_resting_on_a_box_top_grazes_along_a_line::a_box_face_ending_inside_the_wall_builds_every_op_at_its_closed_form`
(`crates/sweep/tests/a_cylinder_resting_on_a_box_top_grazes_along_a_line.rs`)
cost 1.100 s alone (1.108, 1.105, 1.100 s over three passes; 2.083 s in
the parallel pass) against the bar "any fast-set test: 1.0 s".

**Not the PR's change.** The PR's source diff is one comment in
`crates/sweep/src/blend/battery.rs`, one new row in
`crates/sweep/tests/conic_sizes_are_decided.rs` and
the `[sizes]` build spec (`docs/GERM-SIZES-BUILD-SPEC.md`, deleted when its last stage merged; read it at `358240c112`). The run on the PR's previous head
(`4f14a979cb`, run 46643632178) was green, and the merge between the
two heads moves no file under any crate's `src`. Three passes alone
within 1% of one another say the row is slow on that runner, not
noisy. Whether it crossed the bar on a commit of main or on the runner
drawn is not traced.

Its sibling in the same file,
`a_box_past_both_rims_builds_every_op_at_its_closed_form`, is in the
slow set already (`.config/nextest.toml`).

The class is
`the-one-second-bar-reds-prs-off-their-path-several-times-a-day`.

## What is needed

Move the row to the slow set, or make it faster.

## Timed alone on PR 7985's head and its merge base (2026-12-04)

PR 7985's hosted `test (kernel)` job 145235225458 read it at 1.017 s
scaled (1.246 s alone). Timed alone, three runs each, on that PR's head
`8be908a119` and on its merge base with main `6bdd724c44`, in the gate's
build env (`CARGO_PROFILE_TEST_OPT_LEVEL=1`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`,
debug line-tables-only, strip debuginfo, LTO off), on a glibc 2.39
container:

`cargo nextest run -p sweep --test all --ignore-default-filter -E 'test(=a_cylinder_resting_on_a_box_top_grazes_along_a_line::a_box_face_ending_inside_the_wall_builds_every_op_at_its_closed_form)'`

- head: 1.245, 1.491, 1.224 s (median 1.245 s)
- base: 1.258, 1.225, 1.261 s (median 1.258 s)

The same cost on both, so that PR (the belly's `hypot` on the pinned
`libm`) does not move it: it is this row's drift, read off a PR that
does not touch its path.

## Closed (2026-12-04)

Fixed by `embedcorner/confirm-reads-sides` (PR 8222), which moved the
row to the slow set (`.config/nextest.toml`'s `ci` filter) after it ran
1.05 s on that PR's gate. Timed locally there with the PR's change on
and off, 4.85 s and 4.80 s in dev: the cost is the row's own, not the
PR's.
