---
id: a-re-picked-plane-is-not-drawn
kind: issue
title: the re-pick tool draws nothing of the plane, axis or frame it holds, and does not mark a face it holds once the selection moves on
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## Finding

Found sweeping for siblings of
`split-and-mirror-do-not-draw-the-plane-they-take`.

Driven (`examples/drive.rs`, 1280×700): a committed split, `Reads (…)` >
`Re-pick tool…` on its `tool:`, and another face picked. The panel says
"tool: the side wall over loop 0 step 2 of Extrude", and the picture lights
the face only as the selection. The split tool, which this stands in for,
draws the plane across the body, for the face held and for one hovered.

`frame_marks` (`crates/viewer/src/pane/viewport.rs`) asks the split, the
mirror, the blend, the assertion, the profile-on-a-face tool and the
placement editor for what they hold, and never the re-pick tool. So a face
that it holds loses its mark when the selection moves on, by reading.

## Fix

`Tools::plane_seats` answers for the split and the mirror. A re-pick of
their `tool` slot holds the same thing (`Repicking`,
`crates/viewer/src/combine.rs`), and can answer it too, with the body read
off the node. A re-pick of a frame or an axis draws as a mate's does
(`marks::given`).
