---
id: a-stand-in-caption-keeps-the-width-it-was-last-drawn-at
kind: issue
title: a stand-in's caption wraps to several rows in a wide viewport, because it is laid out in the width it was last drawn at
status: dispatched
opened: 2026-12-22
priority: P3
cost: E
branch: ux/foot-captions
---

## Finding

Found by the `ux/still-callouts` lane sweeping for siblings of
`a-failure-callout-re-measures-every-frame`. `stand_in_captions`
(`crates/viewer/src/pane/viewport.rs`) draws each caption in an
`egui::Area` and sets no width. egui lays an area's content out in the
size the area had on the last frame, so the caption's label wraps in its
own last width and never grows back.

Driven headless, one oversized fillet on the plate in a 1600×1000 window:
the fillet labelled `a`, the caption is one row, 169 points wide.
Relabelled `a hollow elbow tube, the long way round`, it is three rows,
162 points wide, though the viewport has room for one row. It wraps to
three rows with that label from the start too, where the area is first
drawn at egui's default size.

It asks for no discard, so it draws no warning; it covers more of the
picture's foot than it needs, and two captions, set 22 points apart, are
drawn over one another once one wraps.

## Fix

Give the caption a maximum width of its own, the viewport's less a gap,
and stack several by their drawn heights.
