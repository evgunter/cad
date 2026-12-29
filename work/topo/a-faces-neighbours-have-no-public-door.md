---
id: a-faces-neighbours-have-no-public-door
kind: issue
title: Nothing public answers the faces beside a face: a caller hops half-edge, mate, loop and face, where topo's own FaceView::edges is pub(crate)
status: open
opened: 2026-12-26
priority: P4
cost: E
---

Found by DEMOS' scene on an imported part (`demos/tour/src/bearingplate.rs`,
`Flange::read`).

A body from a STEP file has no names, so a caller finds its features by shape:
the bores in a mounting face, the bend that joins it to the next. The first
question is always *which faces lie across this face's edges*, and no public
door answers it. The caller composes one:

- `body.face(f)?.half_edges()`, then `body.mate(h)?`, then
  `body.face_of_half_edge(m)?`, and drops the repeats; or
- `query::edges_between(body, f, g)` against every face `g` of the body, which
  is what `query.rs` leads to and walks all of `f`'s loops once a face.

`FaceView::edges` (`crates/topo/src/live.rs`) answers it already, in one walk
that panics on a torn body, as a `FaceEdge` with the face `across`. It and
`FaceEdge` are `pub(crate)`.

**Done when** a caller asks a face for its edges and the face across each, or
for its neighbours, in one public call, and the scene uses it.
