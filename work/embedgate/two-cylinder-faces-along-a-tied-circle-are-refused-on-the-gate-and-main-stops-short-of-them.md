---
id: two-cylinder-faces-along-a-tied-circle-are-refused-on-the-gate-and-main-stops-short-of-them
kind: issue
title: Two faces of one bore that meet along a slit's circle are refused Departure at Interval at the at-rest gate; main's question stops at a recorded touch first
status: open
opened: 2026-12-29
priority: P1
cost: M
refs: [the-at-rest-gate-certifies-embedding, the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid, two-arcs-of-one-circle-are-one-plane-only-as-one-value-and-not-to-the-band]
---

## Finding

The at-rest gate refuses a tube whose bore is touched all round by the edge of
a groove inside its wall. The two halves of the bore, above and below that
circle, are two faces of one cylinder, and the pair is refused at the circle.
The gate's merge `a0016677372`, at `Interval`, ε 1e-9, on `sweep::all`
`a_parted_edge_keeps_its_tangent::a_parted_edges_crossing_moves_with_the_model`:
`Uncertified`, `Departure`, faces `3v1` / `8v5`, at edge `1v3`, `spent` 40, 8
faces. Main builds the body and the test passes there.

**Main cannot say whether it has the reading.** Main's own question of the same
8-face body, at f64 and at `Interval`, on `549f255621d`, stops earlier: `Crosses`, the groove's two cone
faces `2v3` / `7v1`, 3e-15 apart. Those meet at the groove's sharp edge, which
lies on the bore's circle; the body holds records of its touches, and main's
question reads none. So the bore's pair is not reached.

## The body

A tube about `y`, radii 1 and 2, heights 0 to 1, less a full-turn ring of
triangular section, `(1, 0.5)`, `(1.2, 0.7)`, `(1.2, 0.3)`, turned by 1 radian
about the axis. The ring's edge runs along the bore at height 0.5 and opens it
nowhere.

- `3v1` is the bore above the circle, `8v5` the bore below it, both on the unit
  cylinder.
- The circle is two arcs on each side, parted at the seam of the tube
  `(1, 0.5, 0)` and at the ring's own vertex `(0.540302, 0.5, -0.841471)`:
  edges `16v3`, `15v1` on `3v1`, and `14v1`, `1v3` on `8v5`. `15v1` and `1v3`
  are one arc, stored twice.

## The corners of the pair

- At `(1, 0.5, 0)` each face turns 180° in two visits of 90°, a ruling (the
  tube's seam) against an arc.
- At `(0.540302, 0.5, -0.841471)` each runs straight on, 180°, arc into arc.

The faces lie flush, one above the circle and one below, so between them there
is no gap and no overlap.

The landing census traced the stop before this one on `be8ea023f5`:
`SelfContactUnread`, `EdgeCurve`, two arcs of one circle; that tie has since
been read, and this refusal came out behind it.

## Traced (29 December)

The pair asked alone, on the gate's tip `cba753801f6` and on main
`549f255621d`, ε 1e-9.

| | `f64` | `Interval` |
|---|---|---|
| the gate, the pair alone | `Embedded`, 0 splits | refused, 609 splits |
| the gate, the whole body | `Embedded`, 86 splits | refused, 769 splits |
| main, the pair alone | `Crosses` on the circle | `Crosses` on the circle |

- **The gate reads the tie.** The loss is at `Interval` alone. Main reads no
  tie, so it takes the flush circle for a crossing.
- **Where it stops:** at the two vertices where the circle's arcs join, 451 of
  610 cells at `(1, 0.5, 0)` and 150 at `(0.540302, 0.5, -0.841471)`, down to the
  depth limit. Both faces' cells are presented there, and each has its side along
  both arcs.
- **Why:** at `Interval` the circle's centre and axis are brackets, so
  `planes_through` gave each arc a plane of its own, and neither plane read a
  cell that holds both. That is
  `two-arcs-of-one-circle-are-one-plane-only-as-one-value-and-not-to-the-band`,
  closed on main by PR 12092, which the gate's tip `04990b3bc3b` does not hold.
- **Tried, in a scratch tree only:** that row's fix written on the gate's tip
  (the other arc held to the first one's plane by the band; not PR 12092's own
  code). At `Interval` the pair is `Embedded` with 0 splits, the body with 108,
  and the test passes.

## What to do

Take PR 12092 into the gate with the next merge of main, and run
`a_parted_edges_crossing_moves_with_the_model` there. If it passes, this row is
closed.
