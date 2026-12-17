---
id: a-tied-pair-at-a-named-vertex-with-several-ties-is-read-at-the-first
kind: issue
title: tied_apart reads a pair of faces at the first tie tie_between finds at the vertex, where a named vertex keeps several ties between the two faces' edges
status: open
opened: 2026-12-17
priority: P3
cost: E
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
`on_its_tie` then refuses the curve side, so the reading fails safe:
`tied_apart` answers `false` and the pair is parted by another arm or
refused. No row is known red on it; it is a completeness gap, not a
soundness one.

**What is owed.** Pick the tie the presentations are read at (the corner's
or curve's end, as `LensVertex::tied` does with its `at` ends), or try
each tie between the two faces in turn, and a row with two ties at a named
vertex where the second is the presented one.
