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

## The next stop

The cuts above are past the hole, where the seam is a fitted spline. Along an
exact oval, which a cut through the hole leaves, the germ has a locus
(`work/sectarms/a-half-torus-standing-on-a-block-refuses-its-union.md`). Given
one along the fitted seam too, in a probe on main at `a2a0b43b96f` and the
three ε, none of the five cuts builds, in any operation or order. They stop at
the chord:

    Join(BooleanJoin(Section { source: RoutesToGeneralRung { pair: "plane×torus" } }))

The plane's chord lane draws two exact ovals and no general section. A cap
cut from the torus (`z ≥` 1.2, 1.7 or 2.2) and set on a block whose top holds
the whole rim stops at `SingleSiteSectionLoop`, and at the same `Section` where
the block's edge crosses the rim.

Read from the code and not tried: such a germ could ride its pair's carried
component, as one along a spline edge in a plane does against a spline wall
(`germ_branch`).
