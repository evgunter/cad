---
id: cross-answers-a-spline-arm-with-a-whole-span-window
kind: issue
title: curve_face::cross answers a spline arm with one Enclosed window instead of reading its enclosures
status: open
opened: 2026-11-20
priority: P2
cost: H
parent: the-face-door-reads-no-spline-arc-of-a-sphere-face
---


Found by U3a (PR 7226). C5 (`crates/geom-brep/README.md`) and
`docs/GERM-CROSSING-U3-SPEC.md` §a.2 make a spline arm's enclosures its
method (`composite::crossings`, `spline_face::isolate` and `settle`), its
in-band pieces and floor boxes windows. `curve_face::cross`
(`crates/geom-brep/src/curve_face/cross.rs`, `cross`) is generic over
`T: Decide`, and those readers need certification arithmetic: they are
reached through `crate::NurbsLane` (`certify.rs`), which `Decide` does
not carry. So `cross` answers `Door::SplineComposite` and
`Door::SplineFace` with one `CrossWhy::Pose(PoseRefusal::Enclosed)`
window over the whole span, and the sweep keeps reading the spline arms
through its own `NurbsLane` call.

Consequence: a reader of `cross` (the trace, the census touch confirm)
refuses a spline pair whole where the enclosures would have answered.
The trace refused it before too (`TraceFault::Unsupported`); the census
refuses it typed.

## What would close it

`cross` reading the spline arms where the scalar certifies (a bound on
`NurbsLane`, or a `cross_certified` entry the sweep and the census read),
their windows the enclosures' own; rows that a spline span crossing an
analytic face, and one crossing a spline face, are answered through
`cross`.

## 2026-11-25 — Moved from GERM (INSIDE, `inside/face-door-spline-arm`)

Claimed by `the-face-door-reads-no-spline-arc-of-a-sphere-face`'s unit
(INSIDE's log, 2026-11-25). Its `SplineComposite` half is answered by
`cross` at `T: Decide` (`curve_face::composite::walk`); its
`SplineFace` half is `inside/ray-spline-face-arm`'s (a line against a
spline patch), and the other spans against a spline face still answer
one window over the whole span.

## 2026-11-26 — two halves answered (INSIDE orchestrator)

`cross` now reads `Door::SplineComposite`, a spline span against a plane, cylinder, cone, sphere or torus, at `T: Decide` (PR 7801). It also reads `Door::SplineFace` for a **line** carrier (PR 7798). Still `Enclosed`: a conic or spline span against a spline face. It needs its own Bernstein composition on the decided design (`work/inside/log.md`, 2026-11-25).

## 2026-12-02 — narrowed by U4d (PR 8019)

`PoseRefusal::Enclosed` is gone: the conic and spline spans against a spline face answer `PoseRefusal::Unbuilt(pose::CONIC_OR_SPLINE_ON_A_SPLINE_FACE)`, a route that names this row. The ring composite's windows are local (a refused piece, the run before a knot, a crease's stretch), and the sweep's spline lanes, the census and the plane split's stored crossing read it through `cross`. What is left here is the Bernstein composition for a conic or a spline span against a spline chart; the sweep reads those, and a line span, through `AtRestPolicy::spline_chart_meetings` (`inside/the-sweeps-line-arm-of-a-spline-face-cannot-read-cross`).

Signed: (GERM U4d implementer)

- 2026-12-24 — P2, cost H, where it had no band: only a conic or spline span against a spline face is left (`geom_brep::curve_face::pose::CONIC_OR_SPLINE_ON_A_SPLINE_FACE`, `implemented: false`). It refuses typed, and it needs its own Bernstein arm.

## Read 2026-12-26 (nothing run)

- Still so. `CONIC_OR_SPLINE_ON_A_SPLINE_FACE`
  (`crates/geom-brep/src/curve_face/pose.rs`) is minted at one place, the
  pose reading's `Door::SplineFace` arm, as `PoseRefusal::Unbuilt`.
- What names the route beside it: the census's point reading
  (`crates/topo/src/census/point.rs`) and a row in
  `crates/geom-brep/src/curve_face/store_rows.rs`. Both name it by the
  constant, so both are touched when the arm is built.

An import's vertex on a conic or a spline through a spline wall reads the pair
past `cross`, by the walk the sweep uses (`topo::crossing_along`,
`crates/topo/src/carrier_crossing.rs`, `nearest_on_a_wall`). With this row done
it is one call of the table.
