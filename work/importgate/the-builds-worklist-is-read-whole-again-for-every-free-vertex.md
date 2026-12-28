---
id: the-builds-worklist-is-read-whole-again-for-every-free-vertex
kind: issue
title: "step-import: the vertex worklist and the edge insertion loop each read everything left again for every step, so a part's import grows as the square of its edges"
status: open
opened: 2026-12-25
priority: P4
cost: E
---


Found by inspection in a code-quality scan; no import was timed.

## What

`build_vertices` (`crates/step-import/src/build.rs`) loops: root every vertex
it can, build every deferred carrier whose ends are built, and only when
neither made progress foot ONE free vertex. Then it starts over: every entry
of `around` is visited, every unbuilt one asked of `iso_end` and `rooted`
again, and every entry of `chosen` visited for a waiting carrier.

A round hole's wall has a free vertex, its seam's end on a rim, so a part has
at least one a hole. With `n` of them the loop runs a small multiple of `n`
times over all the shell's edges and vertices. The visits are cheap where
every face around the vertex is held by the edge's own pair; where one is
not (a graze or a definite no-root leaves the vertex free), `rooted` solves
the same roots, span feet included, at every pass, and answers the same
each time unless a carrier around the vertex was built since.

The insertion loop has the same shape (`Builder::run`,
`crates/step-import/src/assemble.rs`): for every edge it inserts it reads
`remaining` from the front for an edge that grows the tree, then again for a
chord, then again for a self-loop, and removes the one it takes from the
middle of the vector. Once the tree is grown, every chord first reads all
that remain to learn that none grows it. `verify` looks each loop up in a
list of those already seen.

`one_record` (`crates/step-import/src/one_record.rs`) reads every pair of the
shell's plane and round records for a link, each face of the two placed on
the other's record: the same growth, in records.

## What would close it

Ask a vertex again only when a carrier ending at it was built since its last
answer, and look for ready deferred carriers among the edges at the vertices
just placed. The order that placements are made in is the answer's (a free
vertex is footed in id order, after everything fixed), and must not change.
For the insertion loop, a
ready set for each pass keyed by edge id, filled as a vertex is built, takes
the same edge the scan does. Time a plate with some thousands of holes first: if it is not seen there,
close this.
