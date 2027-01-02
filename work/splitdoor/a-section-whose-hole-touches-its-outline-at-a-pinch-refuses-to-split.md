---
id: a-section-whose-hole-touches-its-outline-at-a-pinch-refuses-to-split
kind: issue
title: A split whose section has a hole that touches its outline at a union's pinch refuses UnplacedHole, where the meet with a box builds the same side
status: closed
opened: 2026-12-29
closed: 2027-01-02
priority: P1
cost: M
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

## Closed (2027-01-02)

Two loops of one section that pass one stored point are read apart from the rest of their edges, by the reader
that tells a meeting at a stored point both edges end on from any other (`section_loops::loops_meet`). No
distance says which point is shared. Such a hole is placed by its points off the contact, which all have to say
one side (`section_loops::holds`). After the placing, `section_cones::fuse_section_cones` reads the corners at the
point over all of the face's loops, and its joint makes the two loops one. The Boolean does the same to two
cycles of a face that touch (`boolean::one_cycle`), and the joint is the one both had.

**What divides a hole's rim.** The fusion did refuse that, and a pose reaches it with no contact between two
loops at all: a frame round the cube, linked to the prism, makes the two gaps one hole, whose rim passes the
pinch twice. The fusion parts the rim into the hole and the island in it, by the turn that
`boolean::cut_apart` read for the same question (`Joint::dividing_off_the_island`, shared now).

Each pose splits as it stands, turned out of the axes and mirrored, either way up, at ε 1e-6, 1e-9 and 1.37e-12, to the
closed-form volumes, tier 3 and tier 3′: `a_hole_that_touches_the_outline_at_the_pinch_splits`,
`two_holes_that_touch_each_other_at_the_pinch_split` and
`a_hole_whose_rim_passes_the_pinch_twice_leaves_an_island`. The section query takes the same holes
(`the_section_through_the_pinch_places_the_holes_that_touch_there`).
