---
id: an-edge-within-eps-of-a-slim-or-narrow-wall-reads-in-band-by-its-loose-bound
kind: issue
title: An edge within ε of a slim elliptic cylinder, a narrow cone or a thin torus reads in band, since the bound on its distance is loose there
status: open
opened: 2026-12-30
priority: P1
cost: M
---

Where a conic's turn does not show it on a wall, the edge is read by a bound on its
distance over its span (`crates/geom-brep/src/pcurve_cache.rs`, `conic_off_chart`). The
bound is the wall's form, converted to metres on the least lever the span has. It is over
the edge's distance by a factor that depends on the wall, so an edge within `ε` may read
in band and refuse. On a plane the bound is exact.

The bound over the true distance, at `ε` 1e-9, some 1,000 random edges a kind, by the
review of PR 12363:

| Wall | Median | 90% | 99% | Worst |
|---|---|---|---|---|
| Cylinder | 1.0 | 2.0 | 2.7 | 2.9 |
| Sphere | 1.0 | 1.7 | 2.5 | 2.9 |
| Cones | 1.0 | 2.3 | 12 to 50 | 2.5e4 |
| Torus | 1.14 | 18 | 4e4 | 5e6 |
| Elliptic cylinder | 3.5 | 18.6 | 44 | 94 |

- **Elliptic cylinder.** The metres are those of its round image, longer than the wall's
  by up to the ratio of the semi-axes. Read along the ellipse's own radius,
  `|s − 1|·|p|/s` with `s` the point's scale on the ellipse, they are exact at the ends
  of both axes and loose between them, and they need a guard where the edge is near the
  wall's axis.
- **Cones and torus.** The worst are a large conic beside a narrow cone or a thin tube:
  the form's range over the span and its least lever are read apart.

`geom-brep`'s `an_edge_whose_bound_is_loose_is_in_band_and_not_off` pins such an edge as
in band, on an elliptic wall of 1/32 by 1.
