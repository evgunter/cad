---
id: a-box-corner-on-a-tangent-lofts-corner-refuses-the-boxs-edge
kind: issue
title: A box corner on a loft's corner, where the wall is tangent to the box's face, refuses the box's edge as unsettled
status: open
opened: 2026-12-26
priority: P2
cost: M
---

The rounded bar of
[the germ row](a-germ-along-an-edge-two-faces-are-tangent-on-asks-their-section.md)
and a box with a corner on the bar's corner `(0.7, 0, 0)`, where the bar's
rounded wall is tangent to the box's face `y = 0`. With the box in each of the
four quadrants of that plane and on either side of it, every operation in
either order refuses at ε 1e-9:

`SplineCrossingUnsettled { edge: <the box's>, face: <the bar's wall>, why: Floor }`

The box's edge leaves the corner in the wall's tangent plane, and the edge
against wall walk halves down to its floor beside it. A box edge that crosses
the bar's corner in its middle, along `z`, refuses later, at the vertex pair
(`recl.rs`, `Coincident::Frontier`: `CurvedBooleanUnsupported { Nurbs }`), so
that arm waits behind this one for a corner on a corner. Whether a cylinder's
wall in the loft's place builds was not run.
