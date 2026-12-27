---
id: a-loops-edges-left-unread-over-a-box-start-a-search-that-takes-gigabytes
kind: issue
title: A loop's line and tangent arc left unread over a box start a nested search that takes gigabytes, so an L whose fillet radius moves kills the process once cut
status: dispatched
opened: 2026-12-25
priority: P1
cost: H
---


**The document.** The L of `a-cut-of-an-l-whose-walls-draw-equal-flips-the-order-of-the-joins-pairs`, its corner fixed
and its fillet's radius `0.2 + s`, extruded 1 m and cut by a slab. One evaluation at `Sym<Interval>`:

| `s` | ends | peak |
|---|---|---|
| 0, at `f64` | builds, 0.02 s | |
| ±1e-6, ±1e-5, ±2e-5 | builds, 1.5 to 2.2 s | 0.23 to 0.25 GB |
| ±5e-5 | stopped at 30 s | 4.0 GB |
| ±1e-4, ±3e-4, ±1e-3 | out of memory at a 4.5 GB limit, 21 to 25 s | |

So it is one evaluation and not the drive. Driven at ±1e-5 it certifies in one leaf. The L whose wall moves by ±1e-3 dies in its
drive at the same place, at 9 GB.

**Where it goes.** Stack samples of both, each of them past the build: the subtract's finish, tier 3's `loop_self_meetings` →
`census::meet_unlogged_past` → `curve_pair::apart_past_ends` → `past_ends` → `clear_of` → `Piece::across`, interning symbolic nodes.
The pair is an edge and its neighbour that share an end. On the one leaf that names its finding (wall, `s` in `[-1e-3, -1e-4]`, refused in 2 s) `meet` stops at
`EdgePairPose::LevelArc`, unsettled: over the box, the stretch on which the arc is within the band of the line is not shown shorter than half a
turn. Then the search is asked whether the two are clear past the end they share.

**What it grows with.** The pieces tried. The search halves one edge until each piece is clear of every part of the other,
and each piece halves the other in turn, each walk with a budget of its own (`bisect::PIECE_BUDGET`, 4,096). Every piece
interns its nodes for the session. Where the box is what is wide, halving a piece does not help (read, and not counted). Memory grew
from 1.1 to 6.3 GB in 27 s, and no run was seen to end.

**Neighbours.** `after-two-arcs-are-left-unread-over-a-box-a-search-spends-seconds-and-settles-nothing` is this search on
another pair, at 8.5 s. `work/embedsmooth/a-touch-over-a-box-wider-than-its-first-order-read-still-costs-gigabytes` (closed) is
another reader with the same shape; its cure, a piece is not halved where the box alone is what is wide, is the model.

**The cure, in two parts.**
- The search gives up where halving cannot help, under one budget for both walks. Its "not shown" refuses the leaf, which
  splits: sound, since only a "yes" is used. That ends the memory and certifies only leaves of about ±2e-5.
- `LevelArc` reads a tangency that every member has. A line tangent to its arc by construction stands a radius from its
  centre, so the residual's constant is an identity. Read so, a leaf of ±1e-3 may answer without the search. Not tried.

**Done when** the evaluation at ±1e-3 ends in seconds within 1 GB, and the document certifies at ±1e-3 in 12 leaves or a
row says what is left.
