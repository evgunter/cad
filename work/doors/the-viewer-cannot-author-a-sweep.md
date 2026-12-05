---
id: the-viewer-cannot-author-a-sweep
kind: issue
title: viewer: a sweep has no create path, and none is worth building while Node::Sweep evaluates to a refusal
status: parked
opened: 2026-12-04
priority: P1
cost: H
parent: the-viewer-cannot-author-a-loft-tube-shell-or-sweep
blocked_on: [node-sweep-has-no-evaluating-spelling]
---


Split off `the-viewer-cannot-author-a-loft-tube-shell-or-sweep` (2026-12-04).

**The node.** `Node::Sweep { profile, path, stations, v_degree }`
(`crates/editor-core/src/node.rs`, `Node::Sweep`): a rigid profile
carried along a path, where the path is a PROFILE whose first loop's
chain is the trajectory.

**There is no working API door.** Two facts, both editor-core/kernel
ground:

- It evaluates to a refusal, always. `wire_sweep`
  (`crates/editor-core/src/eval/wire.rs`) checks its counts and that
  both operands read as profiles, then returns
  `NodeErrorKind::CurvedSolidFrontier { what: SWEEP_FRONTIER }`: the
  recipe's path operand is a profile LOOP (a closed chain), while the
  rigid-profile sweep needs ONE open curve, so every recipe-expressible
  sweep waits on a joined-path composition lane. The swept-body
  machinery is live only at the library API (`sweep::sweep_body`).
- Python binds no constructor for it (`crates/pncad-py/src/py/doc.rs`
  has `tube`, `hollow_tube`, `loft` and `shell`, and no `sweep`).
  `Node::Sweep` is a public variant, so a Rust caller can insert one;
  it then refuses at evaluation.

**Inputs, for when the node builds.** A profile (the viewer authors
these), a path (an open trajectory: the viewer's profile editor authors
loops, and whether an open chain is a document value at all is the
editor-core question above), and two Count slots (`SlotId::Stations`,
`SlotId::VDegree`) edited afterwards.

**Not done this sitting (2026-12-04)**: a viewer gesture that can only
ever author a refusal is not a create path. The blocker is the one
`work/pydoor/the-klein-loop-sweep-has-no-document-spelling.md` names
(the sweep banked, and no node authors an open path); this row waits on
it and stays open until a sweep evaluates.
