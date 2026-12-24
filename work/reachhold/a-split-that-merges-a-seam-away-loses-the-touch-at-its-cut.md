---
id: a-split-that-merges-a-seam-away-loses-the-touch-at-its-cut
kind: issue
title: A split that merges away a seam lying along a line touch records no touch at the end it cuts
status: closed
opened: 2026-12-24
closed: 2026-12-24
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

## Closed: 2026-12-24 (`reachhold/split-keeps-a-merged-seams-touch`)

The cause was as "Why" has it, and it was not a matter of seams. The
split recorded the pieces it cut each edge into and not the vertex
between them, and its lineage looked for that vertex at the ends of the
pieces that were left. Now it records the vertex where the split mints it
(`SplitNaming::edge_pieces`), and names it by what the merges and joins
made of it: the cut's vertex where it is still there, and the section's
edge where a merge has taken it. The record is of whichever two cells
those are on the two walls, each pair confirmed on the geometry.

**The class was wider than two discs.** The review found the same loss in
a square-ended rod beside a disc with the seam in either wall, a rod in a
bore, a block on a disc's seam, and the round boss with its rim's vertices
on the ruling, on the disc's seam, for cuts leaning along `x`. All record
both ends now.

**The boolean does not lose one this way.** It records the vertex of each
split beside the division (`boolean::Mints`), and reads it through its
merges and joins (`Descendants::live`). That is by reading: a subtract of
these discs by a slanted block refuses before it reaches a join.

Left: `work/reachhold/a-split-of-a-cap-on-a-walls-seam-refuses-once-the-seam-merges-away.md`,
which refused then, and is closed since.

Row: `sweep/tests/a_touch_beside_its_face_record_is_confirmed_on_the_line.rs`
`a_split_across_a_seams_touch_records_the_new_end_on_each_side`.
