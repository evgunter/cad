---
id: a-spline-faces-station-is-placed-by-its-point-of-space-so-another-sheet-of-the-wall-answers-for-it
kind: issue
title: A spline face's station is placed by its point of space, so another sheet of the wall answers for it
status: closed
opened: 2026-12-24
priority: P2
cost: M
branch: embedgate/a-station-on-its-own-sheet
pr: 10612
closed: 2026-12-24
---

## Finding

`topo::cell_region::station_region` says whether a face holds a point of its
chart. It evaluated the point and handed it to the face's point door, which
answers for a point of space: in the face where any sheet of the carrier
within the band of it is. A spline's carrier may pass through itself, so a
station off the trim was placed in the face by another sheet through the same
point.

The walk admits the stations of a coincidence by it
(`Candidate::on_face_stations`, `crates/topo/src/clearance.rs`). So a sheet of
the wall that lies outside the trim can be taken for the face's own, and the
face told that it crosses itself.

**On main** at `d2f0fc20d6`, f64, ε 1e-9: on a wall pushed through itself
(`topo::test_support::barrel_segment`, the face over `[0.5, 0.9]`), the
station at `u ≈ 0.14` reads `In`, as the one at `u ≈ 0.76` does. They are one
point of space. The first is 0.36 off the trim in the chart.

**Main still reads that solid right**, `Embedded`: the region reader places a
cell's station in the chart (`side_of_station`), finds the other sheet's cells
outside the face and drops them before any station is asked. A false `Crosses`
needs a cell of the other sheet that the region reader leaves undecided, close
to the trim. One was seen on the branch of PR 10576: a face over `[0.5, 1]`,
asked alone, was told it crosses itself at `u = 0.925` and `1.006`. The solid
it belongs to does cross itself, there, through its other wall face. No valid
solid that main misreads was found, which is why this is P2.

## Fix

The walk places a spline face's station in its chart
(`topo::cell_region::station_on_its_sheet`), as a meeting's chart point and a
path's stations are already, all three by one reading: in, out, near the trim,
or unread (`spline_region::spline_chart_placement`). What to make of a place
the chart gives no side is each caller's.

- **The walk** takes the point door's answer there, so a corner, a rim and a
  side that is one point keep theirs. Of its `In` it takes only the place's own:
  the foot the door found, and the wall between the two in the band's ball.
- **What is left:** the chart may give no side to a place up to some 150 `K · ε`
  off the trim, since it meters the gap by its slowest speed over a window. If
  such a place's point is in the band of an *edge* of the face on another sheet,
  it still reads on that edge.

`station_region` keeps its own question, whether the station's point is in the
face by any sheet: another reader asks it so
(`spline_stops::rows::a_station_on_a_crossing_is_placed_on_its_own_sheet`).
`witness` answers neither: it reads a set already cleared of the trim, and
gives a station on the trim no answer.

## Done when

The walk offers no station off the trim, a station on it is kept, and a face
that holds both sheets is still told that it crosses itself.
