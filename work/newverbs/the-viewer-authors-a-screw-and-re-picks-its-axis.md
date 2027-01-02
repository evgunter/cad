---
id: the-viewer-authors-a-screw-and-re-picks-its-axis
kind: issue
title: viewer: a screw has no create path, and its axis is said and not picked
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2027-01-02
pr: 12513
branch: newverbs/viewer-authors-a-screw
---

`Node::Sweep` with `SweepMotion::Screw` builds from Rust and Python
(`a-document-and-python-sweep-along-a-screw`). In the viewer a screw's values are rows that
are edited, and its axis is said above them (`crates/viewer/src/axispick.rs`, `axis_said`),
but no gesture makes one.

**What is missing.**

- **A create path.** The sweep along a path has one since PR 10516 (`ToolKind::Sweep`), and
  with it the authoring of an open path, which a rod's outline is too (`ScrewStance::Around`).
  A screw is the same node with the other motion: the section, how it stands to the axis, the
  axis, the climb and the turns. Its second pick is a line, as a revolve's is, and no node.
- **The axis picked in the picture.** The axis tool (`AxisTool`, the same file) is a
  revolve's: `AxisTool::of` answers a revolve alone, and its candidate lines are the ones a
  revolve may turn about, which a side of the profile itself is and a screw's axis never is
  (`LineFault::OwnPiece`).
- **The axis drawn.** The picture draws a revolve's from its `axis` output
  (`crates/viewer/src/sketch.rs`, `revolve_axis`). A screw's sweep has the
  same output, and `revolve_axes` asks a revolve's alone.

**Done when** a first-time author makes a spring and a threaded rod from the viewer's doors
alone, and re-picks and sees a screw's axis as a revolve's.

## Closed

**Screw…** makes one from a selected profile or path and a click on its axis
(`crates/viewer/src/axispick.rs`, `AxisTool`, which now serves a revolve and a
screw). Re-pick… and Flip are on the axis row, and the axis is drawn. The
viewer's README says what each section starts at. Left open:
`a-made-screw-cannot-switch-between-turns-and-length`.
