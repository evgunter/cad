---
id: present-walls-refuses-the-read-wall-images-far-end-in-reach
kind: issue
title: a torus cell holding both ends of a short wall image shared between two corners is read by no presentation: present_walls admits the corner's vertex alone
status: open
opened: 2026-12-03
priority: P3
cost: M
---

## Finding

Found by EMBEDCORNER's lane `embedcorner/short-shared-edge` (PR 8126,
2026-12-03) in its §5 sweep for corner readings that refuse the read
edge's own far end. That lane admits the far end `V′` of a short read
edge, with the edge `O′` leaving it, in the two line corners
(`injective.rs`: `far_corner` through `corner_reach`, in
`present_line_corner` and `present_plane_corner`). `present_walls` reads a
torus corner of two wall images as one run, and its reach admits the
corner's vertex alone: `only(piece, &Local::of(b, ball, band), &[c.read,
c.other], &[c.vertex])` (`injective.rs`, `present_walls`, about :7138).
So a cell holding both ends of a short wall image shared between two
corners, with a second corner at `V′`, refuses `Local` at every depth,
the shape the closed row
`a-short-shared-edge-between-two-corners-is-read-by-no-corner-reading`
fixed for a straight read edge.

No census witness reaches it (the lane's window cut and band reach none),
so it is filed at P3: by the class rule, not by a measured refusal.

## What a fix needs

The run reading is not the line reading: its `R` is the run's columns, and
the run passes both column ends of the run it reads. A wall image short
enough to sit with both ends in a cell would be read as `E` up to `V′` and
`O′` onward, a run of three (`curve_onward`'s shape). Trace a body first:
a ring torus cut so that a spiric oval's arc between two vertices is a
rounding long.
