---
id: a-mirrored-walls-corner-against-a-foot-face-that-shares-its-rim-elsewhere-is-undecided-at-interval
kind: issue
title: Mirrored, a wall whose corner touches the rod's foot face at a vertex, and which shares a rim edge with it elsewhere, is undecided at Interval
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Finding

Found on `borders/merged-walls-in-any-order` (PR 11252), which gives this
body fewer faces than main. The body is valid and builds, and the at-rest
gate does not ask the embedding question yet, so nothing refuses by it.

The body is `rod_on_a_half_rod` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`: the half rod
of radius 1 about z, y >= 0, z from 0 to 2, united with the rod of radius 1
about z, z from 1 to 3, whose two arcs meet at azimuths 1.3 and 1.3 + π. It
is then mirrored across the plane through (0.1, -0.2, 0.4) with normal
(1, 2, 3). At `Interval` `clearance::injective` answers

    Refused(Uncertified { a: 3v1, b: 5v3, shared: Vertex(6v1), arm: Departure, spent: Some(40) })

and `f64` holds. Asked alone, that pair refuses with 109 cells discharged,
111 splits, 9 certified and 4 abandoned; every other pair of the body holds.

Before the mirror, the two faces are:

- **`5v3`, the rod's foot**: the plane z = 1, the half disc y <= 0. Its loop
  runs from (1, 0, 1) along the circle through
  (-0.267, -0.964, 1) to (-1, 0, 1), and back along the chord y = 0.
- **`3v1`, a piece of the wall**, on the cylinder of radius 1 about z. Its
  loop runs down the ruling from (-1, 0, 1) to (-1, 0, 0), along the arc
  y >= 0 at z = 0 to (1, 0, 0), up the ruling to **(1, 0, 1)**, along the rim
  z = 1 to (0.267, 0.964, 1), up the ruling to z = 3, along the arc x <= 0
  side to (-0.267, -0.964, 3), down the ruling to z = 1, and along the rim
  back to (-1, 0, 1).

They share the rim edge from (-0.267, -0.964, 1) to (-1, 0, 1), and, apart
from it, the vertex `6v1` at (1, 0, 1). That vertex is where the reading
runs out. The wall's corner there is the quadrant y >= 0, z <= 1, and the
foot's is the quadrant y <= 0 inside the circle, so a plane between them
through the x axis has one on each side, touching neither but at the vertex.

The stored y of the two vertices at z = 1 is 1.1e-16, and the ruling's lower
ends are at 0.

The body off the grid (`rod_on_a_half_rod_off_the_grid`) answers the same
in that pose: the same two faces, vertex, arm and depth. As built, turned
about a generic axis and a hundred units off, both bodies hold at both
scalars. The row
`a_wall_holds_against_a_face_at_a_vertex_mid_circle` pins the answer of each
pose, so it turns red when the two are decided.

On main the wall is three faces. None of them touches the foot so, and all
eight poses of the row hold at both scalars.

## Not isolated

Which reading stops was not traced: whether the wall or the foot is `Local`
in the last cells, or both are presented and the plane between them is not
signed.

