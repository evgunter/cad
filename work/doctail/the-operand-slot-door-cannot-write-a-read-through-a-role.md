---
id: the-operand-slot-door-cannot-write-a-read-through-a-role
kind: issue
title: The operand slot door cannot write a plane read through a frame's xy
status: open
opened: 2026-12-06
---


`DocEdit::SetParam` with a `SlotValue::Read` on `SlotId::Operand` clears the seat's role before it lowers the read (`crates/editor-core/src/edit.rs:7885`), and `SlotValue::Read` carries an `Operand` with no role. A plane slot (a split's `OperandSlot::Tool`, a mirror's `OperandSlot::Plane`) therefore cannot be re-pointed at a datum's or a `Frame` variable's `xy` plane: the frame is lowered at the seat's kind `Plane` and refused by kind (`SlotVarKind`), though the insert (`SessionOp::AddSplit` / `AddMirror` with `ToolPlane`) writes exactly that read with its role.

The viewer's re-pick tool (`combine::RepickTool`, lowered by `DocSession::repicked`, `crates/viewer/src/session.rs:4428`) drops the role `tool_plane` returns and so says that refusal for a datum pick, while a face or a `Plane` variable re-picks. Closing this is a door change: let the slot door's operand write carry the seat's role (or a `SlotValue` that does), then have `repicked` pass the role through.
