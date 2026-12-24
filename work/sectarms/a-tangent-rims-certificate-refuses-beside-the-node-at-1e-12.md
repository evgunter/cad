---
id: a-tangent-rims-certificate-refuses-beside-the-node-at-1e-12
kind: issue
title: At 1e-12 a rim tangent to its wall at an end refuses beside the node, where rounding over the sine is wider than ε
status: open
opened: 2026-12-23
priority: P0
cost: M
---

Filed by the tangent-end unit (`sectarms/nurbs-cone-arm-3`). P0 because
klein wall 3 stops here at ε 1e-12.

## What happens

`EdgeUndescribed { edge: 59v3, DescriptionUncertified { PlaneNurbs(
TubeNotOneArc { rungs: 19, cause: ssi_tube_one_arc }) } }`: a quarter of
the neck's rim, tangent to its spline wall at one end (measured 2026-12-23
under `ci-tour`). At 1e-6 and 1e-9 the edge certifies.

The end itself is read as a node's. The windows just past the node's box
then have to place the section to within ε, and place it by `φ` over the
sine. On the row the wall shares with its partner `φ` is rounding alone,
about 1e-16 m, and the sine there falls with the distance from the node, so
the quotient is wider than 1e-12. On the fixture (`rim_rows.rs`) the cone
refuses so at 1e-12, and the cylinder does at klein's slope (2e-2) and not
at a slope of 0.2.

The refusal takes 9 s on the shallow cylinder, 13 s on the steep cone and
33 s on the shallow one (debug build): a later rung is asked the window the
last one refused first, and is read whole only where that window holds.
Most of what is left is rungs whose enclosure straddles zero.

## What would close it

A reading of the row itself: where the edge is the wall's own row, the
section is that row, and the certificate need not place it by a quotient.
Or a node box that reaches to where the quotient is within ε.

**2026-12-24, the witness is a test fixture (PR 10224).** The Klein scene's
loop is swept exactly now, so no demo join stops here. The fitted loop's
union with the bulb still does, and `union_stop` in
`demos/tour/tests/rim_tangent_loft.rs` (which was `klein::wall3_pinned`)
holds it.

## Where it is pinned

The bottle's scene has an exact loop now. The pose is the fitted loop's
union with the bulb, `demos/tour/tests/rim_tangent_loft.rs`
(`the_bulb_and_the_loft_join_at_the_tangent_rim`), whose `union_stop` pins
this refusal at ε 1e-12 and which measures the join at 1e-6 and 1e-9.
It waits on PR 10054, which certifies a rim that is the wall's own row. The
union may then build at 1e-12, and `union_stop` goes with it.
