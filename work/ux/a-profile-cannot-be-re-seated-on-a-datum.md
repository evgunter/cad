---
id: a-profile-cannot-be-re-seated-on-a-datum
kind: issue
title: a profile cannot be put on a datum once made: Draw on… seats faces only, and a free profile has no frame to re-pick
status: dispatched
opened: 2026-12-13
priority: P1
cost: M
refs: [the-revolve-axis-is-not-drawn, new-plane-ignores-the-picked-face]
branch: ux/draw-on-datum
---


## Finding

Split out of `the-revolve-axis-is-not-drawn` (2026-12-13): the half of
that row that waits on nothing. Ev made a revolve and found no way to
put its axis on a datum afterwards. Under #8952 a 3-D datum reaches a
revolve's axis through the frame its profile is drawn on, so putting
an existing profile on a datum is what makes that possible, and it
moves every reader of the profile with it.

## What to build (from the row's Design, ratified on #8952)

The profile's frame is one `Frame` read,
`ProfileProgram::on: Option<DrawnOn>` (`crates/editor-core/src/program.rs`),
and editor-core already evaluates a profile drawn on a datum
(`frame_datum`, `crates/editor-core/src/eval/wire/pose.rs`). Two cases:

- **From a face to a datum** is viewer work. The `Frame` slot is
  re-picked through the generic Re-pick tool, which writes the slot
  door's `SetParam` (`repick_write`, `crates/viewer/src/combine.rs`).
  Its seat (`FaceRole::DrawnOn`, same file) takes faces only, so it
  learns to seat a datum (whose output is a `Frame`, the slot's kind),
  and the tool gets the **Draw on…** name and a list of what moves
  (every reader of the profile). A profile that traces faces of the
  old face's body keeps those reads; whether they still stand on the
  datum is the slot door's frame rules' call (`check_written_node`).
- **From free to a datum, or from a frame back to free**, needs an
  editor-core door. A free profile has no `Frame` slot to re-pick,
  `on` is written only when the profile is inserted, and `SetProgram`
  cannot carry the plane by construction (DM6, its `compile_fail`
  doctest in `crates/editor-core/src/edit.rs`). The door writes `on`
  whole, through `check_written_node` as the slot door does.

Clicking a datum in a revolve's axis pick is the later half (the
revolve row, parked on SELFREF U7); this row is the re-seat it leads
to.
