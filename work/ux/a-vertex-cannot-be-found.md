---
id: a-vertex-cannot-be-found
kind: issue
title: a frame mate's point seat fills only from a vertex pick, and vertices are not drawn and are hit only within a few pixels of an edge's end
status: closed
opened: 2026-12-18
priority: P1
cost: M
refs: [edge-picking-is-unforgiving]
branch: ux/mate-marks
pr: 9789
closed: 2026-12-23
---


## Finding

Found by Ev mating a straight hollow tube to a hollow elbow in the viewer, in chat (2026-12-18). Ev changed the mate to a frame mate: "it's not clear how to set the
point", then "how can i find a vertex?". A frame mate's point seat
fills only when a vertex is picked. Vertices are not drawn, and the
pick answers a vertex only where an edge already won and the cursor is
within `VERTEX_PICK_RADIUS_PX` (6 physical pixels, `pickindex.rs` 319)
of that edge's end.

## Fix

While a row with an empty point seat is focused, draw the candidate
vertices (dots on the bodies), widen the vertex radius there, and light
the vertex under the cursor before the click. Say on the seat what
fills it ("pick a corner or the end of an edge"). The edge half of the
pick's tolerance is `edge-picking-is-unforgiving`.
