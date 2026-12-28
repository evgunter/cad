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
