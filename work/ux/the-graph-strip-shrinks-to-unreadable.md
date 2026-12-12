---
id: the-graph-strip-shrinks-to-unreadable
kind: issue
title: the recipe graph strip zooms out to unreadable 5 × 6 px labels at two nodes, and new nodes land outside it
status: open
opened: 2026-12-11
priority: P2
cost: M
---

## Finding

Seen from the second node on: labels cannot be read or clicked by
text; reselecting the profile needed the inspector's `reads profile:` link
or `Find a node`. New nodes (Fillet, Union) land outside the strip's
visible area. Wanted: a minimum label size (scroll rather than shrink),
and the strip keeps the new or selected node in view.
