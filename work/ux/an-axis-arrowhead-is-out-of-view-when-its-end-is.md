---
id: an-axis-arrowhead-is-out-of-view-when-its-end-is
kind: issue
title: an axis's arrowhead is above the pane when the end it points to is, so the line says no direction
status: open
priority: P3
cost: M
refs: [9810]
opened: 2026-12-23
---

An axis is drawn past both ends of its body with an arrowhead at the end it
points to (`crates/viewer/src/marks.rs`, `axis_legs` and `arrow`). Zoomed in so
that end is off the pane, the line crosses the view with nothing to say which
way it points. Found by PR 9810's reviewer.

## Fix

Stand the arrowhead on the last stretch of the line in view. The legs are made
in the document's space, where no camera is known, and the shader's `vs_edge`
sees one segment at a time, so neither can place it today: either
`pane/viewport.rs`'s `frame_marks` hands `marks::given` the stretch in view, or
the head becomes its own kind of segment that the shader stands at the clipped
end.
