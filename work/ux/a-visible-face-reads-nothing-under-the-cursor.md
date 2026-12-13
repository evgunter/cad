---
id: a-visible-face-reads-nothing-under-the-cursor
kind: issue
title: after an orbit and Zoom to fit, a click on the plate's plainly visible front face reads 'nothing under the cursor'
status: open
opened: 2026-12-13
priority: P2
cost: M
refs: [edge-picking-is-unforgiving, a-row-of-holes-lights-the-checks]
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
