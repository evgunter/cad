---
id: a-fold-back-past-a-short-curved-next-edge-certifies-a-crossing-beside-the-vertex
kind: issue
title: The fold-back past a short curved next edge drops part of the face, so two faces that cross beside a vertex are certified apart
status: closed
opened: 2026-12-29
priority: P0
cost: H
closed: 2026-12-29
branch: embedgate/fold-back-off-the-near-side
pr: 12100
---


## Finding

Found by the review of PR 12059, which widened the hole, and then on main
`17b15543f9c`. The fold-back past a curved next edge is PR 11539's.

A spline has no form past its vertex. Where the next edge `O` does not run on
with the shared edge `E`, `graph_read` stops the cell's rectangle `R` at the
vertex's column and drops the rest, on the argument that the rest holds none of
the face. That is false where `O` leaves `R` by its near side, the one across
from the face: then all of the rest is face. A partner that crosses the face
there is certified apart from it.

**What it takes on main.** `O` is read over 1/64 of itself, and may stray onward
by ε. An edge up to about 64 ε long never strays farther, and a longer one does
not where it runs nearly square to the columns. The cell has the vertex on or by
its side, and holds no other vertex.

**Measured.** A curved wall and a plane that cross clear of their shared edge, of
the faces' other edges and of the cells: with the vertex on the cell's side, 42
of the 92 pairs whose cell holds the corner alone are certified, both ways round,
crossing up to 23 ε deep, with next edges of 40 to 180 ε. The bodies are sized in
ε, and the count is the same at 1e-9, 1e-6 and 1.37e-12.

**A second oracle**, the turned-corner lane's (`probe_fold`, on
`scratch/embedgate/probe-fold`), asks a presentation which points of the face it
leaves out. Over 6,000 draws at 1e-9, 11 of main's 1,132 fold-backs leave out
part of the face, up to 87 ε deep, and 8 of 997 over a turned axis. With the fix
none does, and 1,119 and 984 are left: 2 and 5 sound ones are lost.

**Not shown: a whole body falsely embedded.** The crossing has to lie in cells of
that one kind. None was looked for.

**The straight next edge's fold-back is sound:** it takes an edge decided never to
step onward.

## The fix

The rest of `R` is off the face where a path that meets no boundary joins it to a
point known to be off the face: from just past the vertex to `R`'s near side, and
along that side. So each piece of `O` in `R` is asked to rise from the near side
or to be past the band off it, and the fold-back is not taken where that is not
decided (`leaves_curve_as`, in the walk that reads which side `O` leaves to).

That walk also has to read `O` at the vertex, and did not where `O` is stored from
a hair outside `R`:
`a-corners-other-edge-that-meets-the-cell-nowhere-is-read-as-leaving-onto-its-side`,
fixed with this.
