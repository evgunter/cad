---
id: the-outline-a-screw-closes-is-written-as-a-path
kind: issue
title: The outline that a screw closes into a rod is written as a path, which is a curve to travel along
status: open
opened: 2027-01-02
priority: P2
cost: M
refs: [a-documents-path-stays-in-one-plane]
---

`ScrewStance::Around` (`crates/editor-core/src/node.rs`) reads a `VarKind::Path` as a
flat outline with material on one side, where a sweep reads the same kind as
a curve to travel along. DESIGN `[variables.kinds]` makes them two kinds. The
difference shows once a path may leave its plane, so this lands before
`a-documents-path-stays-in-one-plane`, or with it.

## Done when

`Outline` is a kind, the screw's slot (`OperandSlot::Outline`) holds it, a sweep's path slot does
not, and each refuses the other at the edit, in Rust and in Python.
