---
id: a-vertex-within-eps-of-a-face-is-read-by-where-its-edge-continued-meets-it
kind: issue
title: A vertex within ε of a face is read by where its edge, continued, meets it
status: closed
priority: P2
opened: 2026-12-15
closed: 2026-12-23
cost: H
pr: 9771
---


The edge–face lane places a spline edge's end that reads ON a face by
where the end piece's polynomial, continued past the end, meets the
face: `past_the_end` decides the continuation's reach times its sup
speed against the band (`spline_composite_end_stretch`,
`crates/geom-brep/src/curve_face/composite/walk.rs:1465`; the rule is
documented at `walk.rs:1400`). Where the edge leaves the face at a
shallow angle, a vertex within ε of the face has its continuation's
meeting past ε along the edge, and the crossing escalates
(`Crossing(OnEdge)`), although the vertex's own distance is decided
Zero (D4) and the edge is one-signed inward.

Seen on sweep's census row
`a_shallow_walls_rim_within_eps_of_a_brick_builds_or_refuses_typed`
(`crates/sweep/tests/spline_subtract_intersect_census.rs`): a loft
flaring from radius 1 to 11 over a metre, its seam ruling rising a
tenth from the rim, against a brick whose top stands `0.1ε` below the
rim. The rim's row builds as the edge (PR 9337's rule); the seam's end
reads ON, and its continuation meets the brick's top `1.005ε` along
it, in band, so both unions refuse typed at
`spline_composite_end_stretch`. At `0.05ε` below, the meeting lies
`0.5ε` along and both unions build closed at the closed form.

This is PR 9337's sign fork in the vertex's lane: within ε the vertex
is on the face, and where it meets the face is the vertex, not a point
on a continuation that is no part of the edge. Whether the lane can
read it so with a certificate local to the end (the edge one-signed
inward with a margin, no crossing of the piece) is the question; the
census row pins the refusal until then.

## 2026-12-22: answered by SCALAR's unit `a-recorded-end-is-crosss-meeting`

`past_the_end` now reads an end ON as the end's meeting, by the vertex's own distance (DL5.2). The continuation only bounds the meeting's outward arc. The census row's `0.1ε`-below case builds closed at the closed form on both unions (`a_shallow_walls_rim_within_eps_of_a_brick_builds_or_refuses_typed`, re-pinned in the same PR). The row can close at that PR's merge.

## Closed by PR 9771 (2026-12-23)

As the section above says: a vertex within ε of the face is on it, at that vertex, and the census row builds.
