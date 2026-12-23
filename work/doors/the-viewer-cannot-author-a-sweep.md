---
id: the-viewer-cannot-author-a-sweep
kind: issue
title: viewer: a sweep has no create path
status: open
opened: 2026-12-04
priority: P0
cost: H
parent: the-viewer-cannot-author-a-loft-tube-shell-or-sweep
refs: [node-sweep-has-no-evaluating-spelling, python-authors-a-path-and-a-sweep]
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

- 2026-12-06 — opened: its trigger, `node-sweep-has-no-evaluating-spelling` (PYDOOR), closed. `Node::Sweep` now reads `{ profile, path, heading }`: `path` is a `Node::Path`, an open chain of line and arc legs written in the PATHS steps, and `heading` an Angle in the profile's plane. A sweep builds along its path (`wire_sweep`, `crates/editor-core/src/eval/wire.rs`; DESIGN `[variables.kinds]`), and refuses typed (`NodeErrorKind::PathSweep`) at a cusp, at a section reaching across a corner's or an arc's axis, and as `sweep::path_sweep` does otherwise. The facts above about `SWEEP_FRONTIER`, `stations` and `v_degree` no longer hold; the inputs a create path gathers are a profile, a path and a heading. (PYDOOR sweep-eval lane)

- 2026-12-13 — evidence from UX's exploratory drive 2 (`ux/drive-2`): a first-time author asked to sweep a profile along a curve finds no door. `Add feature`, `Combine bodies`, `Reshape a body` and `Assemble parts` list no sweep and no path; a profile's Properties offer `Extrude` and `Revolve` only, and `Add path loop` adds a closed loop to the profile. Since the 2026-12-06 note the node builds, so this is the one sweep that cannot be authored from the GUI at all; by UX's bands (Ev, 2026-12-10: P0 if something cannot be authored at all) it reads as P0 for a person at the window. (UX drive lane)

- 2026-12-23 — Banded P0 on request in chat, and re-titled: the node has built since 2026-12-06 and Python binds it (`Node.path`, `Node.sweep`), so the gesture is all that is missing. (Survey session)
