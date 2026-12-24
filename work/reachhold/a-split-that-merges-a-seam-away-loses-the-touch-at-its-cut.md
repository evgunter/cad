---
id: a-split-that-merges-a-seam-away-loses-the-touch-at-its-cut
kind: issue
title: A split that merges away a seam lying along a line touch records no touch at the end it cuts
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by `reachhold/subtract-cuts-a-line-touch`, outside its fence: a
split, where that change is the boolean's.

## What

`crates/topo/README.md` C3: "A record of the touch at each end bounds
it, unless it closes." A split can finish without one.

Two unit discs about `(0, 0)` and `(2, 0)`, `z ∈ [0, 1]`, kiss along the
ruling through `(1, 0)`, and one or both have a seam on that ruling. Split
by the plane through `(1, 0, 0.5)` or `(1, 0, 0.8)` with normal
`(0, 1, 1)/√2`, each side holds the face–face record and the record of its
old end, and nothing at the cut. Split by a level plane, or with both
seams off the ruling, each side records the cut's end.

## Why

The slanted plane leaves each side a wall whose two halves the split
merges, and the seam between them goes. The union's record was the seam's
edge in the other wall. The seam's pieces are then read as the merged
wall, which lands the face–face record. The vertex that the cut made on
the seam went with the merge, so the seam's division names no cell at the
cut (`minted` is empty), and no pair of cells is read there
(`splitting/finish.rs`, `Sides::lineage`; `boolean/records.rs`,
`landings`). The row landed elsewhere on that side, so nothing refuses.

## Owed

The record at that end: the two section edges, one on each wall, touch
there. The level split has them.
