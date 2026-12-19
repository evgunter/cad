---
id: the-viewer-opens-on-a-sample-part
kind: issue
title: the viewer opens on a plate with a hole instead of on nothing
status: closed
opened: 2026-12-10
priority: P1
cost: E
closed: 2026-12-11
pr: 8956
---

## Finding (Ev, in chat, 2026-12-10)

"Right now it opens with some arbitrary part when it should probably
open with nothing." Launched with no path, the viewer builds
`scene::plate_with_hole` as its document
(`crates/viewer/src/app.rs:1030`): three nodes, a plate drawn, and the
first thing a new user has to do is press **New…** to get rid of it.

Driven: `window 1400 900`, `settle`, `nodes` reads `Profile …`,
`Extrude …`, `Place …`, all Ok, before anything was done.

## Fix

Start on an empty untitled document (what **New…** gives). The plate
stays reachable as a fixture where tests use it
(`app.rs:3741`, `app.rs:3775`); check the startup rows that expect a
body on screen and point them at a fixture instead.
