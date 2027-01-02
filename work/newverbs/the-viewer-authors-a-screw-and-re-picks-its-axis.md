---
id: the-viewer-authors-a-screw-and-re-picks-its-axis
kind: issue
title: viewer: a screw has no create path, and its axis is said and not picked
status: open
opened: 2026-12-26
priority: P1
cost: M
---

`Node::Sweep` with `SweepMotion::Screw` builds from Rust and Python
(`a-document-and-python-sweep-along-a-screw`). In the viewer a screw's values are rows that
are edited, and its axis is said above them (`crates/viewer/src/axispick.rs`, `axis_said`),
but no gesture makes one.

**What is missing.**

- **A create path.** `the-viewer-cannot-author-a-sweep` owes the sweep along a path, and with
  it the authoring of an open path, which a rod's outline is too (`ScrewStance::Around`). A
  screw is the same node with the other motion, so it is best offered by that tool: the
  section, how it stands to the axis, the axis, the climb and the turns.
- **The axis picked in the picture.** The axis tool (`AxisTool`, the same file) is a
  revolve's: `AxisTool::of` answers a revolve alone, and its candidate lines are the ones a
  revolve may turn about, which a side of the profile itself is and a screw's axis never is
  (`LineFault::OwnPiece`).
- **The axis drawn.** The picture draws a revolve's from its `axis` output
  (`crates/viewer/src/sketch.rs`, `revolve_axis`). A screw's sweep has the
  same output, and `revolve_axes` asks a revolve's alone.

**Done when** a first-time author makes a spring and a threaded rod from the viewer's doors
alone, and re-picks and sees a screw's axis as a revolve's.
