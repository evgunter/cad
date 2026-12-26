---
id: a-cones-pivot-opens-by-its-axis-and-may-land-head-down
kind: issue
title: a pivot on a cone, or on a rim that bounds no flat face, opens by its axis, so a countersunk bolt lands head down
status: open
opened: 2026-12-25
priority: P3
cost: E
---


## Finding

A pivot mate opens in the sense that sets its sides' flat faces against
each other: a face picked, or the one flat face that a rim bounds
(`MateRow::faces_meet` in `crates/viewer/src/placement.rs`). A cone has no
such face, nor has the rim between a cone and a cylinder. There the mate
opens as the two axes run, which is how each part was modelled. So a
countersunk bolt picked cone on cone, or by the rim under its cone, may
land head down in the plate.

The turned-over sense is one click away, and nothing says that it is
needed. Found by the review of PR 11086 (`p19_` on the branch
`review/11086`).

## What could decide it

Which side the material is on. A cone's opening direction, from its apex,
is geometry and not modelling order, and a bolt's cone and its countersink
open the same way when seated. For a rim between two curved faces, the
faces on its two sides could say as much.

`an-axis-mate-between-two-rims-opens-by-their-axes` is the axis mate's own
form of the question.
