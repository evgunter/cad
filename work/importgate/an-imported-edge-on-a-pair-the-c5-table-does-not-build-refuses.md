---
id: an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses
kind: issue
title: An imported edge between two surfaces whose section the C5 table does not build refuses not-yet-supported
status: open
opened: 2026-11-18
priority: P0
cost: H
---



Found by `importgate/build` (PR 7128).

## What

The build constructs an edge's carrier between two distinct surfaces
through `topo::section_near` (the C5 closed forms: a plane against any
quadric, cone × coaxial cylinder, sphere or torus) and, for the other
pairs, the pair section's classified-and-carried component
(`geom_brep::pair_section`). A pair neither serves, or a section that
answers a verdict the build reads no carrier from (closed, no branch, no
component through the printed middle), refuses
`StepImportError::NotYetSupported` naming this row (`SECTION_LANE` in
`crates/step-import/src/build.rs`). No file of the committed corpus
reaches it at PR 7128's head; the coaxial cone × torus arm
(`geom_brep::cone_torus_section`) was added there because the demo
tour's five-wall sleeve did.

## What would close it

A section construction for each pair a file states that the kernel does
not build: the C5 table's arms and the general rung's carry for the
pairs it leaves.

An edge that is a piece of a side two spline walls share asks for no
section: it is the wall's own iso (`side_piece`), and no longer comes here.

## Third-party files (2026-12-23)

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused. Two reach this refusal:

- `20sffactory/community_robot_arm` @ `6c2f57390f01`, `CAD Files/toolheads_stl/28byj_cover_by_woutervanschaik/Cap.stp` (Autodesk Inventor 2019; CC-BY-4.0; sha256 `2e391e6e7740`)
- `svalinn/parastell` @ `de7d2978ff31`, `tests/files_for_tests/magnet_geom.step` (; MIT; sha256 `71c68f8f9f00`)

## A hole in a lofted or swept wall (2026-12-26)

The STEP round-trip survey met the pair of a spline wall with a quadric on 14
of its bodies at ε 1e-9: a spline wall against a cylinder 9 times, a cone twice
and a torus twice, and the tour's teapot vessel, a sphere against a spline
wall. The kernel cuts each natively. The survey's are lofts and
sweeps less a drill (a straight, countersunk or rounded one) that enters by a
spline wall. A hole in a lofted wall is ordinary, so the band is P0. A plane against a spline wall, and
two spline walls, come back.

The circle between two bands of one cylinder, which names this row too, asks
for no section and has a row of its own:
`two-bands-of-one-round-wall-refuse-at-the-circle-between-them`.
