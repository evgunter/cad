---
id: a-wall-image-does-not-cross-a-closed-side-in-the-cover
kind: issue
title: A wall's image of a carrier does not cross a closed side in the chart's cover: a mid-span seam crossing refuses typed
status: review
priority: P1
opened: 2026-11-30
cost: H
branch: sectarms/image-crosses-the-seam
pr: 10162
---


Filed by the `sectarms/one-image-function` lane (PR 7537), from the
start-point decision (PR 7758, in
`work/sectarms/a-node-arcs-chord-misses-its-at-rest-chart-image.md`).

## What

The decision: "A seam is crossed in the cover: the image breaks where
the path crosses it, with its foot on the seam line, and the certificate
charges the seam's closure gap. An edge along a seam keeps C4's one
image and two joint elements."

That is not built. `geom_brep::carrier_image` enters the foot path at
the carrier's middle and follows it both ways; a carrier that passes a
side the wall closes across by more than the band is refused typed,
`ImageRefusal::ClosedSide { t }` ("crosses a closed side"), told apart
from a carrier that leaves the wall across an open side
(`ImageRefusal::OffWall`). Within the band of the seam the path is
pressed against it, as against any side, and the carrier is imaged from
the side it runs on; so is an arc that ends or starts on a seam, and an
edge along one, whose two chart points at the entry are one foot. Every
lane carries the crossing and its parameter
(`geom_brep::WallImageStop::ClosedSide`), ended "not yet".

The interim refusal is the sequencing PR 7758's body states, not a
change to the decision: README C2 states the cover as decided and the
refusal as what stands until it is built.

Why not in that PR, each a change outside the image function:

- `geom::NurbsSurface::project_from_seed` clamps every Newton step to
  the wall's knot rectangle, so a foot cannot be continued across a
  side; the cover needs the step wrapped where the wall closes
  (`crates/geom/src/surfaces/projection.rs`, "periodic wraparound is a
  designed absence until the periodic form exists").
- Limb 3's tube boxes are cut to the knot rectangle
  (`ssi::certify::probe_tube_chart`, README C2), so an edge across the
  seam refuses there. Limb 2 no longer stands in the way: it reads a closed
  channel in the cover and charges the closure gap at the seam
  (`tensor::SurfaceCertData::closed_in`), for an image that runs on past
  the seam in one piece.
- C4's principal window places an image in the cover; a `Pcurve::General`
  with a break at a seam is two pieces a period apart in the chart, which
  the fitted pcurve door's composite reads as a jump. The unbroken image,
  run on in the cover, is one it reads.

`spline_pair_arc_rim::a_closed_ring_reads_the_arc_its_rim_lies_on` and
`carrier_image_rows::the_foot_path_reads_a_closed_walls_seam_from_the_side_it_runs_on`
pin the refusal.

## Done when

A carrier across a closed wall's seam mid-span has an image: broken at
the crossing with its foot on the seam line, placed in C4's principal
window, its certificate charging the closure gap, with rows for a
crossing at the span's middle and off it, and an edge along the seam
keeping C4's one image and two joint elements.

- 2026-12-23 — P1, unbanded until now: a design page marks this as *Not
  yet*, and a carrier that crosses a closed wall's seam refuses, where
  the clause says that it is read.
