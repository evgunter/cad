---
id: other-arms-split-at-a-boundary-meeting-with-a-zero-tangent-at-a-dual-over-interval
kind: issue
title: An edge on or tangent to a curved face's carrier, a touch on a glued locus and a parted edge are split at a meeting whose parameter has a zero tangent at Dual<Interval>
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
refs: [a-spline-faces-boundary-meeting-is-split-with-a-zero-tangent-at-a-dual-over-interval, stored-beside-reads-a-huge-tangent-off-a-touch-at-a-dual-over-f64]
branch: scalar/a-stored-meeting-keeps-its-tangent
---

Found by `a-spline-faces-boundary-meeting-is-split-with-a-zero-tangent-at-a-dual-over-interval`, looking for every place where a parameter `geom_brep::curve_pair::meet` found is stored in a body.

**What is wrong.** The curve-pair polish (`crates/geom-brep/src/curve_pair/polish.rs`, `pair_held`) re-enters its iterate through `from_computed` at an enclosure scalar, so at `Dual<Interval>` a meeting's parameters carry a zero tangent whatever the model's is. **This holds for closed-form pairs too**, since a pose's candidates are polished (`Polish::closest`), and not only where the pair is walked. These store such a parameter as it comes:

- `carrier_cross::boundary_crossing` (`crates/topo/src/boolean/carrier_cross.rs`), both parameters, for `reduce::lying_on` and `reduce::interior`: an edge lying on a curved face's carrier, or covered against it. A shaft's ruling crossing a bore's rim is one.
- `reduce::touch_on_glued_locus` (`crates/topo/src/boolean/reduce.rs`), the edge's parameter: it calls `meet` against the locus.
- `slit::crossing_named` (`crates/topo/src/boolean/slit.rs`), for `slit::divide`: the parted edge's parameter and the crossed edge's.

**Measured** 2026-12-23 by a probe that was not kept, through `geom_brep::curve_pair::meet`, ε 1e-9, on the unit cylinder about `z`. The arms themselves were read, not run, at a dual.

| Pair | Moved | Model's tangents | `Dual<f64>` | `Dual<Interval>` |
|---|---|---|---|---|
| ruling at azimuth 1 × ellipse `z = x/2` | the azimuth | −0.4207, 1 | the model's | 0, 0 |
| rim `z = 0.2` × the same ellipse | the rim's height | −2.182, −2.182 | the model's | 0, 0 |
| ruling × rim | both | 1, 1 | the model's | 0, 0 |
| latitude `z = 0.6` × meridian, unit sphere | the latitude | 0, 1.25 | the model's | 0, 0 |

`curve_face::stored_beside` gives the model's tangents on all four, at both scalars.

**At `Dual<f64>` a walked pair (one with a spline) can be wrong too.** Where the meeting stands at the middle of either span, the walk hands on that parameter as a constant: a tangent of 0 where the model's is −3.33, measured on `stored-beside-reads-a-huge-tangent-off-a-touch-at-a-dual-over-f64`.

**Why these do not take that door yet.** They read touches by design (two rims tangent on the ruling their walls share, a touch on a glued line), and the door misreads a touch: `stored-beside-reads-a-huge-tangent-off-a-touch-at-a-dual-over-f64`. Where two circles touch, `Dual<f64>` is right today, and the door would refuse it or answer about `−2·10¹⁵`.

**What would fix it.** Once the door refuses a touch, the crossings take `carrier_cross::stored_meeting`, as `reduce::spline_face` does. A touch needs an answer of its own: its tangent is second order, and the closed form's pose already holds it at `Dual<f64>`.
