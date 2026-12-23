---
id: a-path-loop-shows-no-way-to-its-next-side
kind: issue
title: after a path's first row nothing on the screen says how to add the next side: it is "Insert step after", behind an unlabelled icon
status: open
opened: 2026-12-23
priority: P1
cost: E
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

`New profile`, `Add path loop`, the first row's verb set to `start at`.
The pane then shows the one row, `Clear`, the three `Add … loop` buttons, and

> loop 0 is not closed: its last row has to end at "Start (close)"; nothing
> is drawn until every loop has a side with both its ends written

It says what the loop lacks, and nothing on the screen says how to give it.
There is no "add a side". The way is the row's ☰ icon, whose menu holds
`Insert step after`. The icon looks like a drag handle, and its hover tip
starts "drag to move this step".

```
window 1280 800
settle
click "Add"
click "New profile"
settle
click "Add path loop"
settle
click "pick a verb"
click "start at"
settle
dump
click "☰"
click "Insert step after"
settle
dump
```

Every further side goes through the same menu, so a profile of six sides
opens it six times.

## Where it comes from

`INSERT_AFTER` in `crates/viewer/src/pane/profile.rs` (near :1984), the row
menu's entry.

Wanted: at the end of an open loop, a visible control that adds the next
side, and the message naming it.

## Why P1

It is the second click of a first drawn profile, and nothing on the screen
leads past it.
