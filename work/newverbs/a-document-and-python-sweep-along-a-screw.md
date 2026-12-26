---
id: a-document-and-python-sweep-along-a-screw
kind: unit
title: A document and Python sweep a section along a screw
opened: 2026-12-24
parent: a-thread-cannot-be-authored
priority: P0
cost: M
status: closed
closed: 2026-12-24
branch: newverbs/screw-document
pr: 10708
---

The document's sweep gains the screw as a form of its motion
(`docs/DESIGN.md` `[variables.kinds]`, `Profile`): an axis, a climb whose
sign is the hand, turns, and the stance. The form is kept as written, edits
replay, and the refusals are typed. It writes a thread by hand, and a
square-wire spring whose wire keeps a face to the axis, which is
LOFTMATCH's `a-square-wire-spring-whose-wire-keeps-a-face-to-its-axis-cannot-be-written`;
that row keeps its comparison cell.

**Review: single, full; letter M.**

## Closed

Built in PR 10708. The document's `Node::Sweep` holds a `SweepMotion`, a
path and a heading or a screw, and Python writes the screw as
`Node.sweep` with `SweepMotion.screw`. Left: the sweep defines no axis
(`a-screw-sweep-defines-no-axis`), and a derivative of a screw waits for
the kernel (`a-screw-sweep-refuses-a-dual`).
