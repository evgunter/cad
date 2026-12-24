---
id: a-split-at-the-top-of-a-bosss-rim-or-just-short-of-it-refuses-unread
kind: issue
title: A split level with the top of a touching boss's rim, or 1e-4 short of it, refuses Unread on two edges
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Found by `reachhold/split-reads-a-cap-beside-a-merged-seam`, by a scratch
probe that is not committed. Loud, and older than that change.

## What

The unit disc about `z` over `[0, 1]`, and a round boss along `x` (r 0.3,
centred at `z` 0.5) whose flat cap touches the disc's wall along the
ruling at `(1, 0)` over `z` 0.2 to 0.8. The union builds in either order.
Two kinds of split refuse `Carry { Unread }`:

- **Level with the rim's top or bottom** (`z = 0.8`, `z = 0.2`), where the
  disc's seam is off the ruling and the rim has no vertex on it. The
  record is of the rim and an edge. With a seam on the ruling, or with
  the rim's vertices on it, the same split builds.
- **1e-4 below the top**, by a plane tilted 45° along `y`, wherever the
  seams are. The record is of two edges, or of a vertex and a face for one
  placement.

## Why

Not traced. In the first the cut's new edge in the cap is tangent to the
rim at the touch's end, so the two edges meet to second order. In the
second they cross at a shallow angle, close to that point.
