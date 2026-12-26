---
id: the-viewer-cannot-author-a-sweep
kind: issue
title: viewer: a sweep has no create path
status: closed
opened: 2026-12-04
priority: P0
cost: H
refs: [node-sweep-has-no-evaluating-spelling, python-authors-a-path-and-a-sweep]
branch: doors/author-a-sweep
closed: 2026-12-25
pr: 10516
---

Split off `the-viewer-cannot-author-a-loft-tube-shell-or-sweep` (2026-12-04), which is merged here.

**The node.** `Node::Sweep { profile, path, heading }`: a rigid profile carried along a path. `path` is a `Node::Path`, an open chain of line and arc legs written in the PATHS steps, and `heading` is an angle in the profile's plane. It builds (`wire_sweep`, `crates/editor-core/src/eval/wire.rs`), and refuses typed (`NodeErrorKind::PathSweep`) at a cusp and at a section reaching across a corner's or an arc's axis. Python authors both nodes (`Node.path`, `Node.sweep`).

**What is missing** is the gesture. A create path gathers a profile, a path and a heading. The viewer authors profiles, whose loops are closed; it has no way to author an open path, so this row owes that too.

**Evidence.** On 2026-12-13, UX's exploratory drive 2 asked a first-time author to sweep a profile along a curve, and found no door. `Add feature`, `Combine bodies`, `Reshape a body` and `Assemble parts` list no sweep and no path. A profile's Properties offer `Extrude` and `Revolve` only, and `Add path loop` adds a closed loop to the profile.

Banded P0 on 2026-12-23, on request in chat: the one verb that cannot be authored from the GUI at all.

## Merged from `the-viewer-cannot-author-a-loft-tube-shell-or-sweep` (2026-12-24)

Ev reported in chat (2026-11-22): "there seems to be no way to create lofts in the gui (and probably other verbs too)". Loft, tube, hollow tube and shell have create paths now (`SessionOp::AddLoft`, `AddTube`, `AddHollowTube`, `AddShell`), so a sweep is the last verb of that report. The template is theirs: a gesture that commits the node, whose values are edited afterwards. Each new `SessionOp` also touches the exhaustive op tables (`crates/viewer/tests/gesture_table.rs`).

## What the lane found and built (2026-12-24, `doors/author-a-sweep`)

- **The document side was ready.** `DocEdit::SetProgram` writes a path's
  steps as a profile's, `NodeKindWanted::Path`, `Seat::Path` and the
  re-pick of a sweep's operands existed, and `SlotId::Heading` was a slot
  row. What was missing: an op for each insert (`SessionOp::AddPath`,
  `AddSweep`), the sweep tool, an editor that takes a path, and a picture
  of one. A path was drawn nowhere, so it could not be clicked.
- **One editor for both.** `sketch::ReadAs` says whether a node's steps
  are read as loops or as a path, and `sketch::steps_of` is the one place
  that says which nodes are written in steps. The step list, the preview,
  the draft, `SessionOp::EditProfile` and the outline all read it.
- **A failed path kept nothing to draw** (`editor-core`): `prepare_path`
  dropped the prefix that `read_path` had found. It answers it now, as a
  profile's does (`Evaluation::written`).

## Closed

PR 10516: a path is drawn step by step, bent, picked with a profile and
swept, and both stay editable. The bend's own button is PR 10931. Rounding
a corner that is already drawn is
`a-paths-corner-is-rounded-only-by-rewriting-its-steps`.
