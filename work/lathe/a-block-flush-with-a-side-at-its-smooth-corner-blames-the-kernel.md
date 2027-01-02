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

## 2026-12-31: on the far post, the meet and the post less the tool build since PR 12111

(GREEN lane B, round 16.) Since SECTARMS's PR 12111 (`b1915d886bf`, "A touching pair speaks for the rays that both its sectors hold") the obround post leaned twenty times as long as wide, with the block's edge through its seam vertex, builds the meet and the post less the tool, where all four blamed the kernel. The meet matches its upright twin's cells and volume. The union still refuses `ClassificationInvariant` ("surviving record with an On code after srecledges"). `a_post_leaned_far_combines_as_its_twin` turned red at the merge in the 12-30 nightly (first parent `ea04d42367a` passes) and is re-blessed: each of the obround's answers that builds is held to its twin, and the meet must build. This row stays open for the answers that still blame the kernel.
