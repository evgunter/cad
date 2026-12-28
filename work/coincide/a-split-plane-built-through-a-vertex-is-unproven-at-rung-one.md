---
id: a-split-plane-built-through-a-vertex-is-unproven-at-rung-one
kind: issue
title: A split whose plane is constructed through an operand vertex leaves that vertex's ON row unproven: rung one reads the tool only for the split's own section cells
status: open
opened: 2026-10-30
priority: P2
cost: M
---


Found by the designer pair on `atrest/a-gap-over-adjacent-cells-states-nothing-of-the-row` (2026-10-30, `[ev]` #6086), and checked by both in reconciliation.

**The gap.** The answer on #6086 makes a split's ON row (a vertex on the cutting plane) a construction fact: read the split's plane through the vertex. The door doesn't prove it yet.
- `coincide` `plane()` maps a plane that is a pose not read off a face to `Origin::Pose(var, role)`.
- `lies_on` relates a cell to its tool only through `on_its_tool`, which covers the split's own section and crossing cells.

So a tool plane constructed `Through` an operand vertex leaves that vertex's `SplitOn` row unproven at rung one. Rung two might prove it at `Sym`; that is unchecked.

**Done when** a split whose plane is built through an operand vertex reports that vertex's ON row `Structural`, and a plane typed at the vertex's current value stays unproven.

## Read 2026-12-26 (nothing run)

Still so at rung one. `on_its_tool` in `coincide.rs` returns `false` for
every cell but `RoleSeg::CrossingVertex` and `RoleSeg::SectionEdge`, before
it looks at the tool, and its docs say an `OnToolVertex` lies there by its
values alone. `coincide::plane` lists `PoseDef::Through` among the poses that
are only themselves.

What the statement has to read: `PoseDef::Through { axis, point }` has its
origin at the foot of `point` on the axis and its `x` towards the point, so
the point is on the frame's planes that hold `x`, and on the plane across `z`
through the origin. Which of the frame's planes the split reads is the role
on the tool's read. The point is a pose of its own, and `stated::pose_at`
already resolves `PoseDef::Point { of }` to its vertex's construction, so
"is this the vertex" can be asked by comparing constructions. A `Slide` of
the frame, or a `Cut`, is not covered by that reading.
Rung two at `Sym` is still unchecked, and needs a run.
