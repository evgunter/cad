---
id: an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses
kind: issue
title: An imported edge between two surfaces whose section the C5 table does not build refuses not-yet-supported
status: open
opened: 2026-11-18
priority: P2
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

## A hole in a lofted or swept wall is read (2026-12-26)

An edge between a spline wall and a cylinder, a cone, a sphere or a torus is
the one branch of their section through the printed middle
(`round_against_wall`, `crates/step-import/src/build.rs`), or the wall's own
side where it runs along one. Held by
`crates/step-import/tests/a_drilled_spline_wall_reads_back.rs`.

Such an edge and its built one cover each other, as every edge does
(`cover_each_other`). Of a loop split into a long and a short arc, a print that
steps back at the long one's middle refuses, and is not built as the short one
(`build::tests::a_split_hole_in_a_spline_wall_is_its_two_arcs_and_neither_the_other`).

The circle between two bands of one cylinder, which names this row too, asks
for no section and has a row of its own:
`two-bands-of-one-round-wall-refuse-at-the-circle-between-them`.
