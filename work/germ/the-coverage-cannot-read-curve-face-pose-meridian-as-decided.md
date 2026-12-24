---
id: the-coverage-cannot-read-curve-face-pose-meridian-as-decided
kind: issue
title: predicate_name_coverage: meridian_rows.rs references curve_face_pose_meridian, which pose.rs decides as the fourth name of circle_torus_shape_as's tuple, and no census reads it as decided
status: closed
opened: 2026-12-03
closed: 2026-12-24
priority: P2
cost: E
---


Filed by GREEN (lane `green-p1-batch-a`, PR 8086) while closing GREEN's
coverage rows (`main-red-predicate-name-coverage-reads-shell-witness-test-tally`,
`main-red-the-shallow-arc-grid-census-and-a-predicate-literal-on-f6c5a0733d`).

## Measured

`test-utils::all predicate_name_coverage::every_deciding_crate_runs_a_roster_and_every_referenced_name_is_decided`
(slow set), GREEN's probe runs 47089951975 and 47099847072:

```
crates/geom-brep/src/curve_face/circle_torus/meridian_rows.rs:145: curve_face_pose_meridian — a predicate literal no crate decides
```

`curve_face::pose` decides the name as the fourth element of the tuple it
hands `circle_torus_shape_as`, which is a declared `Call` carrier of
geom-brep's roster. `curve_face/rows.rs`'s own roster lists
`pose.rs: circle_torus_shape_as: meridian` as an indirect site, so the
census does not take the tuple's later names as decided. The reference
dates from `a30e7a6390` (2026-11-20).

## Held by

`test_utils::pinned_red::row` at every ε row around the coverage test,
pinned to this line. While it holds, any newer unresolved literal is
hidden too.

## Done when

The name is read as decided: the census reads the carrier's whole tuple,
or the name goes through a declared const. Then the pin comes out.

P2: one test-only reference to a name the code does decide.

## Closed (2026-12-24, tracker clean-up): moot

The `predicate_name_coverage` test and the `curve_face_pose_meridian` literal it misread are both gone from the tree, and the pin with them.
