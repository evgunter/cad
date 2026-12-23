---
id: the-graph-strip-shrinks-to-unreadable
kind: issue
title: the recipe graph strip zooms out to unreadable 5 × 6 px labels at two nodes, and new nodes land outside it
status: closed
opened: 2026-12-11
priority: P2
cost: M
closed: 2026-12-23
pr: 10059
---

## Finding

Seen from the second node on: labels cannot be read or clicked by
text; reselecting the profile needed the inspector's `reads profile:` link
or `Find a node`. New nodes (Fillet, Union) land outside the strip's
visible area. Wanted: a minimum label size (scroll rather than shrink),
and the strip keeps the new or selected node in view.

## Closed (2026-12-23)

The pane never zooms out by itself past the size at which names can be read
(`READABLE` in `crates/viewer/src/pane/graph.rs`). A graph too large for that,
as one opened from a file, opens on the last thing made. **Fit** shows all of
it, as small as that takes. New and selected nodes are brought into view since
PR 9994.
