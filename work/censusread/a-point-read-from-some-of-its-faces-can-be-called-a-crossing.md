---
id: a-point-read-from-some-of-its-faces-can-be-called-a-crossing
kind: issue
title: A face between two that touch at a point is not found where it has the point on its boundary, so the two are read as neighbours
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [the-edge-edge-and-point-record-confirms-read-no-material-sides]
---

## What

C2 (`crates/topo/README.md`): two faces that touch at a point inside both are read
for their sides, unless a third face there lies between the two
(`census::a_face_between`). It is looked for among the faces that have the point
inside them. One that has it on its boundary is not found, so the two are read as
neighbours. That refuses a body that is right, and passes none that is wrong.

Found by reading, while `record-sides` was built. No scene is known.

## What it takes

Not the gathering of `census::cells_at`, which answers which cells of one named
solid hold a point. Here the solid between is not known, and what is asked of its
face is an order: `clear_of` reads a face with the point inside it, by the pair's
curvatures (`point::face_face`). A face that ends at the point covers only a
sector about it, so it parts the two only where its solid's other faces at the
point cover the rest. That is a reading that nothing here has.

## Why P2

The refusal is loud. It takes three curved faces at one point, the middle one
ending there, and nobody is known to need it.

## Done of it: two solids' edges that cross (2026-12-29)

`TouchSite::EdgeCross` read each solid from the two faces of its one edge. By the
public operations, at ε 1e-9, 1e-6 and 1.37e-12 and in both orders, that refused a
sound assembly: a block with a groove, a tunnel whose ridge touches the groove's
floor line from below, and a wedge standing in the groove. It is read from every
cell of both solids now (`census::cells_at::from_every_cell`, and the suite
`two_solids_crossing_at_a_point_are_read_from_every_cell_there`). What a curved
wall there leaves is `a-round-wall-over-a-ridge-leaves-a-sound-pair-a-crossing`.
