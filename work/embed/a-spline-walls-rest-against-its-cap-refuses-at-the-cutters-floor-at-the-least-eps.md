---
id: a-spline-walls-rest-against-its-cap-refuses-at-the-cutters-floor-at-the-least-eps
kind: issue
title: A spline wall's rest against its cap refuses at the cutter's floor at the least ε
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

On main `61d1f36fd3`, at `f64` and the least ε, 1.37e-12,
`topo::clearance::embedded` refuses a valid solid with
`Floor { at: Run { of: First, stranger: Rest(..) } }`: a planar cap
against a spline wall face it shares a rim with. The solid is
`topo::test_support::barrel_solid(&barrel(1.0, 0.0), (0.3, 0.95))`, the wall
face the one over `[0.3, 0.95]`, clear of the seam. Either cap refuses so, on
its rim's rest (edges 6v1 and 2v1), after 129 splits.

| ε | cap `1v1` | cap `2v1` |
|---:|---|---|
| 1.37e-12 | floor, 6v1 | floor, 2v1 |
| 5e-12 | `Embedded` | `Embedded` |
| 1e-11 | `Embedded` | `Embedded` |
| 1e-10 | `Embedded` | `Embedded` |

The pair was `Embedded` at 1.37e-12 before the rests were asked (PR 10220).
The two wall faces of the solid against each other refuse so too there, on edge
1v1, where at a wider ε they refuse `Departure`.

Not traced: which reading leaves the bracket neither past the band nor within
it when neither side halves. At that ε the band is a few hundred roundings of
the wall's own coordinates wide.

It is not `a-rests-head-on-a-finely-fitted-spline-stops-inside-the-band`, as
far as the refusal says: there a head stops, `Head`, and here the distance from
the rest to the face, `Run`. Both are a spline edge's rest at a fine band.

It is P2 because no wider ε shows it, and the refusal is typed.

## Rows

`each_face_of_a_closed_wall_is_embedded_beside_a_cap` and
`the_two_faces_of_one_wall_are_refused_at_their_generator`
(`crates/topo/tests/a_face_across_its_walls_seam_is_embedded.rs`) say what is
read at an ε under 5e-12, and change with this.

## Done when

Both caps against that face are `Embedded` at every admitted ε.
