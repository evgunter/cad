---
id: does-tier-3-prime-refuse-a-ties-edge-lying-in-a-face-across-two-vertices
kind: issue
title: Whether tier 3′ refuses an edge that lies in a face at a record's two tied vertices is not known
status: open
opened: 2026-12-24
priority: P1
cost: M
---

## The question

An edge `e` leaves a vertex along a face, inside the face's corner there. At
one vertex tier 3 reads it (`crates/topo/src/edge_in_corner.rs`): it decides
the edge's bend off the face, or hands on that the edge lies there, or refuses.
Where `e` starts at another vertex, tied to the face's by a record, that module
does not read it. Its doc leaves the pair to tier 3′, as a tie of the solid with
itself. Whether tier 3′ then refuses an `e` that lies in the face was not
checked, on a body or in the code.

## Why it matters

The embedding question holds a tangency to tier 3's fact of it (`tie_parts`,
`crates/topo/src/injective.rs`). Merge 6 takes the length out of that reading
and leaves a sign and a depth
(`work/embedgate/merge-six-readings-that-ask-a-length.md`, ruling 3). An edge
that lies in the face, off it only by a rounding, may then read a strict sign.
At one vertex `edge_in_corner` stands behind the reading. At two nothing is
known to, so merge 6 refuses a tie across two vertices there.

That refusal costs a body that builds today:
`tied_vertex::across_rows::a_tie_at_a_cut_rims_own_vertex_is_found` goes red
with it. Hence P1.

## What is owed

A body: a face with a corner at `V`, and an edge from a second vertex within ε
of `V`, tied to it by a record, that runs inside the corner and curves within
the face's plane, off it only by a rounding. It is to be built, turned off the
axes, at three ε, and finished with the two vertices' record and no record of
the edge on the face.

- If the finish names the edge on the face, that refusal is what the question
  can lean on, and merge 6's ruling 3 can be lifted.
- If it finishes, that is a coincidence no gate reads.
