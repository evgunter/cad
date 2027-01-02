---
id: a-slanted-cut-refuses-a-small-move-as-off-its-region
kind: issue
title: A rod's slanted cut refuses to move by a hair, its moved edge read as outside its region, where a larger move goes through
status: closed
opened: 2026-12-29
closed: 2026-12-29
pr: 12328
priority: P0
cost: E
---

Found by random moves of flats across two joined rods, beside
`work/shell/a-flats-edge-across-a-rod-joint-refuses-as-if-its-corners-passed.md`.
Run, not only read, at an ε of 1e-9.

**A plain round rod, its end cut aslant, refuses to have that cut moved by a
little.** A rod of radius 1 m with the cut 57° or 69° off square: moved by 3 mm
out or 0.4 mm in it refuses, and by 100 mm out it goes through. At 17° off
square all three go through. The words are "the moved edge left the region its
section was read over. There is no way through yet"
(`ReplaceFaceError::MovedEdgeOffRegion`).

On joints of two rods, 17 of 238 random moves refused so. In 16 the direct cut
has the same edges and corners. All were of tilted flats, by 0.4 mm to 22 mm on
rods of radius 1 m or less.

**Cause.** The cut's edges are arcs of an ellipse. The moved edge is held inside
a ball about the old one, widened by twice the move's slide
(`replace_face::stands_inside`). How far the edge stands from the ball's centre
came from the arc's four pieces, each held in a parallelogram that overshoots
it by the piece's bulge (`geom::cover`, `HeldArc::farthest_from`), and on a long
ellipse that is a good share of its length. In one body the ball is 2.871, the
farthest of points along the edge 2.858, and the bound was 2.967. A large move
widens the ball past the overshoot, and a small one does not.

## Done when

A slanted cut of a plain rod, and a tilted flat across a joint of two, move by
a hair both ways to the volume of the body cut there, with rows.
