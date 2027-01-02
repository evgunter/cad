---
id: a-section-whose-hole-touches-its-outline-at-a-pinch-refuses-to-split
kind: issue
title: A split whose section has a hole that touches its outline at a union's pinch refuses UnplacedHole, where the meet with a box builds the same side
status: dispatched
opened: 2026-12-29
priority: P1
cost: M
branch: splitdoor/hole-at-a-pinch
---

Found by SECTARMS, looking for a split whose pinch lies on a hole's rim.

## What

The two-cone union of `crates/topo/tests/split_through_a_union_pinch.rs`, the L-prism and the tilted cube
pinching at `(1, 1, 1)`, and a bar that joins the two round the pinch: `0.5 ≤ x ≤ 1.5`, `0.8 ≤ y ≤ 1.8`,
`0.1 ≤ z ≤ 0.3`. Split by `x` = 1 it refuses `Finish(UnplacedHole { beside: None })` at ε 1e-9, either way
up. The section of `x ≥ 1` is one region with a triangular hole, and the hole's corner at the pinch is on the
region's outline too.

The same with a bar `0.1 ≤ y ≤ 0.3`, `0.8 ≤ z ≤ 2.6`, and with a void in the prism or in the cube besides.
With both bars it refuses with `beside: Some(_)`: the two holes touch each other at the pinch.

The meet with a box beyond `x` = 1 builds each of these, and the split of the block less such a solid
builds too, right to the meet's volume.

## Where

`splitting/finish.rs`, where the finish places each hole of the section in an outline. A hole that touches its
outline at one shared point is read as a contact too close to call, though the point is one stored point of both.
After it, `section_cones::fuse_section_cones` refuses a fusion that would divide a hole's rim, and nothing
reaches that today; whoever cures this finds out whether something does.

## Done when

The poses above split at the three ε, to the meet's volumes. The refusal is pinned by
`a_hole_that_touches_the_outline_at_the_pinch_refuses_the_split`.
