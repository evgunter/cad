---
id: an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses
kind: issue
title: An imported edge between two surfaces whose section the C5 table does not build refuses not-yet-supported
status: open
opened: 2026-11-18
priority: P1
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

## Third-party files (2026-12-23)

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused. Two reach this refusal:

- `20sffactory/community_robot_arm` @ `6c2f57390f01`, `CAD Files/toolheads_stl/28byj_cover_by_woutervanschaik/Cap.stp` (Autodesk Inventor 2019; CC-BY-4.0; sha256 `2e391e6e7740`)
- `svalinn/parastell` @ `de7d2978ff31`, `tests/files_for_tests/magnet_geom.step` (; MIT; sha256 `71c68f8f9f00`)

## An opened cup with rounded corners does not read back (2026-12-24)

Our own export reaches it. A drafted cup with rounded corners, opened at its
mouth, has a square end over each rounded corner. That end is a rational patch
between the corner's cylinder and the cavity's (`crates/topo/src/square_end.rs`).
The file writes, and reading it refuses at the edge between the patch (a
rational B-spline surface) and a cylinder. The same cup opened by the earlier
rim, flat in the mouth's plane, read back.

The cup: 60 × 40 mm at the mouth, 30 mm deep, walls 60 mm apart drafted by 5
degrees and the other pair by two thirds of that slope, 4 mm corners, opened at
2 mm (`crates/sweep/tests/an_opened_face_is_no_wall.rs`,
`a_rounded_cup_that_widens_opens`, builds it). The edge is one side of the
patch's own domain, so its place on the patch needs no section to be solved.
No other program's reader was tried on the file.
