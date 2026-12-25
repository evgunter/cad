---
id: the-builds-worklist-is-read-whole-again-for-every-free-vertex
kind: issue
title: step-import: the vertex worklist reads every edge and every unbuilt vertex again for each free vertex, so a build's cost grows as the square of them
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

## What would close it

Ask a vertex again only when a carrier ending at it was built since its last
answer, and look for ready deferred carriers among the edges at the vertices
just placed. The order that placements are made in is the answer's (a free
vertex is footed in id order, after everything fixed), and must not change.
Time a plate with some thousands of holes first: if it is not seen there,
close this.
