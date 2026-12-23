---
id: a-failure-callout-re-measures-every-frame
kind: issue
title: a failure callout can be drawn at another size than it was placed at on every frame, so egui's red perf warning covers the toolbar, Undo included
status: closed
opened: 2026-12-18
priority: P0
cost: M
branch: ux/still-callouts
pr: 9798
closed: 2026-12-22
---


## Finding

Ev, in chat (2026-12-18), with a hollow elbow whose major radius equals
its minor radius (it fails in name emission, a kernel defect reported
separately) and a straight tube mated to it: a red error "egui PERF
WARNING: request_discard has been called 467 frames in a row
crates/viewer/src/pane/viewport.rs:2412 a failure callout was drawn at
another size than it was placed..." covers the buttons at the top,
Undo included.

egui paints that warning (`Context::debug_painting`, egui 0.36.1
`context.rs` about 2640) at the screen's top-left in debug builds
whenever `request_discard` has been called three or more frames in a
row, so it lands over New, Open, Save and Undo. The viewer calls it from
`failure_callouts` (`pane/viewport.rs` about 2404 to 2412) whenever a
callout's drawn size differs by more than 0.5 from the size it was
placed at (`want.size`, last frame's area rect), or the overflow line
("and N more failures:") differs from its corner.

## What was driven

`examples/drive.rs` (release), Add → New hollow elbow tube, major radius
typed as 0.005 m: the node fails, its site is empty, and its callout
docks at the viewport's top-left. With the elbow alone and with a
product copy of it, at windows from 800×600 to 1920×1080 and at 1, 1.25,
1.5, 1.75 and 2 points per pixel, the callout re-measured on two passes
and then settled (420×120 unmeasured, drawn 430×108, then 430×111). So
the lone failure does not loop; Ev's document, with a placement mated
to the elbow in the elbow's space, was not reproduced here. A lane
starts by rebuilding Ev's case: a straight hollow tube placed into the
elbow's space, an axis or frame mate to an edge of the elbow, then the
elbow failed.

## Likely causes, to confirm

- An egui `Area`'s content is laid out in last frame's rect
  (`area.rs` `content_ui`: `max_rect = state.rect()`), so a callout's
  size depends on the size it had before, and `place_callouts` places
  by that size. Where the place in turn changes the room the content
  gets (a callout near the screen's right edge, or two callouts placed
  around each other or an anchor), size and place can chase each other
  and never meet.
- The overflow corner is `measured.min(rect.shrink(CALLOUT_GAP).size())`:
  when the overflow line's own size is larger than the room, the corner
  is clamped and the drawn line never equals it, so every frame
  discards.

## Fix

Whatever the cause, a still frame must not discard: re-measure once
per change of what is shown (the failure's words, the anchor, the
viewport's size), not on every frame whose size disagrees, and compare
against a size that the same layout can reach. Add a test in the shape
of `hold.rs`'s `reviewer_no_discard_repeats_on_a_still_frame`: a still
frame with failures shown takes one pass.
