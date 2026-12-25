---
id: a-cylinder-cut-along-two-rulings-panics-in-the-folds-member-rows
kind: issue
title: A cylinder cut by two prisms that each touch its wall along a line from inside panics, in either tool order
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: M
---


Found by the comparison runs of the slit's rows. Main has it (run at `f1f3487259e`),
with and without those rows.

One `Subtract` with a list of two tools:

- `p`, a cylinder of radius 3 about the z axis, `z` in `[0,4]`;
- `a`, a prism on the triangle `(0,3) (-1,1) (1,1)`, `z` in `[-1,5]`;
- `b`, a prism on the triangle `(0,-3) (1,-1) (-1,-1)`, `z` in `[-1,5]`.

Each tool touches the wall along one ruling, from inside, and parts it there. With
`a` alone the cut builds and names. With both, in either order, the evaluation
panics:

    fold step 2 decided OnCarrier between cells made of several member cells

from the `unreachable!` in `crates/editor-core/src/eval/wire.rs` that reads a fold
step's row in member space. A document that a user can draw reaches it, so it is no
unreachable state: either the row has members that it can be given to, or the step
refuses in words.

It takes the exact touch. With both prisms 0.01 longer or 0.01 shorter toward the
wall, main builds and names the cut in both orders.

## Closed (2026-12-25)

The first cut leaves the wall's two halves one face. So the second reads its tool's
edge in a face made of two member faces, and `in_member_space` took every such row
for a carrier pair's, which only the pairwise judgement decides.

A row that lays an edge on a cell is now read as one that lays a vertex on it
already was. Of a wall made of two halves it names the ones that hold the edge, as the
pair's own judged row says, and where that row says all of it the step adds none. Only
a row between two faces made of several is a kernel bug still. Every tool order names
the shape alike, and each piece of the wall cites the grooves beside it
(`a_tools_edge_on_a_rods_wall_is_in_the_half_that_holds_it`).
