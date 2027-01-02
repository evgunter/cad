---
id: a-sketch-frame-slid-back-from-600-m-keeps-its-rounding
kind: issue
title: A sketch frame built by slides and quarter turns that cancel stores the last place of the farthest one, and a tilt of 6e-17 for each quarter turn
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Measured by two designers on LEVER's shallow-legs fork, on a scratch build of
PR 11210's first head. A profile's frame is placed on a block's corner at
y = 600 and slid back 600 m, with two quarter turns
(`a_leg_onto_a_flat_trace_is_placed_or_refused`, in
`crates/editor-core/tests/review_11210_a_written_coordinates_place.rs`, ignored
as red). It should stand at the origin. It is stored with
its origin at y = −1.1368683772161603e-13, one unit in the last place at 600,
and its axes tilted by 6.1e-17, which is what `cos(π/2)` rounds to.

The outline's leg onto the block's flat side is exact from those stored
numbers (2.4e-5ε). From the corner that the document's numbers give, the end of a
1 m leg onto the side at y = 600 is 1.1ε off at slope 1e-4, 11ε at 1e-5, 114ε at
1e-6 and 1136ε at 1e-7, at ε = 1e-9. Holding the tip from its last written
number does not change it: 1.136ε at 1e-4, run on that build on 2027-01-02. Nothing at `f64` can say so, since a frame is
taken as stored.

A frame is a cache of the pose that was written, as an outline is of its
program. Slides that cancel could be summed before they are applied, and a
quarter turn could be exact. Not traced: which door composes the frame here,
and what else reads its last bits.

Signed: (LEVER orchestrator)
