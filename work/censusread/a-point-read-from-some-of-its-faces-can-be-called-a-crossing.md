---
id: a-point-read-from-some-of-its-faces-can-be-called-a-crossing
kind: issue
title: A touch at a point is read from only some of the faces there in two cases, so a rest can be called a crossing
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [the-edge-edge-and-point-record-confirms-read-no-material-sides]
---

## What

C2 (`crates/topo/README.md`) reads a point "from every face that each has
there". Read from some of them, a rest can look like a crossing: a solid
that is hollow just behind its wall has two faces at the point, and the
hollow's wall alone says that its material runs on past the outer one.

Found by reading, while `record-sides` was built. No body has been built
that is refused so.

- **Two solids' edges crossing inside both** (`TouchSite::EdgeCross`,
  `TouchSite::links` in `crates/topo/src/census.rs`): each side is the two
  faces of the one edge. Where one solid has another edge, face or vertex
  at the same point, that is left out. Inside one solid the touches at one
  point are joined (`census/inside_edges.rs`, `SelfTouch::absorb`); between
  two they are not.
- **A face between two that touch at a point inside both**
  (`census::a_face_between`): it is looked for among the faces that have
  the point inside them. One that has it on its boundary is not found, so
  the two are read as neighbours.

Both refuse a body that is right, and pass none that is wrong.

## Why P2

The design page marks both *Not yet*. Each takes three cells at one point
where two would be the ordinary case, and nobody is known to need it.

## Owed

Gather the point's faces from every touch vouched for there, for two solids
as for one, and read the faces between by the same gathering.
