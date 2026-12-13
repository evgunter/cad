---
id: a-curved-charts-line-corner-the-pair-does-not-share-the-line-of-is-read-by-no-line-reading
kind: issue
title: A curved chart's line corner whose line the pair does not share (a vertex shared alone, or nothing shared) is read by no line reading
status: open
opened: 2026-12-12
priority: P3
cost: M
---


## Finding

Found by the sweep of EMBEDCORNER's unit
`a-plane-corner-is-read-whatever-the-pair-shares` (2026-12-12; branch
`embedcorner/corner-unshared`).

That unit reads a **plane's** line corner the same whatever the pair
shares: at a vertex shared alone (`OnShared::Alone`) and with nothing
shared (`OnShared::Nothing`), `injective::reading_in` returns
`Reading::PlaneLine` (`plane_line`), and `present_plane_corner` names the
zero by the share (`Zero::Point`/`Zero::Through`, or none).

The same corner on a **curved chart** is not read that way. In
`injective::reading_in` the chart line reading (`Reading::Line`, read by
`present_line_corner`: a cylinder's, cone's, sphere's or torus's
coordinate line beside a harmonic, focal, projected or wall-image curve,
or a spline chart's iso beside an enclosure-read row) is reached only
for `OnShared::Read`. At `OnShared::Alone` the corner gets only
`alone_run` (two conics) or the quadrant readings (`vertex_corner`,
`curves_corner`: a plane or a cylinder, decided angles); at
`OnShared::Nothing` it gets nothing. (`plane_part_corners` refuses off a
plane by its own gate, so the distance path does not ask this there.) A
straight angle of a coordinate line and a curve
at a vertex shared alone on a cylinder is therefore read by no reading
at any depth, as forms 2 and 3 of
`work/embedcorner/a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path.md`
were on a plane.

No measured body is known to reach it. Two curves at a corner with
nothing shared (`OnShared::Nothing`, any chart) are likewise read by no
corner reading; that one is the distance-path part's arc cut, which the
unit's row leaves out of scope.

## What a fix needs

`present_line_corner`'s zero named by the share, as
`present_plane_corner`'s is, and `reading_in` reaching `Reading::Line`
at `Alone` and `Nothing` behind the quadrant (`after_quadrant`). The
line reading's argument (`present_corner`, steps 1 to 3) reads nothing
of the share.
