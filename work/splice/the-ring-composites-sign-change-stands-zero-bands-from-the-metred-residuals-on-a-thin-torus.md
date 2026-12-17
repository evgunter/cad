---
id: the-ring-composites-sign-change-stands-zero-bands-from-the-metred-residuals-on-a-thin-torus
kind: issue
title: At f64 the ring composite's sign change stands a dozen zero bands along the edge from the metred residual's on a thin torus
status: closed
closed: 2026-12-06
pr: 8520
opened: 2026-12-02
priority: P1
---



Found by SCALAR's crossing-parameter unit re-porting its fix onto the rebuilt walk, 2026-12-02 (`work/scalar/a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge.md`). MEASURED on `curve_face/composite/walk.rs` as it stands on main.

`walk::bisect_row` halves a monotone piece on the sign of the composed form `f = N / D` and stores the parameter it closes on, read ON by `implicit_residual`. DESIGN `[simple.conditioned]` treats `f`'s `f64` values as real numbers, which holds only where the form is well-conditioned where it is decided. On a thin torus it is not: the canonical quartic carries terms of the order of `R⁴`, and its `f64` sign change stands zero bands along the edge from the metred residual's own (`implicit_residual` bisected to adjacent scalars). Zero band `10⁻⁹` m, a cubic segment leaving the outer equator:

| torus (major by minor) | sine of the crossing | the form's sign change from the residual's, zero bands along the edge |
|---|---|---|
| 100 m by 0.1 m | `10⁻³` | 12 |
| 100 m by 0.1 m | `10⁻²` | 0.28 |
| 100 m by 1 cm | `10⁻²` | 3.3 |
| 10 m by 1 m | `10⁻²` | `5·10⁻⁵` |

The first is pinned: `geom-brep` `curve_face::composite::crossing_parameter_rows::on_a_thin_torus_the_residuals_root_is_within_reach_and_a_near_end_refuses` asserts the two stand more than a zero band apart. The other three were read by a scratch row that is not committed.

What it costs today: nothing is decided wrong by it, because every reading of where the stored crossing stands is now decided for the whole stretch on which a point can read ON (`curve_face::Along`), which is far longer than a dozen zero bands there. But the walk's own claim, that its bracket holds `f`'s zero, is a claim about the computed form and not about the surface, and the reach's first term (how far the stored parameter can lie from the root it stands for) is computed from the same form.

What it asks: a form that is well-conditioned where it is decided, in `[simple.conditioned]`'s sense (re-posed, not charged or enclosed): the composite metered as a distance (the tube's `√(…) − r`), or the halving read on the metred residual at the point near the zero as the conic walk's is (`half_angle`'s `sign_change(residual, …)`, which says why: near a graze the harmonics' rounding moves `F`'s sign change along the arc by more than the band).

## Closed (SPLICE, PR 8520, 2026-12-06)

The walk's form is re-posed, not charged. `CanonicalSurface::piece_rows` composes the torus about a point of the tube's core per piece, as `compose` does (`the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding`). The `f64` sign change now stands on the metred residual's. Zero bands along the edge, before → after: 100 m by 0.1 m at `10⁻³`: 12.1 → 0.0073; at `10⁻²`: 0.28 → 0.00064; 100 m by 1 cm at `10⁻²`: 3.3 → 0.00082; 10 m by 1 m at `10⁻²`: 4.8e-5 → 1.3e-6. Every row is pinned in `curve_face::composite::crossing_parameter_rows::on_a_ring_the_crossing_is_the_residuals_and_its_reach_the_band_over_the_sine` (within 0.05 of a band).
