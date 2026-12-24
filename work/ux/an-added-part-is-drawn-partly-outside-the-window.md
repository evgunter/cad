---
id: an-added-part-is-drawn-partly-outside-the-window
kind: issue
title: a part just added is drawn beside what is there, and may be cut off by the edge of the picture, since the view does not move
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/part-version
closed: 2026-12-24
pr: 10107
---

## Finding

Driven at 1280×800 on main `42c927aa7` (exploratory drive 3, things made of several bodies), from a fresh start each time. The two files are made by the scripts in `the-offer-to-move-an-added-part-into-the-world-raises-an-alarm`.

`Add part…` on a plate that fills the view puts the new part to its right.
The pin's right side is cut off by the pane. The bracket, a larger part, was
half outside; with a second copy of it, `Zoom to fit` was needed before a
face could be picked.

```text
window 1280 800
open a1/plate.pncad
settle
click "Assemble"
click "Add part…"
settle
click "add" 0
settle
picture added.png
```

## Where it comes from

`clear_of_drawn` (`crates/viewer/src/pickindex.rs`) steps the new part past
everything drawn along x and does not ask what the camera shows. That
nothing moves the camera afterwards is seen, and not traced in the code.

## What would close it

The view is widened to hold the new part where it would not show whole, as
`Zoom to fit` does.

## Band

P3: one press of `Zoom to fit` mends it.

## Closed (2026-12-24)

PR 10107. The view steps back until the added part is in it, and never turns or pans.
