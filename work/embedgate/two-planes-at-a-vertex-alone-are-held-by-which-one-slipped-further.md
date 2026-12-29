---
id: two-planes-at-a-vertex-alone-are-held-by-which-one-slipped-further
kind: issue
title: Two faces at a vertex they share alone are held to one ε along one plane, so by which of them slipped the further
status: open
opened: 2026-12-28
priority: P2
---

## Finding

What two faces overlap by is how far the one's image of what they share lies past the other's, read along the direction in which that is least (`crates/topo/README.md`, "A side is read at the order of contact"). On a shared line edge `one_spread` is asked under the plane between the two faces and then under one leaning onto either (`leaning_planes` in `crates/topo/src/injective.rs`). At a vertex that the pair shares alone it is asked under the one plane that `wedges_apart` or `fan_apart` chooses, and nothing leans. So a pair within ε is refused or embedded by which of its faces slipped the further. It is a false refusal, and no overlap past ε is certified by it.

Found and run by the review of PR 12028, at ε 1e-9, 1e-6 and 1.37e-12. The body is a slab with a boss whose front climbs out over the slab's top `X`, the front cut into two triangles at the corner `E0`, so that `X`, reflex there, and the triangle `Y` share that vertex alone. The boss is 2 high at one end and 0.7 at the other.

| Slips of X and Y | Overlap along X's normal | Along Y's normal | Main | PR 12028 |
|---|---|---|---|---|
| 0.95 ε, 0.30 ε | 1.066 ε | 0.667 ε | Embedded | Refused |
| 0.30 ε, 0.95 ε | 0.667 ε | 1.066 ε | Embedded | Embedded |

At 1e-9, three of five other pairs of heights do the same: 1 and 0.5, 1 and 3, 0.5 and 0.9. The first body is the row `slipped_plane_rows::two_planes_slipped_unlike_amounts_at_a_vertex_alone_are_held_by_which_slipped_further`.

## Next

Ask a plane leaning onto either face there too. It is not `leaning_planes` with a condition loosened: that turns a plane about the shared line, which fixes all but one angle. At a vertex the direction to lean in has to be chosen from the corner's own axes (`Presented::corner_axes`), so that the corner stands strictly to one side.
