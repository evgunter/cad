---
id: a-failure-callout-is-drawn-over-the-axes-and-the-scale-bar
kind: issue
title: a failure callout near the viewport's foot is drawn over the axes and can cover the scale bar, because callouts are placed knowing of neither
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/planes-drawn
pr: 10158
closed: 2026-12-23
---

## Finding

Found sweeping for siblings of
`a-stand-in-caption-is-drawn-over-a-failure-callout`. Callouts keep clear
of one another, of the overflow line and of their anchors
(`place_callouts`, `crates/viewer/src/pane/viewport.rs`), and of nothing
else that is written over the picture:

- **The axes, driven on main.** `crates/pncad/tests/plate_param.pncad` in
  a 1280×700 window (`examples/drive.rs`), a fillet of 10 m on the block's
  edge, then `vdrag 0.5 0.3 0.08 0.67 right`. The callout stands from
  about (8, 522) to (397, 634), and the triad's `z` and `y`, at y 619 to
  648, are under it.
- **The scale bar**, along the same foot (`bearings_places`), by the same
  reading; not driven.
- **A selected profile's step numbers**, by the same reading; not driven.
  They stand where the profile does, so a callout covers them as it
  covers the model.

The captions do keep clear of all three.

## Fix

Give `place_callouts` the two places that `bearings_places` returns, as it
is given the overflow line. They are fixed to the viewport, so no callout
moves for them as the camera turns. A docked callout is at the top and
does not meet them.

## Closed (2026-12-23)

PR 10158. A callout keeps clear of both, and stands over them only where a small window leaves no callout any other place.
