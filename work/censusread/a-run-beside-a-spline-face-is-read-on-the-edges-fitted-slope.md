---
id: a-run-beside-a-spline-face-is-read-on-the-edges-fitted-slope
kind: issue
title: Two edges on one spline beside a spline face have their sides read on the edge's fitted slope
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Found while merging main into tier 3′'s spline-edge fix (EMBEDGATE,
2026-12-28), by reading. **No body with a
spline face shows it.** Between two cylinders one did: on main 405b44efc9d, two
solids that rest along a spline edge whose ends are 45° off are called an overlap
(`census::fitted_slope_rows::two_solids_that_meet_along_a_spline_edge_are_read_there`).

Two edges that run together on one curve have their wedges of material read
about the edge's direction (`census::curved_edge_at`). Between two faces with a
normal at every point near, that direction is the faces' own, with a bound on
its error (`census::ground`). Beside a spline face it is still the edge's
tangent, which nothing certifies: a spline lies within ε of its faces, and its
slope may be `2.7·ε/h` off over a stretch `h`
(`crates/topo/src/link/README.md`, "A spline edge's direction").

The wedge hardly turns on it. A sheet is `n × t`, so an error `δ` in `t` moves the
reading by the second order, under `8|δ|²·l`. An ordinary fit is nowhere near
enough. A steep end over a few nanometres is, and nothing bounds `δ`.

What is missing is how fast a spline face's normal turns near a point.
`geom_brep::curvature_arm::chart_curvature_arm` bounds a chart's radius of
curvature from below over a reach, at the scalars that have its lane, which this
reader's bound (`geom::StoresFoot`) does not ask for.

## Done when

- A spline face gives `census::ground` a certified bound on its normal's turning
  over the ball, and `curved_edge_at` takes no edge's own slope.
- Two edges that run together beside a spline face are still read at rest: main
  reads them, and undecided there would lose valid bodies.
