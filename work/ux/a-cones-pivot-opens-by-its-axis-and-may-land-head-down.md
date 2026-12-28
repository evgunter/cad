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

## Read 2026-12-26 (nothing run)

Is what would decide it already within reach of the draft? Mostly.
`readback::face_pose` (`crates/topo/src/readback.rs`) gives a cone's apex,
axis and sense. The axis is documented as the way "the `v > 0` nappe opens"
(`Surface::Cone`, `crates/geom/src/surfaces.rs`), so it is an opening
direction only for a face on that nappe: a face on `v < 0` opens the other
way, and the pose does not say which nappe a face is on.
For a rim, `edge_facing` (`crates/editor-core/src/names/interrogate.rs`)
already gets both faces and returns `None` unless exactly one is a plane, so
the cone beside a cylinder is in hand there and dropped.
In the viewer the answer enters by `Carriers::facing`, which
`pivot_faces` (`crates/viewer/src/placement.rs`) reads for every side that is
not a plane. `rim_faces` fills it for edges only and returns `None` for a face.
`faces_meet` turns the mate where the two sides agree, which is right for
normals set against each other. Two cones that open the same way when seated
need the opposite rule, so the opening cannot go in as another `facing`.
