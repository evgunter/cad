---
id: a-planes-corner-of-two-line-edges-beside-a-curve-and-a-vertex-alones-two-lines-are-read-by-no-corner-reading
kind: issue
title: a plane face's corner of two line edges, and a vertex shared alone by two lines, with a curve in the cell are read by no corner reading
status: open
opened: 2026-12-04
priority: P3
cost: M
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/coordinate-line-corner`
(PR 8159, 2026-12-04), in its §5 sweep. That lane gives a curved chart's
corner of two coordinate lines a `Reading::Line` (`injective.rs`,
`reading_in`'s chart arm, the other edge's segment by `wall_paths`), so
a cell holding the two lines and a curve, which the chart's clips do not
read, is read through `beside_wall`'s three-wall arm. Two siblings keep
the old gate:

- **A plane face's corner of two line edges.** `reading_in`'s plane arm
  returns `None` where the other edge is not curved (`if !curved(o) ||
  whole`). `present_plane` sends a cell holding any curve to
  `curved_walls` first, so a cell holding the shared line, a short line
  leaving the vertex and a curve leaving that line's far end reaches
  `beside_wall`'s three-wall arm, where the pair of lines has no
  reading: `Local` while the cell holds all three. `present_plane`'s own
  strip corner reads the two lines only where no curve is in reach.
- **A vertex shared alone by two coordinate lines**, with a curve in the
  cell: `corner_of` makes the corner `alone`, and `reading_in` reads no
  `alone` corner; `vertex_corner_in` reads a line and a curve only.

## Evidence

None measured: in the window cut
(`reach_split_gate_window::a_cut_clear_of_the_faces_window_splits`,
census door, `f64`) every refusal of the shape — two lines and a curve
in the cell, beside a shared vertex — was the cylinder's, which PR 8159
reads. A witness is owed before this is worked.

## What a fix needs

The plane arm: `present_plane_corner` reads its other edge by
`leaves_line` over the plane's affine chart, so a straight other edge's
segment (`wall_paths` gives the plane's line edge's) would go through
the same way, as PR 8159's chart arm does. Check the arm order against
`present_plane`'s strip corner (`at_a_corner`) first.
