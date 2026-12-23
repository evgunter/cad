---
id: the-same-value-menu-button-is-an-empty-box
kind: issue
title: the button beside "same value as" is drawn as an empty box, because the app's fonts hold no ▾
status: dispatched
opened: 2026-12-23
priority: P3
cost: E
branch: ux/variable-offer
---


## Finding

Driven at 1280×800 on main `0561d22df` (exploratory drive 3), from a fresh start each time, and replayed with the same result on `4e28e7d0e`.

A plate extruded by 6 mm and then filleted at 6 mm: the fillet's radius row
reads `= 6 mm   □   same value as`. The text is `▾` (`offer_doors`,
`crates/viewer/src/pane/properties.rs`), and the picture shows an empty box,
so the one thing to press has no sign on it. The other menus draw their
arrow as a shape and are fine.

Seen in the drive's `picture`, which paints with the app's own fonts. Not
checked on a desktop window.

## What would close it

The arrow drawn as the other menus draw theirs.
