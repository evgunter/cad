---
id: no-selection-says-where-an-axis-stands
kind: issue
title: No selection predicate says where a cylinder's axis stands, so a caller filters the frames by hand
status: open
opened: 2026-12-26
priority: P4
cost: M
---


"The cylinders whose axis stands on a peg centre" cannot be said to
either selection door. The kernel's (`crates/topo/src/query.rs`) selects
by kind and by adjacency. The document's `GeomPred`
(`crates/editor-core/src/names/geompred.rs`) adds `PlaneDistance` and
`FaceLean`, which read planes and leans, and nothing that reads an axis's
position.

`demos/tour/src/twopeg.rs`, `peg_walls`, selects the cylinders by kind
and then compares each frame's origin with the peg centres to a tolerance
of its own. A frame's origin is any point of the axis, so that holds only
because these axes are parallel to z.
