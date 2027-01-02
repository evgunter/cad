---
id: a-cut-of-two-overlapping-pieces-refuses-where-a-third-ties-an-edge-of-one-to-a-face-of-the-other
kind: issue
title: A cut or a union of an assembly refuses as a kernel defect where two pieces overlap and a third piece's records tie an edge of one to a corner of a face of the other
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: M
---

## Finding

Three pieces, assembled:

- `p`, the prism on ring `(0, 0), (2, −1), (2, 1)` in `(x, y)`, z 0 to 1;
- `q`, the prism on ring `(0, 1), (1, 0), (1, 2)` in `(y, z)`, x −1 to 1;
- `s`, the prism on ring `(0, 1), (−1, 2), (−1, 0)` in `(y, z)`, x −1 to 0.

`p` and `q` overlap. `s` rests on `p` at one corner, `(0, 0, 1)`, and on `q`
along `q`'s edge through that corner. A subtract of any box that meets one of
the three refuses, `[1.5, 3] × [−2, −0.5] × [−1, 0.5]` among them:

    EdgeInFace { gap: Crossed }
    "the edge's faces leave the line on opposite sides of the face. There is
     no way through: this is a kernel defect; report it"

`p` and `q` alone, cut by the same boxes, build.

**The cause.** After the cut, `part_riders` (`crates/topo/src/boolean/slit.rs`)
looks in the whole result for an edge lying in a face, and asks about an edge
and a face that the records tie at a point. `s`'s corner is recorded on `p`'s
corner and on `q`'s edge, so `q`'s edge is asked about against `p`'s top face.
It does lie in it, and its two faces do go to opposite sides, because `q` and
`p` overlap there. `walls_inside` calls that a defect. It is one between two
sheets of one material, and it is an ordinary overlap between two pieces.

Two pieces are enough where one is several solids, one of them overlapping the
other piece and the next resting on it. Before
`a-touch-beside-an-overlap-is-not-said` the census recorded nothing between two
such pieces, and the cut built.

## Owed

The parting reads an edge against a face only where the two bound one
material. An edge of one piece that lies in a face of another piece it
overlaps stays one edge.

## Read 2026-12-26 (nothing run)

Where the parting could tell two pieces apart (`crates/topo/src/boolean/slit.rs`):

- `riders` picks the faces an edge is asked about: from the records at its
  two ends (`on`, through `partners`), the edge-face records, and
  `crossed_faces`. It then drops the edge's own two faces and any face on the
  same surface key as one of them. It never compares solids.
- `holding` and `walls_inside` do not compare them either, and `part_riders`
  is their caller for the whole result body (two calls, both in
  `boolean/ops.rs`, each just after `share_recorded_points`).
- `Body::solid_of_face` gives the solid of each face, and `census.rs` has
  `in_one_solid(body, edge, face)`, private to that file, for the same
  question. `riders`' `faces.retain` is the one place all candidate faces
  pass through before a geometric reading.
- Not read: whether every parting the operation needs today is between two
  faces of one solid by the time `part_riders` runs. A filter by solid is
  right only if it is.

Next step: settle that last point, then run this row's three pieces.

## Closed (2026-12-25, `bypiece/boolean-per-solid-2`)

The parting reads an edge against a face only where the two can bound one
material: not where they are on two shells, each of another solid of one
operand (`of_one_material`, `crates/topo/src/boolean/slit.rs`). A cut's tool
is the exception: the walls that it leaves bound the target, so an edge of one
of its solids can part the target along a face of another. The scene above is a row,
`a_cut_of_one_of_three_pieces_a_record_ties_together_builds`
(`crates/topo/tests/a_boolean_of_overlapping_solids.rs`): a cut of any one of
the three builds, in one run and solid by solid.
