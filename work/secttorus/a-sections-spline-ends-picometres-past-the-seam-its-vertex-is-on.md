---
id: a-sections-spline-ends-picometres-past-the-seam-its-vertex-is-on
kind: issue
title: A torus/sphere section's spline is stored ending 3e-12 rad past the seam its vertex is on
status: open
opened: 2026-12-23
priority: P2
---


## Finding

From the torus-line lane (2026-12-23, f64, ε 1e-9), on the intersection of
the donut and the moved ball
(`germ_sphere_torus_placements::the_spline_edge_placement_under_every_op`).
The section's spline ends on the donut's seam, the meridian `u = 0`. Read
through its chart row at its last parameter it ends past it:

| face | the row's end | the vertex |
|---|---|---|
| `4v1` | `u = −2.98869e-12` | `u = 0` |
| `2v3` | `u = −9.2549e-14` | `u = 0` |

Both are far inside the body's tolerance, so nothing is wrong at ε. But
`3e-12` is some thousands of roundings at this scale, where the other end is
near a hundred. **Not looked at:** where the end gets it (the crossing's solve,
the fit, or the row's projection), and whether the spline could be ended on
the seam.

The embedding question reads such an end as its vertex since
`embedgate/a-splines-end-past-its-line`, so no verdict waits on this.
