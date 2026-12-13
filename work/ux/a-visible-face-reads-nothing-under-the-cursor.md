---
id: a-visible-face-reads-nothing-under-the-cursor
kind: issue
title: after an orbit and Zoom to fit, a click on the plate's plainly visible front face reads 'nothing under the cursor'
status: closed
opened: 2026-12-13
priority: P2
cost: M
refs: [edge-picking-is-unforgiving, a-row-of-holes-lights-the-checks]
closed: 2026-12-13
---



## Finding

Driven (drive 2 follow-up, item 3, in
`a-row-of-holes-lights-the-checks`), on a build of `ux/lane-base`
(which carries PR 8981's viewport change): a plate, `Zoom to fit`,
an orbit (`vdrag 0.5 0.5 0.5 0.15 middle`) and back
(`vdrag 0.5 0.15 0.5 0.5 middle`), `Zoom to fit`, the Boolean tool
open. `vclick 0.325 0.750`, plainly on the plate's front face in the
picture, read "boolean tool: nothing under the cursor — no pick
taken"; `vclick 0.325 0.548` on the top face picked.

Not diagnosed. First check whether it reproduces on `main` (PR 8981
changes the pick's measure of a datum's outline, not of a body's
face). A face that is drawn and cannot be clicked is P1 if it is
general; it is banded P2 until reproduced.

## Closed (2026-12-13): not a defect

The 8981 FULL review drove the same steps headless at `ux/viewport` 7c586260d8, at `window 1400 900`. `vclick 0.325 0.750` lands about 15 px below the front face's bottom edge, so "nothing under the cursor" is correct.

A sweep down fx = 0.325 picks Extrude 1 at fy 0.678, 0.715 and 0.725, and nothing at 0.735 or 0.745. The edge sits at fy ≈ 0.731 in the picture, so the pick and the picture agree to about 3 px.

The drive's fractions put the click on the face only when read against the whole window, (455, 675) of 1400 × 900. `vclick` takes fractions of the viewport rect, which here is `0,59 923×841`. The miss was a coordinate slip in the drive. Nothing in the viewer is at fault.
