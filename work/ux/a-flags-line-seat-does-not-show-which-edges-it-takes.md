---
id: a-flags-line-seat-does-not-show-which-edges-it-takes
kind: issue
title: a flag's empty line seat does not show which edges it takes, and lets another face's be clicked
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

Once a flag mate's side has its face, its line seat takes an edge of that
face or a second flat face. Any edge of the part can still be clicked.
Hovering an edge that is none of the face's draws no line, and clicking it
holds the draft with "the edge does not bound the face". Nothing shows
beforehand which edges would do.

A pivot's corners are shown: `PlacementEditor::point_candidates`
(`crates/viewer/src/placement.rs`) offers the corners of its face alone,
each drawn as a dot. There is no such mark for an edge.

## Read 2026-12-26 (nothing run)

- The pivot's own list cannot be reused as it is. `pivot_corners`
  (`placement.rs`) reads `pncad::select::boundary_corners`, whose
  `BoundaryEdge` (`names/interrogate.rs`) carries the two ends and a circle's
  centre, and not the edge's name. It also leaves out an edge with an end that
  has no name of its own. A list of edges needs the name added there, or
  another read.
- `Held::candidates` (`marks.rs`) is a list of `VertexSelection`, drawn as
  dots, and `asked_corners` (`pane/viewport.rs`) gathers it for the pick's
  wider reach as well. An edge mark needs its own list beside it.
- A second flat face is also a legal line, so marking the face's edges alone
  shows a part of what the seat takes.
