---
id: a-flush-union-parts-at-three-of-the-four-corners-that-move-along-their-edge
kind: issue
title: A flush union still parts from its f64 record where one of three of the outer block's corners moves along the edge both blocks share
status: open
opened: 2026-12-24
priority: P1
cost: M
---

The blocks `[0, 2] × [0, 1]` and `[0.375, 1.5] × [0, 1]`, a metre high, with
the x of one corner of the outer block's profile boxed at ±1e-2, so that the
corner moves along an edge that both blocks lie on. `Sym<Interval>`, ε 1e-9.
The intersection takes the `f64` record whole at every corner. The union:

| corner | on PR 10137 |
|---|---|
| `(0, 1)` | the `f64` record whole |
| `(0, 0)` | parts at entry 13045; 2 `EdgePairPose::Parallel` undecided |
| `(2, 0)` | parts at entry 12791, `EdgePairPose::Parallel` Negative at `f64` and Positive over the box; nothing undecided |
| `(2, 1)` | parts at entry 12661, `SpanRead::On` Zero at `f64` and Positive over the box; 2 `EdgePairPose::Parallel` undecided |

Before that PR the edges from the moving corner were read on their chords,
and all four parted. What is left has not been traced. The parting with
nothing undecided says that the two lanes ask in another order, or of
another number of edges, and so is not a matter of width alone.

A corner of a profile is as ordinary a dimension as a slide, and a union
that parts is not certified over any range of it.

**First to try: PR 10372.** It changes how the overlap's witness search
(`boolean/overlap.rs`, `edge_witness`) takes its points: a foot's place that
decides which witness is read next leaves the record, and an undecided one hands
on its escalation. A pick that a box takes and its middle does not, with nothing
left open, is what `(2, 0)` shows. Run the four corners again with it in before
tracing anything.

**Done** when
`a_flush_union_certifies_over_a_corner_moving_along_its_edge_interval` holds
all four corners.
