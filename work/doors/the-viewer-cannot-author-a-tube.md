---
id: the-viewer-cannot-author-a-tube
kind: issue
title: viewer: a solid tube (Node::Tube) has no create path
status: closed
opened: 2026-12-04
priority: P1
cost: M
parent: the-viewer-cannot-author-a-loft-tube-shell-or-sweep
closed: 2026-12-04
pr: 8207
branch: doors/create-tube
---


Split off `the-viewer-cannot-author-a-loft-tube-shell-or-sweep` (2026-12-04).

**The node.** `Node::Tube { major_radius, window, minor_radius }`
(`crates/editor-core/src/node.rs`, `Node::Tube`): a ring torus or an
elbow of one, built about its own `z` axis, reading no frame and no
other node. Bound in Python as `Node.tube` (`crates/pncad-py/src/py/doc.rs`,
`fn tube`).

**Inputs.** Three slots — `SlotId::TubeMajorRadius`,
`SlotId::TubeMinorRadius`, and for an arc window
`SlotId::TubeWindowStart` / `SlotId::TubeWindowEnd` — and one
structural choice, `TubeWindow::Full` or `TubeWindow::Arc`. It reads no
other node, so the viewer already holds every input: the slot rows are
the Properties panel's generic ones (`props::slot_rows` over
`Node::slots()`).

**What is missing.** Only the viewer: no `SessionOp` inserts one
(`crates/viewer/src/session/op.rs`) and no create-pane control offers
it (`crates/viewer/src/pane/create.rs`). The window kind has no edit
door (no `DocEdit` re-writes a `TubeWindow`), so it is chosen at the
create gesture; the numbers are edited afterwards in the slot rows, as
an extrude's are (create, then edit).

**Seam.** A new `SessionOp` touches VSEAM's `session/op.rs`, the
exhaustive op tables (`tests/gesture_table.rs` `OP_COUNT`) and the
create pane.

## Closed

2026-12-04, PR 8207. `SessionOp::AddTube` inserts one `Node::Tube`,
unplaced in its own space and selected; the create pane's Add feature
section has a `New tube` row whose `ring` and `elbow` buttons choose
the window kind (no edit re-writes it) and commit default radii, which
the Properties slot rows then edit. Radii and window are the tube's own
refusals at evaluation, not the door's.
