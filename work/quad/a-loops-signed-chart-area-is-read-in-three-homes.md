---
id: a-loops-signed-chart-area-is-read-in-three-homes
kind: issue
title: A loop's signed area in a spline chart, refined to a sign, is read in three homes
status: open
opened: 2026-12-20
priority: P2
cost: M
refs: [a-spline-faces-material-side-is-read-by-no-sense-gate]
---


Filed by BOXFINISH's `boxfinish/spline-sense-gate` (PR 9650), from its
review.

## What

A loop's signed area in a spline face's `(u, v)` chart, read to a sign,
is the face's orientation question. It has three spellings:

- `topo::spline_trim::chart_side` (check 6's spline reading): the loops'
  chains as rational Bézier pieces, a chord term and a lune bound per
  piece, metered to a length and decided through
  `topo::loop_winding::winding_refined`, the planar winding's ladder
  and predicate (`bool_ring_run_winding`). Certified.
- `geom_brep::props::quad::trimmed`'s `Winding` with `lune_area`: the
  trimmed flux lane's images, their chord polygon's signed area widened
  by the lunes, in brackets. Proved or not claimed; it turns the lane's
  area, and the flux is Green's own signed answer.
- `topo::props::quad_lane`'s `Turn`: the rectangle lane's way round its
  trim rectangle, read off the sides' held lines.

None of the three takes its sign off a chord polygon alone (read
2026-12-23). `chart_side` pays each curved piece's lune, and `Winding` pays
the lunes, the vertex pads and the closing gap. `Turn` reads exact sides:
each image is held to one chart line, so it is its own chord.

One pair is still spelled twice inside `topo`, below the shared
decision: `loop_winding`'s `SegmentQ::term` (a planar spline edge's
bulge enclosure and its length) and `spline_trim`'s `area_terms` (a
chart piece's chord, its lune bound and its length), each with a lune
bound of its own. `area_terms`' length bound (`n·(w_max/w_min)²` times
the longest control leg, after Floater) has no other user.

The two flux-lane readers take the orientation by a different
arithmetic from the gate's. The trimmed lane also refuses any ring on a
spline face (`props.rs`, `PropsError::RingOnCurvedFace`), so it cannot
be the gate's reader today.

## What would close it

One reader of a spline loop's chart side, certified, that both flux
lanes take their orientation from, so the gate falsifies the sign the
flux used, as the planar arm and the merge's role assigner share
`loop_winding`.
