---
id: main-red-the-shallow-arc-grid-census-and-a-predicate-literal-on-f6c5a0733d
kind: issue
title: Main red at f6c5a0733d: the shallow-arc grid census fails at every eps row's pin, and predicate_name_coverage reads a literal in curve_pair/on_surface.rs that no crate decides
status: closed
opened: 2026-12-01
priority: P1
cost: M
closed: 2026-12-03
pr: 8086
---


## Finding

Sighted by EMBED's landing verification on 2026-12-01, on bare
`origin/main` `f6c5a0733d` in its own worktree and target directory
(`cargo nextest run --profile ci --ignore-default-filter`, 60 s kill),
while it separated main's reds from its landing's. Neither is filed
elsewhere under its test's name. Not traced: which merge turned each
red was not looked for.

- `sweep::all shallow_arc_extrude_grid_interval::the_shallow_arc_grid_census_is_mains_at_every_eps_row`
  fails in 2.5 s. The panic text is the same on main and on EMBED's
  landing branch, so the census this row pins moved on main.
- `predicate_name_coverage` fails in 73 s (it needs a kill longer than
  60 s to finish). Its first line names
  `crates/geom-brep/src/curve_pair/on_surface.rs` (near line 1462),
  `on_surface_circle_frame`: "a predicate literal no crate decides".
  On a main of about three hours earlier the same test's first line
  named a topo test literal instead (BOXFINISH's row
  `main-red-predicate-name-coverage-reads-three-topo-test-literals-no-crate-decides`),
  so this literal is a later arrival.

Both are slow-set rows, which a PR's gate runs only where the diff
names them; the nightly is where they show.

## What a fix needs

Run each alone on main's tip first: main has moved since, with more
conic-pair work in `geom-brep`'s `curve_pair`. If the census row is
still red, say whether the moved counts are right (then re-pin and say
what moved) or a regression. For the literal, either a crate decides
it or the name is not a predicate literal.

(EMBED orchestrator)

## Closed (GREEN, lane `green-p1-batch-a`, PR 8086)

- **The shallow-arc grid census** is held. At the default ε it reads
  `(54, 6, 0, 0)` against `(51, 6, 3, 0)` (GREEN's probe run 47051226843):
  three extrudes it counted as refused now certify, and 1e-6 passes. The
  row is `test_utils::pinned_red::row` at 1e-9 on that census, and at 1e-12
  on `(28, 21, 11, 0)` (probe run 47094980035). The re-pin
  with its cause is filed on STRUT, an owner of the extrude, P2 (the move
  is toward building more):
  `the-shallow-arc-grid-certifies-three-extrudes-it-refused-at-the-default-eps` (`docs/doc-ledger/strut-leaves-the-tracker.md`).
- **`on_surface_circle_frame`** is listed, not held. It is decided through
  `geom_core::RigidMotion::from_axis_and_reference`, which hands its site
  to the unit-vector and residual doors. The census could not see through
  that forwarder, so geom-brep's roster now declares it a `Call` carrier
  (`crates/geom-brep/tests/recourse_roster.rs`), and the literal at the
  call is read as decided. The same coverage run named two newer literals,
  `bool_factored_in_bisector` (topo's `FACTORED_IN_BISECTOR`, now a
  declared Const carrier) and `curve_face_pose_meridian` (already read on
  main through `circle_torus_shape_as`).

  A later probe (run 47089951975) named two more literals. One is
  `spline_composite_root_on`, the composite walk's `ROOT_ON`: geom-brep's
  roster now declares it and the walk's and line × patch reader's other
  consts (`AT_CREASE`, `STRETCH`, `NARROW`, `WINDING`), which that roster's
  own row also reported. The other, `curve_face_pose_meridian`, is named at
  `circle_torus_shape_as`, a declared carrier.

  `curve_face_pose_meridian` was still red on the last probe, so the
  coverage test is pinned red at every ε row on that one line. It is filed
  on GERM:
  `work/germ/the-coverage-cannot-read-curve-face-pose-meridian-as-decided`
  (P2).
