---
id: a-slanted-split-at-or-just-short-of-a-line-touchs-end-refuses-unread
kind: issue
title: A split leaning along x through the end of a boss's touch, or 1e-4 short of the end, refuses Unread
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by `reachhold/split-reads-a-cap-beside-a-merged-seam` and its
review, by probes that are not committed
(`r5_probes::r5_end_alone` on that branch's `-review-probes`). Loud, and
older than that change.

## What

The unit disc about `z` over `[0, 1]`, and a round boss along `x` (r 0.3,
centred at `z` 0.5) whose flat cap touches the disc's wall along the
ruling at `(1, 0)` over `z` 0.2 to 0.8. The union builds in either order.
Two kinds of split refuse `Carry { Unread }`, in either order, with the
disc's seam on the ruling or off it:

- **Through the touch's end, leaning along `x`**: the plane's normal is
  `z + 0.5x`. Through `z` 0.8, wherever the rim's vertices are, on an edge
  and a face. Through 0.2, with the rim's vertices off the ruling, on two
  edges; with them on it, it builds.
- **1e-4 below the top**, tilted 45° along `y`, on two edges, or on a
  vertex and a face for one placement.

A split leaning along `y` through the end builds.

## Why

Not traced. A level cut through the end refuses for a cause that is:
`work/reachhold/a-cut-at-the-level-of-a-line-touchs-end-refuses-unread.md`.

## Read 2026-12-26 (nothing run)

For the cases that refuse on two edges, likely the same gap as the sibling
row's: `confirm_edge_edge` (`topo/src/census.rs`) is not handed the records
beside it, so it never reads the tangent line. For the case on an edge and a
face, `confirm_edge_face` does try the line
(`point::edge_on_tangent_line`), but falls back to `point::edge_face` where
that answers `None`. By its doc it does so where the edge "passes the line
within the band's strip", "runs along it" or "does not read against it".
Which of these the leaning edge meets needs a run. Print that function's
answer first.
