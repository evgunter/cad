---
id: props-names-a-horns-cusp-copy-off-the-arriving-meridian-beside-the-stored-lift
kind: issue
title: props names which copy of a horn's cusp a loop passes off the arriving meridian's direction, beside the stored lift that holds it
status: open
opened: 2026-12-10
priority: P1
cost: M
refs: [the-mesh-names-a-horns-cusp-copy-off-a-chord-point-beside-the-stored-lift]
---


Filed by TESSLIE (`tesslie/horn-cusp-copy`), split off the props half of
`work/tesslie/the-mesh-names-a-horns-cusp-copy-off-a-chord-point-beside-the-stored-lift.md`,
on SPIRICARM's slate because the torus sheet lanes of
`crates/geom-brep/src/props/curved.rs` are SPIRICARM's. The mesh half
landed on that branch: `topo::chart::Chart::poles` now lists a horn's
cusp at both copies, `v = ±π`, and the mesh's rows read the copy off
each vertex's lifted `v`.

## What

`geom_brep::props::curved`'s `sheet_apex_jumps` decides which apex a
loop passes at a junction between two meridians from the arriving
meridian's direction up the tube (`TorusPiece::rising`, set in
`torus_chart` from `torus_meridian_orient` and the edge's `forward`) and
lands the jump at `apex_tube_angle(major, minor, rising)`. On a lemon or
an apple the two apexes are distinct points, so `rising` reads the
geometry. On a horn they are one cusp, and which copy a face reaches is
the face's: topo decides it once, off the joint's chart ends
(`pcurves::decision`'s `face_above` and `apex_side`, metred
`pcurve_sheet_apex_copy`), and the stored lift (`Body::loop_lift`)
holds it.

`sheet_tip_closure` names an apex the same way: its `up` is read off
the closing rim's direction and the face's side (`ApexSide`), and its
tip and its `(sin v, cos v)` follow from that. On a horn, that `up` is
again the copy of the cusp, so any repair here covers both readers.

## Why it agrees today, and why it is still a second reading

Measured on `tesslie/horn-cusp-copy` (2026-12-10): the bodies that mesh
a horn face in the suites are the needle and lower needle (full and
part way), the horn's circle in quarters part way, and the
conical-ended football's near-horn rows; every horn face's lifted `v`
lies in `[−π, π]` and none passes either copy. The two readings cannot
part on a valid body: topo names a sheet's images in `[−v*, v*]`
(`geom::Window::Sheet`), validation refuses an apex inside an edge
(`ValidationError::ChartSingularityNotAVertex { lies: InsideEdge }`),
and topo refuses a face crossing the cusp (`SingularMiss::CuspCrossed`).
So `rising` and the lift agree by construction, as the needle rows'
exact volumes show. It is still the same fact read twice.

## The fork (why this row is `design: true`)

`geom-brep` sits below `topo`, so props cannot call `Body::loop_lift`.
Viable answers, none chosen:
1. `topo::props::run_edges` reads the lift and hands each junction's
   apex copy on the `LoopEdge` (a new field; `LoopEdge::hand_built`
   loops would state it or leave it unread).
2. The topo caller passes the lifted chain to the sheet arm alone.
3. Rule that the arriving meridian's direction IS the carrier's own
   reading of the copy, named in the same window the lift's image is
   (so not a second derivation), and pin the agreement with a row at
   the lower needle and the needle.

1 and 2 change props' input for one arm on one surface; 3 is a ruling.

## Re-banded P1, no design question (2026-12-12)

From the TESSLIE review of PR 8837. The row's own finding is the same
fact read twice: two implementations of one logic, which is P1. The
answer is already given by the parent row
(`work/tesslie/the-mesh-names-a-horns-cusp-copy-off-a-chord-point-beside-the-stored-lift.md`):
topo hands props the copy it decided. Options 1 and 2 above are two
ways to plumb that one answer, and the implementer picks between them.
Option 3 would close the row as not a defect, and both the filing lane
and the reviewer read the two readings as a second derivation, so it
is not taken.
