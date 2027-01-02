---
id: the-graph-panes-first-finger-pans-during-a-pinch
kind: issue
title: The graph pane's first finger pans it during a pinch
status: open
opened: 2026-12-30
priority: P2
cost: E
refs: [orbit-and-pan-have-no-touch-gesture]
---

## What

The recipe graph's pane (`crates/viewer/src/pane/graph.rs`, where
`cam.pan += response.drag_delta()` stands beside the read of
`input.zoom_delta()`) pans by the pointer that the toolkit makes of the
first finger, and zooms by the toolkit's pinch, in the same frame. So in a
browser's page a pinch over the graph also pans it by the first finger,
and it zooms about that finger and not about the middle of the two. Read
from the code, and not tried on a phone.

The picture reads its fingers by `input::Touches`, which pans by one
finger alone and gives a pinch about the fingers' middle. The graph's
camera is its own, so it needs the reading and not the camera's
operations.

## Done when

In a page, a pinch over the graph keeps what is between the fingers there,
one finger pans it, and a tap still selects.
