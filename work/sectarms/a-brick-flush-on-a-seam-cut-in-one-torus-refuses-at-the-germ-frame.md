---
id: a-brick-flush-on-a-seam-cut-in-one-torus-refuses-at-the-germ-frame
kind: issue
title: "A torus cut in two and united refuses the brick that cut it: no germ is read along a spline edge of one solid alone"
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Found by the lane that held the united torus to its volume (SECTARMS), on
main at `c3a7f01e8a2`.

## What

A torus (`R` 2, `r` 1, about `y`) is cut by the plane `x = c`, and its two
parts are united again. The union builds, at the torus's volume, and keeps the
cut as an edge between two faces of the one torus: a fitted spline, smooth,
lying in the plane of the cut. The brick `x ≥ c` that made the cut is then
taken from the union, or intersected with it.

Both operations refuse, at c = 1.2, 1.5, 1.7, 2 and 2.6, at ε 1e-6, 1e-9 and
1.37e-12, whichever part the union took first:

    EdgeCarrierUnsupported { operand: A, edge, face, face_of: A, site: GermFrame }

The answers are known: the two parts themselves.

## Where

`germ_locus` (`crates/topo/src/boolean/join.rs`). The corner's germ runs along
the torus's spline edge, in the brick's flat side. A germ along a line, a
circle or an ellipse edge has a locus there. One along a spiric or a spline
has one only where both solids hold the edge (`SegmentLane::AlongEdge`).

`a_union_past_a_corner_bounded_by_slow_edges_refuses_at_a_spline_edge`
(`crates/topo/src/boolean/holdings_rows.rs`) pins the same refusal in another
pose, and says what has to be answered before it goes:
`work/sectarms/a-window-on-a-span-with-no-least-speed-is-dropped.md`.

## Done when

Both operations build the two parts at their volumes, at the five cuts and
the three ε, with a row.

## An exact oval refuses too, and one order builds where the other does not

Half of that torus, cut at `x = 0.5`, through the hole, has two spiric edges.
On main at `9629744c120`, ε 1e-9, a block on the half's own side of that plane,
flush with it and round one oval (`0.5 ≤ x ≤ 1.3`, `|y| ≤ 3`, `0 ≤ z ≤ 5`):

- the half less the block, and the common part, build at the right volumes;
- the block united with the half builds, and **the half united with the block
  refuses**, `GermFrame`, as the block less the half does.

With the planar lane reading a spiric, such a block across one oval
(`0.5 ≤ x ≤ 1.3`, `−3 ≤ y ≤ 0.3`, `1.7 ≤ z ≤ 5`) parts the same way: the half's
common part with the block builds, and the block's with the half refuses, at
the three ε.

A block on the far side of the plane refuses its union in both orders, which is
`work/sectarms/a-half-torus-standing-on-a-block-refuses-its-union.md`.
