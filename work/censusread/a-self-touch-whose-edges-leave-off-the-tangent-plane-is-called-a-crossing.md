---
id: a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing
kind: issue
title: Tier 3′ calls a solid that only touches itself a crossing where its spline edges leave the node off their faces' tangent plane (cone less rod)
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found on the at-rest gate by its speed lane and traced by EMBEDGATE,
2026-12-24, on plain main `21523eaf21`, default ε. A wrong verdict, not a
refusal: a valid body is told that its boundary crosses itself.

## The body

`topo::subtract(K, rod)`, the first run of
`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`'s
`a_rod_crossing_a_cones_side_builds_in_every_order` (`rod_pose(0.0, None)`):
a cone with apex (0, 2, 0), base radius 1 at y = 0, less a rod of radius 0.2
along z, tangent to the cone's side from inside at (0.5, 1, 0).

- The op builds it and tier 3 passes it. `validate_pseudomanifold`, on the
  op's own records, answers `BoundaryCrossesItself` at
  (0.5, 1.0, −5e-17).
- **It only touches itself there.** Beside the point the rod falls away along
  the cone's generator (radius 0.2) and the cone falls away along z (0.56), so
  what is left is two slivers, one each way along the generator, that meet at
  the point alone.
- **The op did its part.** The two vertices, `8v1` and `9v1`, are on one point
  key, `5v1`, which states the tie, so no record is owed. Each vertex ends the
  two curves of one sliver.

## What decides it

`crates/topo/src/link.rs` and `link/second_order.rs`, lines as on `21523eaf21`.
The link has four sectors and no horn: a rod sheet and a cone sheet on each
sliver's wedge, bounded by the same two edges.

The four edges are spline sections. Their departures leave the point
**4.37e-6 to 4.38e-6 rad off the plane both sheets are tangent to**. At their
arms (0.570 and 0.707) that is 2.5e-6 and 3.1e-6, where the band escalates to
1e-8. The two sheets' normals agree to 1e-16. So every ray reads decidedly
off every sheet's plane, its own face's too, and:

1. `rest::first_order` (`link.rs:5392`) passes each bound as "off it … the
   faces part there at every small enough scale". The bound is the two faces'
   one shared edge, which lies in both.
2. `second_order::lenses` finds no pair. `held` asks whether each wedge ends on
   the other's ray, and `on_ray` asks for the ray on the plane first, so it
   says no of two rays that are the same edge.
3. `rest::sectors_material` (the winding comparison, `link.rs:5713`) then
   compares a rod sheet with a cone sheet, reads their windings one apart, and
   returns `Crossing`.

`TangentFan`'s own premise is "directions from the apex in the face's tangent
plane". Nothing holds an edge's departure to it.

## Which way it can be wrong

Measured on links in `link/lens_rows.rs`'s frame, each edge's ray lifted off
the plane by an angle, in all 16 choices of sign, at 1e-10 to 1e-4 rad:

| | lifted 1e-10 | 1e-9 to 3e-9 | 1e-8 to 1e-4 |
|---|---|---|---|
| four touches (two voids, two slivers, a void in material, a sliver outside it) | rests | in band | **`Crossing`** |
| four crossings (a void beside a sliver, a plane through a lens, a void outside material, a sliver in it) | refused or `Crossing` | in band | `Crossing` |

- **With a pair of sheets on one wedge** the branch says `Crossing` whatever
  else is there, so there it hides no crossing.

**A small angle hides one.** A solid corner stands with its apex on a flat
face, and one of its edges leaves the apex at a small angle to the face. The
reading (`rest::one_material_tangent`) is given that edge's direction 4.4e-6
rad off its true one, the size of `cone ∖ rod`'s:

| the edge's true angle | exact direction | off by +4.4e-6 | off by −4.4e-6 |
|---|---|---|---|
| 1e-7 to 4e-6 above the face (a touch) | rests | rests | **`Crossing`** |
| 1e-5 and 1e-4 above it (a touch) | rests | rests | **`Crossing`** |
| 1e-7 to 2e-6 below it (a crossing) | `Crossing` | **rests** | `Crossing` |
| 4e-6 to 1e-4 below it (a crossing) | `Crossing` | `Crossing` | `Crossing` |

- At 2e-6 rad and an arm of 1 m, the crossing that rests is 2e-6 m deep, 200
  times where the band escalates.
- These are links, not bodies. **Not known yet:** whether a whole body passes
  tier 3′ this way. Such a crossing runs on from the point and ends where an
  edge pierces a face, which another check should read, unless it ends at
  another tied point.
- Measured on PR 10301's head, whose `first_order` and `sectors_material` are
  main's.

## Done when

- The body above passes tier 3′.
- A shared edge is taken as lying on both its faces because it is their edge,
  not because its ray reads there. Changing `first_order` alone is not enough:
  the lens pairing and `sectors_material` read the same rays.
- An edge's direction carries the error it is known to, and a reading that the
  error could change is undecided. The crossing above never rests.
- Rows: the touches above, lifted, rest; **two sheets that share an edge and do
  cross still do not rest**; and the small-angle table, both ways.

PRs 10301 and 10384 edit `link.rs` too, and neither covers this (their lane,
from the code).
