---
id: a-vertex-only-a-spline-wall-fixes-refuses-not-yet-supported
kind: issue
title: A vertex only a spline wall's root fixes refuses not-yet-supported
status: open
opened: 2026-11-18
priority: P2
cost: M
---


Found by `importgate/build` (PR 7128), the fix pass's ruling m1.

## What is left (2026-12-27, PR 11743)

Where every root asked at a vertex is one that `topo::root_along` does not
solve, the build reads the crossing of a surface around the vertex with a
carrier through it (`topo::crossing_along`, `crossed` in
`crates/step-import/src/build.rs`), and takes it where it is proved within the
run's ε of **every** surface that meets there. The holes over a loft's edge and
through several walls, below, come back
(`crates/step-import/tests/a_drilled_spline_wall_reads_back.rs`). Two cases
still refuse and name this row:

- a crossing that is not proved within ε of every surface around it. A fitted
  section stands up to ε off its own two walls, and where the third surface
  crosses it at a small angle the crossing is farther from them than that;
- a vertex beside which no crossing is read. The two-cylinder unit row below is
  one.

No body in the draw of PR 11743 refuses here.

## What it was

The build fixes a vertex its description fixes by a root of a surface
around it along a built carrier through it (`rooted` in
`crates/step-import/src/build.rs`, through `topo::root_along`). Two
roots have no construction:

- a spline wall's root along any carrier: the wall has no implicit form,
  so Newton reads a sine that is no number (`CornerVerdict::Graze` with a
  NaN sine);
- any surface but a plane along a spline carrier
  (`CornerVerdict::Unsupported`).

Where every root asked at a vertex is one of these, the vertex refuses
`StepImportError::NotYetSupported` naming this row (`ROOT_LANE`) rather
than taking its printed point's foot. The unit row
`build::tests::a_vertex_only_unsupported_roots_fix_refuses_naming_the_root_lane`
is a wall meeting two cylinders. No file of the committed corpus reaches
it at PR 7128's head. The conic quarter torus's knot-split corner did
before the build read it as an end of a wall's whole iso (`iso_end`).

A corner that is an end of a wall's side carried on its line is placed at
that end (`straight_iso_end`), as one on a spline side is by `iso_end`.

## What would close it

A vertex read as the common point of all the surfaces around it, where one
carrier's crossing is not proved within ε of each. **Done when** the vertex of
`build::tests::a_vertex_on_a_fitted_section_is_proved_on_every_surface_around_it`
that refuses comes back, proved on each.

## Met once by our own bodies (2026-12-26)

The STEP round-trip survey met the second kind of root at ε 1e-9 on one body: a
moved surface's root along a spline edge (`holes`, seed 2, case 21).

## A hole over a loft's corner edge (2026-12-26)

Priority P0, since the kernel makes these. A drill that crosses the edge
between two spline walls of a loft leaves vertices where the loft's own
spline edge meets the drill's cylinder, cone or sphere, and the second kind
above is the only root there is. No such file gets this far on main: the
edge between the drill and the wall refuses first
(`an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses`). With that
edge read by a scratch build, 4 of the 16 drawn bodies that reached the
import refused here (lofts and sweeps less one drill, ε 1e-9). They were
drills over a wall's edge and holes through more than one wall.
