---
id: a-spline-wall-with-a-corner-along-its-parting-line-refuses
kind: issue
title: A closed spline wall that turns a corner along the line its two faces meet on refuses every operation that keeps both
status: open
opened: 2026-12-26
priority: P2
cost: M
---


The solid is `topo::test_support::barrel_solid` on a net whose first and last
columns of control both stand 0.05 outside where the wall closes smoothly, cut
at `(0, 0.5)`: the wall turns a corner along its chart's seam, and its two faces
meet there. At 1e-9 `subtract` refuses a ball held inside it, and `subtract` and
`union` a brick's pocket in its side: `EdgeUndescribed { failure: Crease }`. A
half space that takes the seam edge away builds right.

A corner over a part of the line alone refuses at another reading,
`LeverArm(Seam)` with margin `Invalid`, since no chart arm is read at a corner.
The rows that hold the edge alone are in
`crates/topo/src/boolean/one_record_seam_rows.rs`: a corner at the seam, on a
line of full multiplicity, and where two columns of control coincide.

Both refusals come before anything is described. `describe_edges` asks each face
for its one normal at the edge's witness (`pcurves::seam_reading`), and at a
corner the chart has two there (`SeamUnread::Crease`). With each face read on its
own side the edge is an ordinary sharp one. What would then describe it is a
second question, since one surface record has no intersection with itself; the
edge is a line of the chart either way.

Driven in a throwaway tree, whose fixture stated each rim as a row of the
wall's net; `barrel_solid`'s own rims assume the 16-gon.
