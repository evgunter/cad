---
id: a-post-through-a-tapped-hole-is-not-checked-whole
kind: issue
title: A post that stands through a tapped hole refuses the census: a flat face with a spline rim is not parted from what passes through its hole
status: open
opened: 2027-01-02
priority: P3
cost: M
---

A plate 10 mm square, tapped M6 x 1, and a square post 3 mm wide that stands
through the hole with 0.3 mm to spare at the root, united: the Boolean builds
the body, its volume is right and `validate_geometric` passes.
`validate_pseudomanifold` refuses it with 8 `CensusUndecidable` findings,
`MayOverlap`: each of the plate's two flat faces against each of the post's
four sides. The thread's walls are parted from the post, and no finding names
one.

The post crosses each flat face's plane inside the face's hole. The reading
of two flat faces (`crates/topo/src/census/in_plane.rs`,
`apart_in_plane`) asks where one meets the other's plane, and here the hole's
rim is the thread's, a spline. That reading was seen to fail, and not
followed to the line. A post that ends inside the hole passes
(`crates/sweep/tests/a_part_beside_a_thread.rs`,
`a_post_stands_inside_a_tapped_hole`).

## Done when

The census passes the plate with the post through it, and refuses one whose
post reaches the rim.
