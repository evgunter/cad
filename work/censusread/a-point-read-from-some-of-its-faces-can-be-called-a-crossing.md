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

Found by reading, while `record-sides` was built. A body that is refused so
for the first of the two is below.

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

## A sound assembly refused for it (2026-12-29)

By the public operations, at ε 1e-9, 1e-6 and 1.37e-12, in both orders:

- the block -2 ≤ x ≤ 2, -3 ≤ y ≤ 1 over z -2 to 2;
- less a groove along z, the prism over (0, 0), (1.5, 3), (-1.5, 3), z -4 to 4;
- less a tunnel along x, from -4 to 4, whose section in (y, z) is (0, 0),
  (-1, 0.5), (-1, -0.5). Its ridge touches the groove's floor line at the origin,
  from inside the block, and nowhere else. The result is one solid at rest, with
  that touch on record;
- and a wedge standing in the groove, the prism over (0, 0), (0.2, 0.8),
  (-0.2, 0.8), z -1 to 1, its edge along the floor line.

The two share nothing. `finish_assembled` says `TouchInterference` of the
tunnel's ridge and the wedge's edge at the origin. `TouchSite::links` reads the
crossing of the two (`EdgeCross`), and `Link::touch_on_edge` gives the block the
ridge's two faces, whose material holds the groove. The floor line's own two are
left out. With the ridge 0.1 lower the assembly is clean.

The same operands' union builds, in both orders, of two solids.

## Why P2

The design page marks both *Not yet*. Each takes three cells at one point
where two would be the ordinary case, and nobody is known to need it. It was
ranked before the scene above was built.

## Owed

Gather the point's faces from every touch vouched for there, for two solids
as for one, and read the faces between by the same gathering.
