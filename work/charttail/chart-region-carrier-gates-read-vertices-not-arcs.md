---
id: chart-region-carrier-gates-read-vertices-not-arcs
kind: issue
title: chart_region's carrier gates (plane tilt worst, cylinder axial reach) read a face's boundary VERTICES only, so an arc-bounded face's tilt or reach is under-read
status: closed
opened: 2026-10-06
closed: 2026-12-09
priority: P2
cost: E
refs: [an-edges-extent-has-four-dispatchers]
---


Found by reading, during the `shell/planar-gate-misses` lane's sweep for
extents folded from boundary vertices (the shape of
`shell-clearance-footprint-reads-vertices-not-arcs`). Not witnessed by
execution.

`crates/topo/src/chart_region.rs`'s `face_boundary_points` returns each
half-edge's START vertex and nothing on an edge's interior, and two
carrier gates fold it as if it were the face's extent:

- `carrier_agreement` (`chart_region_carrier_tilt`): the worst distance
  of either face's boundary from both plane descriptions. Two planes
  tilted about a line through the vertices read `worst = 0` at every
  vertex while an arc-bounded face's far side stands `sin θ · r` off
  the other plane: an extruded disc's cap has its two vertices on one
  diameter, so a tilt about that diameter is invisible.
- the cylinder arm's `reach` (the axial reach that builds the transfer
  lever `hyp`): an edge whose axial coordinate is not monotone between
  its vertices (an ellipse from an oblique cut, a spline) reaches past
  them, so the lever is under-claimed — the permissive direction for a
  gate that decides `Zero`.

`transfer_residual`, the third reader, pairs vertices positionally by
design and is not this class.

A fix folds each curved edge's extent in through the one door
`an-edges-extent-has-four-dispatchers` names. Until that lands it is
`splitting::containment::carrier_ball`, which the shell clearance gate
reads (`shell::carrier_box`).

## Evidence: the cylinder overlap's `hyp` (ONEHOME, 2026-11-02)

`chart_region`'s cylinder overlap levers `cyl_tilt` and
`cyl_axis_sense` at `hyp = √(reach² + r_max²)`, `reach` read from the
boundary vertices' axial coordinates only, so a curved edge bulging
past its vertices leaves `hyp` short. Both sites are pinned unsourced
(`work/oneround/unsourced-levers-await-a-source.md`).

## Closed

Already fixed, vetted against `origin/main` at f1ad5e4675 (2026-12-09).
Neither gate reads `face_boundary_points` any more:
- `crates/topo/src/chart_region.rs` `carrier_agreement`
  (`chart_region_carrier_tilt`) reads each face's cover (`pair_cover`)
  along both normals, through `Cover::range_along`. Its doc notes this
  is "exact where the face's edges are segments and conic arcs", so an
  arc-bounded face's far side is read.
- The cylinder arm's lever for `chart_region_cyl_tilt`, which acts on
  its Zero, is now read from above off each face's cover
  (`ExtentBall::of_cover_from(Some(&pair_cover(..)), pivot).lever()`),
  not off the vertices' axial reach. The sense row
  (`chart_region_cyl_axis_sense`) acts on its sign and reads from below,
  through `crate::cover::boundary_reach_below`, which folds each edge's
  own reach.

`face_boundary_points` is left with one reader, `transfer_residual`,
which pairs vertices by position by design (this row's own exclusion).
