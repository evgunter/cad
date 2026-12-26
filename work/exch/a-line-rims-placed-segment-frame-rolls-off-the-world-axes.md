---
id: a-line-rims-placed-segment-frame-rolls-off-the-world-axes
kind: issue
title: adopt::line_frame completes a PlacedSegment's frame by a seed rule of its own, off the world axes, so its roll is no function of the inputs
status: open
opened: 2026-11-20
priority: P3
cost: E
---


Found by the sweep of
`recognize-normalizes-without-a-length-decision-and-cannot-mint-the-witness`.

`crates/step-import/src/adopt.rs`, `line_frame`: the `PlacedSegment`
placement for a Nurbs-adjacent line rim is
`RigidMotion::gram_schmidt` of the line's direction and the coordinate
axis of its smallest component. The frame is kept, in the edge's
`MappedCurve` description, and its roll — the y/z columns — is a
function of the world axes, not of the inputs, which D10
`[placement.frame]` says a minted reference never is. No segment point
reads the roll (every sketch point has `y = 0`), so nothing the body
answers moves with it today; what moves is the stored placement under
a rigid motion of the file, which a reader of the description would
see.

The inputs hold a reference: the rim's NURBS neighbour face, whose
chart normal at the rim is perpendicular to the line. Taking it means
`mapped_self_description` is handed the surface it is adopting
against, or the roll is stated as part of the description class's
contract (`geom_brep::MappedSource::PlacedSegment`) as unread.

The kept frame does not go through `crate::signed_zero` either: its
columns are stored as `gram_schmidt` returns them, signed zeros
included.

## Merged from `line-frame-is-a-third-frame-completion-seed-rule` (2026-12-24)

`line_frame` is also a third rule for completing a frame from one direction in step-import, beside `first_proj_axis` (`entities.rs`, for a line's direction) and `RigidMotion::from_axis_and_reference` (for an `AXIS2_PLACEMENT_3D`), so a line's direction and its placed segment's frame can be completed from different seeds. Whatever reference is chosen, build it through that shared constructor.
