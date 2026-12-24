---
id: a-flush-unions-record-parts-where-an-edges-end-moves-along-its-own-line
kind: issue
title: A flush union is not certified over a real range where a dimension slides a corner, or a whole side, of one block along an edge that both lie on
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
branch: boxfinish/a-flush-union-certifies-where-a-corner-slides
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

In one leaf the three corners and the far side are left undecided, and nothing
parts, first at `EdgePairPose::Parallel`.

- **The far side, and by its look `(0, 0)`, is a T at the moving corner.** The
  pair is an edge that starts at the corner and slides with it, against an
  upright edge of the other block that it crosses. The offset less the overlap's
  half is zero but for the band for every member. It cancels in the leaf's
  algebra where the edge's direction is an exact axis. The edge is read on its
  chord, whose quotient `(b − a)/|b − a|` does not cancel there, and what is
  left is as wide as the box. Up to `c911669b1b` PR 10137 read the edge on its
  planes' axis, and the far side certified in one leaf at 1e-3 and 1e-4. That
  reading lost other leaves. The chord's direction over this box is worth
  one exact number, -1 (traced), and the leaf's algebra is not told so.
- **`(2, 0)` and `(2, 1)` are split and then cross a flip** of
  `EdgePairPose::Parallel`, from Negative to Positive, at 1e-4 and at 1e-5, on
  main as here. Not traced.

A corner of a profile is as ordinary a dimension as a slide.

PR 10113, whose edges kept a line, cured both corners at `x = 0` and is closed.

**Done** when
`a_flush_union_certifies_over_a_corner_moving_along_its_edge_interval` holds
all four corners and the far side.
