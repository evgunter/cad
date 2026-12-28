---
id: kernel-refusals-number-stations-loops-and-corners-from-zero
kind: issue
title: a kernel refusal numbers path stations, loops, segments and corners from 0, which nobody reading it can count
status: open
opened: 2026-12-22
---


## Finding

A loft refusal numbers its **sections** from 1, by
`geom_core::ordinal`, the numbering the pane's reads row uses. The
other positions a kernel refusal prints are its own indices, from 0:

- a path sweep's stations: `SkinError::PathTangentVanishes`,
  `PathStationsCoincide`, `PathFoldsBack`, `PathRollAlongTangent`,
  `PathUndecided` and `StationNotFinite` in `crates/sweep/src/skin.rs`
  ("the path's stations 0 and 1 coincide");
- a loft's loops, segments, corners and joints: `LoftError`'s arms in
  `crates/sweep/src/loft.rs` ("corner 0 of loop 0").

Loops are not a plain slip: the profile pane numbers a loop and its
steps from 0 as well (`crates/editor-core/src/node.rs`, "loop 0 step
2"), so changing the kernel's text alone would make the two disagree.
A station and a corner are different: a person wrote neither number,
and no pane shows one.

Found by reading, in the sweep of `ux/loft-refusal`; nothing was driven.

## Done when

Each of these names a thing the person can find: the path's step for a
station, the profile's loop and vertex for a corner. Loops and steps
change in the pane and the kernel together, or in neither.

## Met again in an exploratory drive (2026-12-23)

A profile that crosses itself (`drive.rs`, main at `0561d22df`) reads "profile is not simple: crossing
between loop 0 segment 0 and loop 0 segment 2", three times on one screen: on
the callout and in the failure ("the replayed profile failed validation: …"),
and under the rows ("does not validate: …"). The picture is very good, both
sides lit where they cross. The words are not: "segment 2" is the row
numbered 4, because `start at` and `continue smoothly` are rows and not
segments; the row numbered 2 is `continue smoothly`.

```
window 1280 800
settle
click "Add"
click "New profile"
settle
click "m"
click "mm"
click "Add path loop"
settle
click "pick a verb"
click "start at"
settle
click "☰"
click "Insert step after"
settle
click "pick a verb"
settle
click "line to"
settle
click "10 mm"
type "30"
key Enter
click "☰" 1
click "Insert step after"
settle
click "pick a verb"
settle
click "continue smoothly"
settle
click "☰" 2
click "Insert step after"
settle
click "pick a verb"
settle
click "tangent arc to"
settle
click "☰" 3
click "Insert step after"
settle
click "pick a verb"
settle
click "line to" 1
settle
click "30 mm" 2
type "10"
key Enter
click "0 mm" 3
type "-10"
key Enter
click "☰" 4
click "Insert step after"
settle
click "pick a verb"
settle
click "line to" 2
settle
click "point" 3
settle
click "Start (close)"
settle
```

## A path sweep's corner, from the window (2026-12-24, `doors/author-a-sweep`)

The sweep tool makes `NodeErrorKind::PathSweep` reachable from the
window. It counts legs from 1, which agrees with neither the editor's
rows (steps from 0, and a `continue smoothly` between two legs is a step
and no leg) nor itself: "the corner after leg 1 (the sweep's leg 2)"
gives a second number, of the kernel's own legs, that nobody can count
(`PathPlace::spelled`, `crates/editor-core/src/eval/mod.rs`).
