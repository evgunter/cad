---
id: a-leaning-cut-of-an-elliptic-wall-refuses-at-interval-near-a-round-section
kind: issue
title: At Interval a plane that cuts an elliptic wall in a nearly round section refuses, and most leaning ones at the least tolerance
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
| `(1e-9, 0, 1)` | builds | builds | 5.3e-5 |
| `(1e-6, 0, 1)` | builds | 5.2e-8 | 5.2e-8 |
| `(1e-4, 0, 1)` | builds | 1.4e-9 | 5.2e-10 |
| `(0.01, 0, 1)` | builds | builds | 5.4e-12 |
| `(0.1, 0.05, 1)` | builds | builds | 1.48e-12 |
| `(0.3, 0.1, 1)` | builds | builds | builds |
| `(0.8, −0.3, 1)` | builds | builds | 2.4e-12 |
| the lean itself | builds | builds | builds |

A number is the enclosure that refused, by its greatest magnitude in metres.
Down to `0.01` it falls as the lean grows, as the angle's width does. Past that
it stays near ε, so something else is a few thousand roundings wide on a
section well off round; it was not looked for.

**The cause, by the review of PR 10910, is mostly the width of the turn `θ`.**
With its midpoint taken for it, and the ellipse held on its arc, near-level
cuts went from 54 built and 22 refused to 68 and 1 at 1e-9. A midpoint is no
fix as it stands: it drops `θ`'s tangent at `Dual`, and the ellipse no longer
encloses the true turn.

**2026-12-28.** At 1.37e-12 the `(0.1, 0.05, 1)` cut builds, on main
(`5140e61fb8`, by the review of PR 11968) and since; which change mended it was
not looked for. `a_leaned_post_is_cut_at_the_enclosure_scalar`
(`crates/sweep/tests/a_plane_splits_a_leaned_wall.rs`) asserted its refusal
there, and holds it now at the three tolerances. The other cells were not run
again.

## Done when

Each pose of the table builds at `Interval` at the three tolerances.
