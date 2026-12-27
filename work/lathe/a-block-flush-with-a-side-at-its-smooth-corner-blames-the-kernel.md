---
id: a-block-flush-with-a-side-at-its-smooth-corner-blames-the-kernel
kind: issue
title: A block flush with an obround's flat side, its edge through the smooth corner, refuses as the kernel's fault on round and leaned bodies
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [a-boolean-cuts-no-elliptic-cylinder-wall]
---

Found naming the refusal in `a_post_leaned_far_combines_as_its_twin`
(`crates/sweep/tests/a_box_and_a_leaned_wall_combine_as_their_twins.rs`),
2026-12-25. The row had asked only that the pose refuse.

The obround `(-1, -0.5) (1, -0.5) (1, 0.5) (-1, 0.5)`, its ends half circles,
is extruded along `(40, 0, 2)`. A block has one face flush with the flat side
`y = -0.5` and its upright edge through the corner where that side runs
smoothly into the round end. At ε 1e-9 every operation answers
`ClassificationInvariant`: "odd number of surviving crossing records at a
vertex pair" (the union, and the block less the post), or "single-on-edge
crossing without a flanking record" (the other two).

**The upright twin does too**, in the meet and in the post less the block, so
the wall's kind is not the cause. Leaned along `(0.7, -0.4, 2)` both twins
build three of the four, and the block less the post refuses
`CurvedPierceUnsupported`.

Read, and not traced: the block's edge lies in the plane of the flat side,
which is the round end's tangent plane there, so the vertex pair reads a face
glued to one sector and tangent to the next (`plan_null_pairs`,
`crates/topo/src/boolean/insert.rs`).

## Done when

The pose builds on both twins as its closed form says, or refuses naming what
the tolerance cannot tell.
