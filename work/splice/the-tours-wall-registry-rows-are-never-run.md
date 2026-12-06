---
id: the-tours-wall-registry-rows-are-never-run
kind: issue
title: the tour's walls::tests rows (the umbrella's blocked_on against CURVED_JOIN_STOPS) are compiled out: the lib is test = false
status: closed
opened: 2026-12-02
priority: P2
cost: C
closed: 2026-12-04
---


Filed by TESSLANE's unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(branch `tesslane/projected-spline-trims`), which retired teapot wall 2 and
went to run the row that holds the registry to the umbrella.

## What

`demos/tour/src/walls.rs` carries two rows in `mod tests`:
`the_umbrella_waits_on_every_join_stop` (the rows `CURVED_JOIN_STOPS` names
are exactly `work/splice/curved-demo-joins-build.md`'s `blocked_on`) and
`each_join_wall_has_one_entry_and_a_stop`. `demos/tour/Cargo.toml` sets
`[lib] test = false`, and `walls.rs` is not mounted by `tests/all.rs`, so no
`cargo test` or `cargo nextest` run of the tour builds them.

## Measured (2026-12-02)

`cd demos/tour && cargo nextest run --cargo-profile ci-tour -E 'test(the_umbrella_waits_on_every_join_stop) | test(every_teapot_wall_is_attempted_by_the_suite)'`
starts one test, the teapot's; the filter's other name matches nothing. No
workflow or gate script names the row or runs the tour's lib tests (grep of
`.github/workflows` and `scripts/`). The relation was checked by hand for
that branch's change (the two sets are equal after wall 2's entry left
both).

Not checked: whether another harness outside the repo's scripts runs it.

## What a fix owes

The two rows where a tour run executes them (mounted under `tests/`, or the
lib's tests enabled), and a run that shows them in the PASS list.

## Closed (2026-12-04)

Main has since mounted the check as a suite that runs (commit `b98a36e9458`: `demos/tour/tests/walls.rs`, `walls::the_umbrella_waits_on_every_join_stop`), which is what this row asked. It ran on hosted CI against `tesslane/projected-spline-trims` at `a26df9cfeb` and was red there, rightly: that branch's merge of main had left `cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm` in the umbrella's `blocked_on` after retiring teapot wall 3's mesh stop from `walls::CURVED_JOIN_STOPS`. The by-hand check this row records was made before that merge and not repeated after it.
