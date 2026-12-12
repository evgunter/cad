---
id: a-singular-vertexs-chart-point-is-moved-by-the-mesh
kind: issue
title: a loop vertex decided to be the chart's singular point has its chart point moved onto the singular row by the mesh (trimmed::on_their_rows), a second place for a joint's chart point
status: parked
opened: 2026-12-07
priority: P1
cost: E
blocked_on: [a-joint-on-the-singular-set-holds-the-line-it-walks]
refs: [rectangle-faces-move-to-the-chart-lane, a-spline-vertex-on-two-collapsed-sides-keeps-its-polygons-copies-unwalked]
---


## The finding

Unit 6 (`rectangle-faces-move-to-the-chart-lane`, PR 8613, branch
`tesslane/rectangle-faces`) builds every curved face's polygon from the
loop's lift, and then `trimmed::on_their_rows` moves every polygon point
whose vertex is decided to be the chart's singular point: its `v` becomes
the `v` of the nearest singular row, on the point's own periodic copy
(`Period::near`). `one_location_per_branch` then keeps one chart location
per vertex per branch. The mesh is saying where a joint is in the chart,
and DESIGN `[one-way.places]` gives that to the lift alone ("A second
place for any of them is a defect"). The base did the same in its own
words: the curved lane's `walk::loop_polygon` set a pole entry's `v` to
the pole's and chose a horn's copy by `vp.copysign(v of the leaving
meridian)` (read on `a567e859fd`, not run).

The lift has no answer to give in its place: where two columns meet at a
singular vertex (two meridians at a lemon's apex) there is no row to meet,
and `Lift::joint_point` answers each image's own value at its end.

## Measured

By unit 6's two reviewers on its frozen head `7033107680e`, and by its
implementer; none re-run by the orchestrator.

- With `on_their_rows` off: thin lemons
  (`revolved_about_y([(0,−1) bulge 0.02, (0,1) bulge 0], Full` and
  `Partial(π+0.5))`, also bulge 0.002, every placement and δ tried)
  refuse `PastPole`, 336 meshes. Horns and footballs do not move. The
  mesh crate's suite stays green at the default ε; step-import's
  `poleguard::the_halfcap_eps7_witness_is_band_shaped` goes red at
  ε 1e-6 only.
- With only its nearest-copy rule off (the row's `v` taken without
  `Period::near`): 288 horn meshes refuse and two sweep football rows go
  red. Its first draft, without the periodic copy, made a needle refuse
  `TrimLoopOrientation`.
- On a lemon wedge's spindle face each pole lies between two column
  images, `joint_point` answers the image's value, and the pole's two
  chart copies differ by one ulp in `v` before `on_their_rows` runs
  (implementer's print).

## What closes it

The design question is on the lift's ground and is asked of Ev in `[ev]`
PR 8697; the unit that builds the answer is
`work/charttail/a-joint-on-the-singular-set-holds-the-line-it-walks.md`.
When the lift answers a singular joint's chart point, `on_their_rows`,
`one_location_per_branch`'s part in it, `singular_vertices`'
position-keyed set and `CollapsedSides::holds` go from the mesh, and this
row closes with them.

Until then unit 6 keeps `on_their_rows` as it is, with rows at the
default ε pinning it (the thin lemon above at δ 0.3 and 0.01; a horn for
the nearest copy), and its PR body says it is a mesh-side place the unit
moved rather than introduced.
