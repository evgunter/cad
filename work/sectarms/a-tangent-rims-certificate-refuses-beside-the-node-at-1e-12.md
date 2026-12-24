---
id: a-tangent-rims-certificate-refuses-beside-the-node-at-1e-12
kind: issue
title: At 1e-12 a rim tangent to its wall at an end refuses beside the node, where rounding over the sine is wider than ε
status: closed
opened: 2026-12-23
priority: P0
cost: M
closed: 2026-12-23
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

## What closed it

The row the edge runs along, within ε of the partner, is the edge: limb 3
no longer places the exact section by a quotient beside it
(`ssi/boundary.rs`, `side_stretch`; C2's rule for a row, PR 9975). On the
fixture the cylinder and the cone certify at 1e-12 at both slopes and both
ends. The sphere still refuses at a slope of 2e-2 with its tangent end last,
on the tube's transversality, which is
[a-rims-tube-does-not-clear-beside-its-node-on-a-cone-or-a-drifting-row](a-rims-tube-does-not-clear-beside-its-node-on-a-cone-or-a-drifting-row.md).

The witness is a test fixture since PR 10224, which sweeps the Klein scene's
loop exactly: the fitted loop's union with the bulb
(`demos/tour/tests/rim_tangent_loft.rs`), which gets past this edge.
