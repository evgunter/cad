---
id: a-run-beside-a-spline-face-is-read-on-the-edges-fitted-slope
kind: issue
title: Two edges on one spline beside a spline face have their sides read on the edge's fitted slope
status: open
opened: 2026-12-28
priority: P1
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

## It can accept a real overlap

A sheet is `n × t`, so an error `δ` in `t` moves the wedge's reading by the second
order, under `8|δ|²·l`. That is little for an ordinary fit and is not nothing.
Computed from the reading's own arithmetic (`wedge`, `strictly_inside`), with the
two edges' slopes off by `δ` each, over 40,000 random pairs of wedges at each
size, the widest true overlap that reads as apart:

| slope off by | overlap about the edge that reads apart |
|---|---|
| 1e-3 | 8.8e-7 rad |
| 1e-2 | 9.6e-5 rad |
| 0.1 | 9.7e-3 rad |
| 1 (45°) | 0.69 rad |

So about `δ²`. Over an edge a metre long at ε = 1e-9, where the band escalates at
1e-8, a slope 1e-4 off is enough, and the certificate allows that over the first
2.7e-5 m. A fit 4.4e-6 off, the size that `cone ∖ rod` shows, hides 2e-11 rad,
which is far inside the band.

**What it takes.** An overlap at any one point read refuses the pair, and three
are read: the meeting found and the run's two ends. All three have to be off.
`census::run_sheets::keep_apart` then proves that no two sheets meet along the
run, which says that the wedges stay as they were read, and not that they were
read right (by reading, nothing run). No body has been built.

What is missing is how fast a spline face's normal turns near a point.
`geom_brep::curvature_arm::chart_curvature_arm` bounds a chart's radius of
curvature from below over a reach, at the scalars that have its lane, which this
reader's bound (`geom::StoresFoot`) does not ask for.

## Done when

- First, the body: two solids that overlap along a spline edge beside a spline
  face, its slope off at the three points read.
- A spline face gives `census::ground` a certified bound on its normal's turning
  over the ball, and `curved_edge_at` takes no edge's own slope.
- Two edges that run together beside a spline face are still read at rest: main
  reads them, and undecided there would lose valid bodies.
