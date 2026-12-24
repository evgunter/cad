---
id: a-result-boxes-its-operands-unchanged-faces-again
kind: issue
title: a result reads the box of every face it kept from its operand
status: open
opened: 2026-12-24
priority: P0
cost: H
---

A finished body holds its face boxes (`HeldBoxes`,
`crates/topo/src/face_boxes.rs`), made whole when an operation first asks.
A boolean's result starts with none, so each cut of a chain reads the
cover of every face, though a cut changes only the faces it touched.

To take the operand's boxes over, the result has to show for each kept
face that its surface and every edge of its boundary are the operand's: a
stale box is a wrong answer that nobody sees. The first operand's keys
are the result's (`OperandKeys::Direct`), and the second's go through the
graft. The tree would then be the operand's with the changed faces
replaced, which `bvh` does not offer.

Part of `[operations.local]` in `docs/DESIGN.md`.
