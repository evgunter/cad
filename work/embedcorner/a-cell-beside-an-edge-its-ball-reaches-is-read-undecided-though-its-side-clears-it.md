---
id: a-cell-beside-an-edge-its-ball-reaches-is-read-undecided-though-its-side-clears-it
kind: issue
title: A cell beside an edge it does not meet is read Undecided where its ball reaches the edge; a slab across its chart lines clears it, and frees no body
status: open
opened: 2026-12-24
priority: P3
---


## Finding

`cell_region` (`crates/topo/src/cell_region.rs`) clears a cell of an edge by the
ball about the cell. The ball reaches past the cell's sides, so a cell that ends
just short of an edge is `Undecided` at every depth. Met at the re-posed cap of
`two-walls-near-two-shared-arcs-and-no-shared-vertex-are-read-by-no-pencil`: a cell
3.0e-6 rad wide, 1.95e-6 short of a ruling, whose four quarters each read `Outside`.

## The reading that decides it, built and not landed

Branch `embedgate/cell-region-on-the-rectangle`, `e1c31392bd`, on main of
2026-12-24. Where the ball does not clear a stop, two slabs that hold the cell are
asked, each square to one family of chart lines at its centre, its width read off
the partials over the whole cell. A stop wholly past a face of one, by more than its
certified error, is clear. The branch has the argument, the rows and five mutants.

It is sound on what was tried: beside every edge of `cell_region_bodies`' bodies it
decides 40,315 cells at ε = 1e-9 where the ball decides 16,618, none against the
bodies' closed forms (32,904 against 16,308 at 1e-6; as at 1e-9 at 1e-12).

## Why it is not landed (EMBEDGATE, 2026-12-24)

Nothing needs it. Measured with one binary and a switch, optimised at level 1,
default ε:

| set | splits with | without | CPU with | without |
|---|---|---|---|---|
| topo's integration fast set, 11 questions | 1,458 | 1,458 | 25.4 s | 25.5 s |
| sweep's fast set, 115 questions | 6,976 | 6,976 | 159 s | 153 s |
| 216 slow rows of topo and sweep that ask the question | 2,024,665 | 2,166,622 | 3,373 s | 3,151 s |

Topo's unit fast set takes 129 and 136 s with it, 132 and 133 without (unoptimised).
Sweep's fast set there includes the branch's own check of cells beside every edge.
The slow rows ran three at a time, so their seconds are loose.

Most of the slow rows' fall is one row,
`a_thin_slabs_end_face_is_read_whole::a_thin_slabs_end_faces_are_read_whole_in_every_pose_at_interval`,
from 131,034 splits to none and 10.3 s to 6.6: still a slow row. **No body of it is
freed**: two of its 37 questions spend the budget of 65,536 and refuse without the
slab, and refuse at once with it. Twelve refuse either way, as the row expects. The re-posed cap
is refused with the slab alone, and passes with the pencil through two arcs
(`strip_pencil`) with the slab or without it.

It is worth taking up if a body stops on such a cell with nothing beside it to read.
