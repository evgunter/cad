---
id: the-figure-eight-plate-fixture-touches-itself-along-its-pinch-and-is-finished-with-no-record
kind: issue
title: The figure-eight plate fixture touches itself along its pinch line and is finished with no record, so a census at the split refuses its sides
status: open
opened: 2026-12-07
priority: P2
cost: E
refs: [the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime, the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build]
---

Found by `heldrecords/split-3prime-gate`'s measurement (the split's
finish running the whole census over each side, scratch
`heldrecords/split-3prime-gate-measure` 21401b2af, 2026-12-07).

## What

`crates/topo/tests/a_figure_eight_hole_cut_through_its_pinch.rs`
`figure_eight_plate` drills a figure-eight hole whose two lobes meet at
the origin: two vertices at `(0, 0, 1)`, two at `(0, 0, 0)` and two
edges along the pinch line `(0, 0, z)`. It finishes the plate bare
(`finished("the figure-eight plate", body, tol)`), with no record of
those touches, so the finished body says it touches nothing. Today's
gate confirms records and searches for none, so the fixture passes.

## Measured

Split by `x + y = 0` (the pinch line in the plane), the side above
refuses at a split whose finish runs the census, at every ε
(default, 1e-6, 1e-12), in
`a_figure_eight_hole_cut_through_its_pinch_keeps_each_lobe_on_its_side`:

    UnrecordedContact { VertexVertex } at (0, 0, 1) and at (0, 0, 0)
    UnrecordedContact { EdgeEdgeOverlap } at (0, 0, 0.5)

The census is right: these are the operand's own touches, carried
unchanged onto the side.

## Direction

The fixture holds its touches: either the plate is built through a door
that records them, or the hand-built fixture is finished with the
records of its pinch (`Built::recording`). It is one of the class the
gate row counts as "hand-built fixtures that touch themselves, finished
bare" (`the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build`).

