---
id: other-arms-split-at-a-boundary-meeting-with-a-zero-tangent-at-a-dual-over-interval
kind: issue
title: An edge on or tangent to a curved face's carrier, a touch on a glued locus and a parted edge are split at a meeting whose parameter has a zero tangent at Dual<Interval>
status: closed
opened: 2026-12-23
priority: P1
cost: M
refs: [a-spline-faces-boundary-meeting-is-split-with-a-zero-tangent-at-a-dual-over-interval, stored-beside-reads-a-huge-tangent-off-a-touch-at-a-dual-over-f64]
branch: scalar/a-stored-meeting-keeps-its-tangent
closed: 2026-12-24
pr: 10129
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

## The arms, run (2026-12-23)

By throwaway probes on `9ae33103d` (PR 10047's head with main merged), whole Booleans at both duals, the tangents read where the arm hands them on and held against central differences of the `f64` build.

| Arm | Pose | Model | `Dual<f64>` | `Dual<Interval>` |
|---|---|---|---|---|
| `boundary_crossing` for `lying_on` | two unit cylinders on one axis, overlapping in height, one turned `2 + p` | 1 on the rim, −1 where the other's ruling meets it | right | 0, 0; the body builds |
| `slit::crossing_named` | a tube less a full-turn keel in its bore, the keel turned `1 + p` | −1 on the keel's rim, 0 on the ruling | right | 0, 0; the body builds |
| `slit::crossing_named` | a ball less a keel turned `1.2 + p` about `x` | 6.9285, 2.5106 | right | the op refuses `FallbackExtentUnsupported`, as at `Interval` |
| `boundary_crossing` for `interior` off the carrier, `touch_on_glued_locus` | a boss over a hole that touches its rim from inside | 1 | the op refuses `TangencyUnsupported` | the same |

**No Boolean run at a dual reaches the last two arms.** Each needs a pair of faces glued tangent, and the glue's witness has no lane at a dual (`Uncertified::NoLane`, `contact_verify.rs`), so the op refuses first. Run on four kinds of touch: two rims, a slab on a rod's ruling, a slab ending on two, and a ball in a bore of its own radius. A row on either has to call the arm itself.

**Another way to lose the tangent**: a coplanar ellipse and circle are read by subdivision, whose angle is a constant. Their tangents are wrong at `Dual<f64>` too. An ellipse of semi-axes 2 and 1 crossed by a circle of radius 1.5 sliding along the longer one reads 0 and 0.339, where the model has −0.873 and −0.436.

## Where the tangent is read (2026-12-23)

Not at the door, as "What would fix it" above has it. `curve_pair::meet` hands every meeting out with the tangents of the equations that it solves, a touch's by the contact's own (`crates/geom-brep/src/curve_pair/tangent.rs`), so the arms store what they are given. `carrier_cross::stored_meeting` is gone, and the storing door is left to the trim side. Each arm has a row at both duals: `crates/topo/src/boolean/stored_meeting_rows.rs`, and `crates/sweep/tests/a_parted_edge_keeps_its_tangent.rs` for the slit.

## Closed by PR 10129 (2026-12-24)

The arms store the meeting as `curve_pair::meet` hands it out, with its tangent
(`crates/geom-brep/src/curve_pair/tangent.rs`), at both duals. A walk's witness beside a crossing says that
it is one, and its tangent is read at the root that it polishes to: read where it stands, it was off by up to
5.4e-4 of the slope. The coplanar pair that is read by subdivision has its tangents by the same equations.
