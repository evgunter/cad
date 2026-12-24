---
id: a-tied-pair-at-a-named-vertex-with-several-ties-is-read-at-the-first
kind: issue
title: tied_apart reads a pair of faces at the first tie tie_between finds at the vertex, where a named vertex keeps several ties between the two faces' edges
status: closed
opened: 2026-12-17
priority: P3
cost: E
closed: 2026-12-22
---

## Finding

Found by EMBEDCORNER's lane `embedcorner/lens-one-vertex` (2026-12-17),
§5 sweep for "an edge's end at a vertex taken from the vertex where the
vertex names more than one end".

`tied_apart` (`crates/topo/src/injective.rs`) takes the tie it reads the
pair at from `tie_between`, which answers the first tie at the vertex
between an edge of the first face and an edge of the second. Where the
gate's point-key naming makes a touch point's copies one vertex, the facts
keep several ties at it between the two faces' edges: on
`split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal`
each face lists six ties at `5v3`, two of them between one pair of edges,
one at each of a closed edge's two ends.

The first tie need not be the one the pieces' presentations are on.
`on_its_tie` is not what catches that: it compares the curve side's edge
with the tie's edges (or their conic) only, so for the shape that names
two ties between one pair of edges, one at each end of a closed edge, it
answers alike for both. What the pair is decided on is `tied_parted`'s
own reading of the two sides' jets, the tie choosing only the plane `ψ`,
the arm and the sign `toward` it checks the bend against; by its argument
a sign read off the wrong tie only refuses a pair whose sides part the
other way. For two loops smooth at the vertex the two ties' parting and
arm are the same at both ends anyway. That is the first review's reading
of PR 9520 (`review/lens-one-vertex.md`, NOTE 2), not pinned by a row. No
row is known red on it; it is a completeness gap, as far as it was read,
not a soundness one.

**What is owed.** Pick the tie the presentations are read at (the corner's
or curve's end, as `LensVertex::tied` does with its `at` ends), or try
each tie between the two faces in turn, and a row with two ties at a named
vertex where the second is the presented one.

## Closed (2026-12-22)

`tied_apart` tries every tie between the two faces at the vertex (`ties_between`): `tied_parted` proves the two sides apart on the plane the tie gives, whichever tie it is, so any one that parts them parts them. The row is `a_pair_is_read_at_whichever_of_its_ties_parts_it`, whose parting tie is stored second. The side read at order two off the other face's own surface is held to every tie of its edge, not to one (`held_to_facts`).
