---
id: a-part-beside-a-plate-with-an-arc-in-its-outline-is-undecided
kind: issue
title: Two parts that touch along straight edges give eight findings where one of the two flat faces has an arc elsewhere in its outline
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P1
cost: M
refs: [one-rounded-corner-leaves-a-parts-flat-seat-undecided]
---

Measured on main at `a3c1da3fa4f`, as drawn and turned. A block stands beside
and above a plate `4 × 3 × 1`, so that the bottom edge of its side lies on the
top edge of the plate's side (block `[1, 2] × [3, 4]`, from `z = 1`).

| The plate | Rows | Findings |
|---|---|---|
| square | three `OnCarrier` | 0 |
| one corner rounded by 0.25, away from the block | none | 8 |
| a round hole of radius 0.3, away from the block | none | 8 |

The plate's top and the block's foot lie on one plane and touch along that
edge alone. The region door does not read an outline with an arc
(`work/charttail/a-planar-face-with-a-conic-trim-has-no-region-door.md`), so
nothing says that the two share no area.

A region door that reads circle and ellipse arcs is written, on a branch not
pushed yet, and this scene is quiet there. It was built for
`one-rounded-corner-leaves-a-parts-flat-seat-undecided`, before main answered
that row another way, and this is what is left for it to do.

## Closed 2026-12-29

Both scenes answer as the square plate does, three `OnCarrier` rows and no
finding, and so do these, each as drawn and turned: the arc in the block's own
foot, in both outlines, the touch at a corner of the plate or running past it,
and the block level with the plate. Rows:
`crates/editor-core/tests/parts_beside_a_plate_with_an_arc.rs`, which holds the
near neighbours too (thirty ε of overlap and three ε either way are loud).

Four things answer it, all in `crates/topo/src`:

- the region door reads an arc in an outline (`chart_region.rs`), so the two
  faces on one plane are shown to share no area;
- the face-pair arm says so to the backstop, for a planar pair as it did for a
  curved one (`census.rs`, `FacePairs::apart`);
- a pair of flat faces that touch is passed by where no arc of either can meet
  the inside of the other (`census/in_plane.rs`, `arcs_in_sight`);
- a corner of straight edges is read at a touch though the face has an arc
  elsewhere (`link.rs`, `FaceSector::cleared`). Without it the rows with the arc
  in the block's own foot, or with the touch at the plate's corner, stay loud.

What is left is filed:
`a-touch-that-runs-to-where-an-arc-starts-is-undecided`.
