---
id: a-corners-next-edge-is-cut-by-its-span-and-not-by-the-cell
kind: issue
title: A corner's next edge is always read in 64 pieces of its span, so a run through a vertex whose second curve turns beside the cell is read at no depth
status: open
opened: 2026-12-28
priority: P2
cost: M
refs: [a-curve-by-a-pole-is-read-as-a-graph-in-pieces-longer-than-the-cell]
---


## Finding

From the review of PR 12036. Where a curve is read as a graph on through a
vertex, its next edge is read by `curve_onward` (`crates/topo/src/injective.rs`),
which cuts that edge into `PIECES` = 64 pieces of its own span and asks each in
the cell's columns to advance one way. It answers `Local` where one does not.

That is the defect
`a-curve-by-a-pole-is-read-as-a-graph-in-pieces-longer-than-the-cell` mends for
the curve itself: beside a pole, or beside a turn just outside the columns, a
64th of the span reaches far past the cell, the pieces do not shrink with it, and
no depth helps. The finer cut (`Pieces::cut_to`) is asked only of the curve read,
and the flag that asks for it (`Cuts::Span`) is not raised by `curve_onward`.

Read in the code there. **The halves of two cuts of a cone reach it** (2026-12-29): a 45° cone cut
parallel to its axis, 1e-2 and 1e-4 off it, at the vertex where the hyperbola turns
(`embedgate/a-cone-cut-near-its-axis-spends-its-pairs-beside-the-hyperbolas-turn`). All
four refuse `Departure` with every depth spent.

## What is needed

The same cut there, with a row on a corner whose next edge turns just outside the
columns, or a body that needs it.
