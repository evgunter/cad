---
id: a-cone-face-on-a-spline-edge-reads-its-least-radius-loose
kind: issue
title: A cone face bounded by a spline edge reads its least radius loose, so a pin close inside a bore cut by a curved wall is not read apart
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by the re-review of PR 11075 (2026-12-25). `Cover::cone`
(`crates/geom/src/cover.rs`) reads where a cone's surface ends off the feet of
its boundary. A conic edge is read against the cone it lies on
(`Rulings::least_off`), exactly on any cut. A spline edge is a net of control
points, and its distance off the axis is only its net's (`Piece::feet`, the arm
of `Piece::Net`), so its least height and its least radius are taken together
though no point has both.

Measured on cuts of a cone by a plane, each rim stated as sixteen control
triangles round it:

| slope of the cone | slope of the cut | true least radius | read |
|---|---|---|---|
| 0.3 | 0.05 | 0.296 | 0.290 |
| 1 | 0.05 | 0.952 | 0.846 |
| 1 | 0.2 | 0.833 | 0.726 |
| 3 | 0.1 | 2.308 | 1.715 |

The error is on the loud side: a wall or a pin inside the gap is left undecided
by the depth reading and by the clearance bounds, and none is read apart that
meets the face. No fit row or document is known to rest on it.

A tighter reading takes each span's net against the cone, as the conic's does:
`E = ρ² − k²h²` is a polynomial of twice the span's degree, and its control
values bound it.
