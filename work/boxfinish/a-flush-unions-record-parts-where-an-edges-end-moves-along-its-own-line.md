---
id: a-flush-unions-record-parts-where-an-edges-end-moves-along-its-own-line
kind: issue
title: A flush union is not certified over a real range where a dimension slides a corner, or a whole side, of one block along an edge that both lie on
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: M
pr: 10873
---

Two blocks a metre high, flush on both long sides and on their floors and tops:
`[0, 2] × [0, 1]` and `[0.375, 1.5] × [0, 1]`. One dimension of the outer
block's profile moves in x, so that what it moves slides along an edge that both
blocks lie on. The document is driven with 16 leaves, ε 1e-9. The union, as
leaves certified on main `8bc90969efe`:

| what moves | half-width 1e-3 | 1e-4 | 1e-5 |
|---|---|---|---|
| the corner `(0, 1)` | 1 | 1 | 1 |
| the corner `(0, 0)` | none | none | none |
| the corner `(2, 0)` | none | none | none |
| the corner `(2, 1)` | none | none | none |
| the far side whole, off the origin | none | none | none |

The corner `(0, 0)` and the far side certified in 4 leaves at 1e-4 and in 1 at
1e-5 on the main that PR 10137 merged into, and part with nothing open there now
(read from history: PR 10373 brought the overlap reading, and it was not run).

**Two causes, both traced to `curve_pair::pose`'s router for two lines.**

- **`(2, 0)` and `(2, 1)`: the nominal alone reads a pair as not apart.** The
  leaning wall's foot, `(2 ± t, 0)` to `(2, 1)`, and the flush block's edge on
  `y = 1` from `x = 1.5` inward stand 0.5 m apart. `screened` measures the gap
  along the first edge only. At `t = 0` the two are square, the second projects
  to one point at the first's end, and the gap reads zero, so `StandsApart` says
  no. At every other member tried the parallel margin says yes. So the `f64`
  record at the nominal is not its neighbours', and no width certifies.
- **`(0, 0)`, `(2, 1)` and the far side: a fixed edge stands on the one that
  slides.** The overlap is read from the sliding end, `a0 + û·((b − a0)·û)`, so
  the box goes in twice: the offset at its middle reads `[0, 2w]` and its length
  `±2w`, where every member has zero. The first leaves `StandsApart` open. The
  second is `beside`'s `Overlap`, whose undecided reading goes with its attempt,
  so the leaf parts with nothing open. The direction `û` reads exactly 1 there
  and is no part of it.

A corner of a profile is as ordinary a dimension as a slide.

**Done** when
`a_flush_union_certifies_over_a_corner_moving_along_its_edge_interval` holds
all four corners and the far side.

## Closed (2026-12-24)

Two lines are asked whether they stand apart along each of the two, and a "no"
rests on the bare reading where the charge for its rounding leaves it open
(`geom_brep::curve_pair`, the router). A touch on the sliding edge is zero as an
expression, and less a charge it is not, so it was decided on its width. All five
certify in one leaf at each of the three widths, and the row above holds the four
corners, the far side, and a block's one side sliding beside a still one.
Turned blocks do not: `a-flush-union-turned-off-the-axes-certifies-over-no-box`.
