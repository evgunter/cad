---
id: a-loft-whose-wall-seam-turns-from-convex-to-concave-refuses
kind: issue
title: a loft whose sections match in count refuses where the edge between two walls turns from convex to concave along its length
status: open
opened: 2026-12-23
priority: P1
cost: H
design: true
---


## Finding

Found by the lane of PR 9820 while following a loft's refusals to a body.
Three sections, in this order: a circle of radius 1 written as a split
circle of 6 arcs, a regular hexagon of radius 1, and a square of side 2
brought to 6 vertices, each started at the same corner. The counts agree,
the loft builds its skin, and the finished body is refused at rest:
"faces meet badly at an edge" (`FindingFamily`'s `Dihedral` text,
`crates/topo/src/finish.rs`).

The lane read the cause as an edge between two neighbouring walls that is
convex at one section and concave at another, so somewhere along it the
walls are tangent. Aiming the starts does not avoid it. A hexagon of
radius 0.7 does, and that is what the test uses:
`three_sections_of_different_counts_come_to_one`
(`crates/editor-core/tests/a_loft_refusal_asks_for_what_the_loop_can_take.rs`),
with a comment saying why.

Not checked here: which arm of the wedge pass refuses, and whether two
sections alone can reach it.

## Why it matters

A circle to a hexagon to a square is an ordinary duct or handle. The
person has done all the loft asked of them, and the refusal names an edge
and no way out except another size.

## The question

An edge whose two faces pass through tangency at one point has no one
dihedral sense. Either such a body is one the kernel should hold (the edge
split at the tangent point, or its sense read along it), or the loft
should say, before the body is built, which vertex's walls do this and
what would avoid it.
