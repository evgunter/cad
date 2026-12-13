---
id: a-datum-is-drawn-at-a-fixed-world-size
kind: issue
title: a datum is drawn as a 20 mm square whatever the zoom, where it should be a fixed size on screen
status: review
opened: 2026-12-10
priority: P1
cost: M
pr: 8981
branch: ux/viewport
---
## Finding (Ev, in chat, 2026-12-10)

"Datums are shown, but they're at some fixed actual size, when instead
they should probably be a fixed size relative to the viewer."

`DATUM_HALF = 0.01` metres (`crates/viewer/src/sketch.rs:2210`) is the
half side of the square every datum is drawn as, its axes across it
(`datum_drawing`, `sketch.rs:2219`). Beside a 1 m part a datum is a
speck; beside a 5 mm part it swamps it.

## Fix

Size the square in screen space: a fixed number of points at the
datum's origin's depth, recomputed with the camera. The pick index
measures a cursor against the same outline (`datum_drawing`'s doc), so
the pick has to use the screen-sized outline too, which is the
non-trivial half: the index is built off the frame today. A plane
datum might also be drawn as large as the bodies' extent instead;
either way not a constant in metres.

## Landed (`ux/viewport`)

A datum is drawn at `sketch::DATUM_HALF_PX` (36 px) half side at its
origin's depth, recomputed with the camera (`sketch::ShownDatum::sized`).
The committed drawing is a unit square; the viewport sizes it after the
frame's camera fold (`pane::viewport::frame_camera`, beside the step
marks), the pick index sizes it against the picking camera
(`PickIndex::near`), and the selection marks against the view the
viewport sets on `DisplayView::screen` each frame. A reader that sets
no view (a test, a headless caller) draws and measures it at
`sketch::DATUM_HALF_UNSEEN` (10 mm). A fit frames the datum's origin
only, and the free-move session box reads only its origin.
