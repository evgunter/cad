---
id: a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run
kind: issue
title: A corner of two shared arcs at a straight angle that one_conic cannot confirm is read on no periodic chart: the pencil's wall at its seam (f64), a wall and cap sharing two arcs of one ellipse at Interval (bracket frames), a cone's section arcs
status: open
opened: 2026-12-03
priority: P1
cost: H
refs: [a-corner-whose-two-edges-are-both-on-the-shared-cell-is-read-on-no-chart, two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic, a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading]
---

## Finding

Left by `embedchart/both-shared` (the both-shared corner unit). `corner_of`
now names a corner whose two edges are both on the shared cell
(`Corner::both`), and `reading_in` reads it at a straight angle only: as one
conic (`Reading::Conic`, `continues`), or as one run of the two curves
(`Reading::Curve`, `curve_onward`) on a chart with no periodic axis. On a
cylinder's or a cone's chart, where `one_conic` does not confirm the two arcs
one conic, the corner has no reading at any depth, the face is `Structural`
at the vertex, and the partner, which reads the corner (a plane's run), is
stuck against it (`unsigned_against`): the pair refuses
`Uncertified { Departure }` at `departure`'s both-stuck return.

Witnesses:

- `self_intersection_proves_injectivity::a_pencils_cut_holds_above_and_refuses_below_at_its_walls_seam`:
  below each cut the cylinder's section ellipse is cut by the wall's own seam
  into two arcs, both shared with the cap, `one_conic` false (two stated
  ellipses), cosine −1. 8 asks at `f64`, 6 at `Interval`.
- `self_intersection_proves_injectivity::a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold`
  at `Interval`, every pose: the lifted ellipses' frames are brackets, never
  one conic (`one_conic`'s lifted arm reads `one_value`), so the wall's
  corner is unread; at `f64` the same bodies hold.
- the cone witnesses (`reach_cone_split`, `a_cone_apex_meets_a_vertex`,
  `a_split_cone_refuses_on_a_pair_holding_its_wall`): the cone's two
  `focalsection` arcs, both shared, which no reading presents as a curve
  (EMBEDCONE's `a-cones-section-arc-is-presented-as-a-curve-by-no-reading`).

## What a fix needs

The run through the vertex on a periodic chart: `curve_onward`'s periodic
gate lifted, the next edge's lift chosen by the whole turn that puts it on
the vertex and that turn carried into the reach. The curve-corner trace
probed it (`TMP_PROBE_PERIODIC` on `origin/embedchart/trace-curved-corner`,
`bb19a1bbd`/`5535a5aad`): it reads the pencil's wall as a run. With the
graph over two runs (`graph_of`, this unit) the pair would then be asked of
the graph; that is not measured. Or `one_conic` read up to the statement
problem (EMBEDCONE's parked row), which would read the pencil's and the
`Interval` wall's arcs as one conic and the existing reading would take them.
