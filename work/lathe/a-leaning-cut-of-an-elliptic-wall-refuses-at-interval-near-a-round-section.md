---
id: a-leaning-cut-of-an-elliptic-wall-refuses-at-interval-near-a-round-section
kind: issue
title: At Interval a plane that cuts an elliptic wall in a nearly round section refuses, and every leaning one at the least tolerance
status: open
opened: 2026-12-25
priority: P2
cost: M
---

`geom_brep::plane_elliptic_section` (`crates/geom-brep/src/elliptic_wall.rs`)
turns a plane's section onto its principal axes by the angle of a vector of
the size of the semi-axes' difference. At `Interval` that angle is as wide as
the inputs' rounding over the difference, and the ellipse with it, so the edge
that a split mints on it does not certify. The refusal is typed (an endpoint
or a surface residual, escalated). `f64` builds every pose below, and so does
the upright round twin at `Interval`, but for one pose at the band's edge.

The unit disc extruded along `(0.7, −0.4, 2)`, cut through its middle:

| plane's normal | ε 1e-6 | ε 1e-9 | ε 1.37e-12 |
|---|---|---|---|
| `(0, 0, 1)`, a circle | builds | builds | builds |
| `(1e-9, 0, 1)` | builds | builds | 5.9e-5 |
| `(1e-6, 0, 1)` | builds | 5.8e-8 | 5.8e-8 |
| `(1e-4, 0, 1)` | builds | 1.02e-9 | 5.8e-10 |
| `(0.01, 0, 1)` | builds | builds | 6.1e-12 |
| `(0.1, 0.05, 1)` | builds | builds | 1.39e-12 |
| `(0.3, 0.1, 1)` | builds | builds | 1.41e-12 |
| `(0.8, −0.3, 1)` | builds | builds | 3.0e-12 |
| the lean itself | builds | builds | 1.52e-12 |

A number is the width of the enclosure that refused, in metres. From `1e-9` to
`0.01` it falls as the lean grows, as the angle's width does. Past that it
does not, so something else is a few thousand roundings wide on a section well
off round; it was not looked for.

## Done when

Each pose of the table builds at `Interval` at the three tolerances, and
`a_leaned_post_is_cut_at_the_enclosure_scalar`
(`crates/sweep/tests/a_plane_splits_a_leaned_wall.rs`) holds its leaning cut at
the least one.
