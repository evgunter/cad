---
id: a-half-torus-standing-on-a-block-refuses-its-union
kind: issue
title: Half a torus standing on a block refuses the union in both orders, since no germ is read along a spiric edge of one solid alone
status: closed
opened: 2026-12-29
priority: P0
cost: M
closed: 2026-12-30
branch: sectarms/a-loop-on-a-spline-chart
---

A torus (R 2, r 1 about `y`) is cut by the plane `x = 0.5`, through its hole,
and the half at `x > 0.5` stands on its two flat ovals. A block whose top is
that plane, `−1 ≤ x ≤ 0.5`, wider than the half on every side, is united with
it. On main at `9629744c120`, ε 1e-9, both orders refuse:

    EdgeCarrierUnsupported { operand, edge, face, face_of: operand, site: GermFrame }

`operand` is the half's in each order. The half less the block, the block less
the half and their common part build, at the right volumes.

**Where.** `germ_locus` (`crates/topo/src/boolean/join.rs`): the germ runs along
the half's oval, inside the block's top. A line, a circle and an ellipse edge
have a locus there, and a spiric or a spline has one only where both solids
hold the edge (`SegmentLane::AlongEdge`).

The refusal is the one of
`work/sectarms/a-brick-flush-on-a-seam-cut-in-one-torus-refuses-at-the-germ-frame.md`,
on a spiric and in both orders.

**Done when** both orders build at the sum of the two volumes, at the three ε,
with the block's top round both ovals, and across the edge of one.

## Closed

A germ along a torus's exact oval, on the torus's face and in the other
solid's plane, runs on that oval, as one along a circle runs on the circle
(`oval_in_a_plane`, `crates/topo/src/boolean/join.rs`, which says why that is
sound). The lane that draws the two ovals was there. The rows are
`crates/sweep/tests/a_half_torus_is_cut_again_across_its_oval.rs`.

What still refuses, each typed: a block's top some 3 zeros off the ovals'
plane; and a part cut within 30 zeros of the plane where the two ovals meet, or
past it, where the section is no pair of ovals
(`work/sectarms/a-brick-flush-on-a-seam-cut-in-one-torus-refuses-at-the-germ-frame.md`).
