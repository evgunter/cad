# Fork 12 — addendum 33: cell A's one fold round, traced (2026-12-14)

The same for both of you. Both of you said yes to addendum 32 as
written, and both read the lane's figures as inside the bounds; that
text stands. Both of you asked the same fact of the ×100 cell (does
the on-point cell at δ 0.1 take the round too); the lane has it.

One held item is in, at the foot word for word, unchecked by me.

## What the lane reports, in short

Under run-wide end lines, the split-equator cell at r 0.05,
c 0.8798… takes one fold round on face 1v11 at both tolerances, two
folded triangles (a mirror pair), and then meshes. On today's main the
same cell refuses on that face.

Each folded triangle is **two lattice nodes and one boundary vertex**.
The vertex (B7; B9 its mirror) is the far end of a short rim of the
neighbour, imported run-wide. The face does have a column through it.
But the node on that column, on the face's only row, is **not laid**:
`BOUNDARY_CLEARANCE` drops it, being 0.573° from the vertex in v where
the clearance is 2.81° (a sixteenth of the 45° row step). So the two
nodes either side on that row are joined across the vertex.

## What I ask

1. Does this change a word of the page's paragraph? As I read it
   (check me): the clause "no end of a rim stands strictly between two
   neighbouring lines" is met here, since the line is there. What
   folds is between two neighbouring NODES of a row, after the
   clearance has taken the node on the end's own line. The principle
   speaks of lines; the fold is about nodes.
2. Is the one round within what you would send to Ev as "cured", or is
   the dropped node something the means should say (a line through an
   end whose node the clearance drops), or a send-back?
3. The `For Ev`'s bracket "⟦(one fold round, cured)⟧", in your words,
   if it needs more than those four.

---

## The lane, word for word (held item 2)

Item 2 (cell A's 1v11 fold round under run-wide). Removal off, probe 520aabce59 plus one dump line, not committed.

Which cell: the round is at r 0.05, c 0.8798132873388229 (the cell at c 0.9238 does not fold). At δ 1e9 and at δ 1 it is the same: 1 fold round, 2 folded triangles, then the face meshes, tris 222, check_mesh ok. At the same cell, today's main (no removal) and the unit's rule both refuse with FoldedTriangle at 1v11: 304 and 432 FOLD lines across the two δ values.

The two triangles (a mirror pair):
- N0(−331.620°, −45°), N1(−330.160°, −45°), B7(−333.198°, −44.427°)
- N10(−28.380°, −45°), N9(−29.840°, −45°), B9(−26.802°, −44.427°)

The corners by kind:
- N0 and N1 (and N10, N9) are lattice nodes on row −45 (1v11's only row).
  - −331.6198 and −28.3802 are the ends of 1v11's own rim 10v5 (B5 and B6).
  - −330.1597 and −29.8403 are imported: they are the ends of 2v5's rims 13v7 (B8) and 30v1 (B10).
- B7 and B9 are B-rep vertices: the corners where 28v1 meets 25v1, and where 17v5 meets 27v1. 28v1 and 17v5 are short rims along v −44.427.
- So each triangle is two lattice nodes and one boundary vertex. The signed rule does not apply (it needs one node and two boundary points); the cure at the centre takes it.

Against 1v11's lines:
- The arm does give 1v11 a column through each vertex: −333.1981 and −26.8019 are the far ends of 28v1 and 17v5, imported run-wide. They are in FACE_COLS for 1v11 (I dumped it: they are inside u0..u1 = −360..0).
- But the node on that column at row −45 is not laid. It is dropped by BOUNDARY_CLEARANCE (1/16 of the node's own step). The v step there is 45°, so the v clearance is 2.81°, and B7 is 0.573° above the node.
- No row passes through B7's v −44.427. So the corner has a column but no node on it. The arm's line is there; the clearance takes the node.
- On today's main the same vertex folds in a different way: B20(−315,−90), B21(−270,−90), B7 are three boundary points on rim 6v1 and the vertex.

Run-wide at this cell: one run of 4 faces (1v11, 2v5, 3v1, 6v1); n = 8, set by 1v11's lattice; route_disagree 0; end_served 0; laid_once 4; cols_merged 0. The shortest rim piece is 3.245e-2 of a step, on 6v1, 8v1, 5v1, 10v5, 30v1 and 13v7.

Next: item 3 (floors run-wide, and which function raised the full-circle rims to 20).
