---
id: two-faces-of-one-cylinder-at-a-reflex-corner-are-parted-by-nothing
kind: issue
title: Two faces of one cylinder that share two edges at a corner, 270 degrees on one and 90 on the other, are refused: only a sphere has a one-chart arm
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [fourteen-bodies-refused-where-two-faces-meet-at-one-vertex]
---

## Finding

Cause 12 of `fourteen-bodies-refused-where-two-faces-meet-at-one-vertex`, measured at `85793e605a`, `f64`, default ε. The body is
valid.

**Test:** `crates/sweep/tests/a_ruling_lying_on_a_wall.rs`,
`a_half_rods_rim_across_a_rods_wall_moves_with_its_flat_face`, `half ∪ rod`, 2
pairs.

A rim and a ruling, both seams, divide one cylinder at a vertex into a corner
of 270° and one of 90°. The faces share both edges. No separator can part two
faces of one surface; they are disjoint in its chart.

## Next

A one-chart reading, as `one_sphere_meets_on_shared` is for a sphere. Look
first at `embedchart/a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run`,
which reads the reflex corner and may be enough for the arm across a seam. Must
refuse: two faces of one cylinder that overlap beside the vertex.
