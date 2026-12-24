---
id: a-flush-union-parts-at-three-of-the-four-corners-that-move-along-their-edge
kind: issue
title: A flush union is not certified over a real range where a dimension slides a corner, or a whole side, of one block along an edge that both lie on
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Two blocks a metre high, flush on both long sides and on their floors and tops:
`[0, 2] × [0, 1]` and `[0.375, 1.5] × [0, 1]`. One dimension of the outer
block's profile moves in x, so that what it moves slides along an edge that both
blocks lie on. The document is driven with 16 leaves, ε 1e-9. The union, as
leaves certified:

| what moves | half-width 1e-3 | 1e-4 | 1e-5 |
|---|---|---|---|
| the corner `(0, 1)` | 1 | 1 | 1 |
| the corner `(0, 0)` | none | 4 | 1 |
| the corner `(2, 0)` | none | none | none |
| the corner `(2, 1)` | none | none | none |
| the far side whole (review 2 of PR 10137, off the origin) | none | 4 | 1 |

On main before PR 10137 it is the same but for the first row, which was none, 4
and 1. The intersection and the difference certify in one leaf everywhere.

- **`(2, 0)` and `(2, 1)` part from the `f64` record at every width**, on
  `EdgePairPose::Parallel`, Negative at `f64` and Positive over the box. A leaf
  that parts is refused and never split, so no width helps. The two builds ask
  in another order, or of another number of edges. Not traced.
- **`(0, 0)` and the far side are left undecided**, first at
  `EdgePairPose::Parallel` for the far side at 1e-4 (4 open). Its planes'
  direction does not move there. Inferred and not traced: how far the
  edge's far vertex stands off that direction is a difference of two moving
  coordinates, zero for every member and wide in value, and the door narrows by
  the value.

A corner of a profile is as ordinary a dimension as a slide.

**First to try: PR 10372.** It changes how the overlap's witness search
(`boolean/overlap.rs`, `edge_witness`) takes its points: a foot's place that
decides which witness is read next leaves the record, and an undecided one hands
on its escalation. A pick that a box takes and its middle does not is what
`(2, 0)` looks like. Run the table again with it in before tracing anything.

**Done** when
`a_flush_union_certifies_over_a_corner_moving_along_its_edge_interval` holds
all four corners and the far side.
