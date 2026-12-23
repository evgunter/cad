---
id: a-boolean-opened-on-the-new-cutter-takes-it-as-the-body-kept
kind: issue
title: the boolean tool takes the selected body as the one kept, so a cutter just drawn is kept and the part is cut away
status: open
opened: 2026-12-23
priority: P2
cost: E
design: true
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

A person draws a cutter on the part, extrudes it, opens `Combine` >
`Boolean tool…`, presses `subtract`, and clicks the part. The cutter is still
selected from the extrude, so the tool opened with it as the body kept:

> body kept: Extrude 2; body removed: Extrude 1

Committed, the part is gone and the cutter is what is left. The line does
say it, in one short row that reads as confirmation. There is no way to swap
the two; `Clear picks` and picking both again works.

The box (the script every step below starts from):

```
window 1280 800
settle
click "Add"
click "New profile"
settle
click "m"
click "mm"
settle
click "Add rectangle loop"
settle
click "width = "
type "60"
key Enter
settle
click "height = "
type "40"
key Enter
settle
click "Extrude"
type "30"
key Enter
settle
click "Zoom to fit"
settle
```

Then a profile on a face, extruded, and the subtraction:

```
clickat 340 480
settle
click "Add"
click "New profile on a face…"
settle
click "New profile on a face"
settle
click "Add circle loop"
settle
click "Extrude"
type "20"
key Enter
settle
click "Combine"
click "Boolean tool…"
settle
click "subtract"
settle
clickat 480 560
settle
dump
click "Commit boolean"
settle
picture cut.png
```

## Where it comes from

`BooleanTool` in `crates/viewer/src/combine.rs` seeds from the selection, and
`crates/viewer/src/seats.rs` says seats fill in order, by design. The order is
right for a part selected first and wrong for a cutter just made, which is
the common one.

## The choice

A swap beside the two names; or the kept body asked for by name, with the
selection taken as the tool where the operation is `subtract`; or a preview
of what is left.

## Why P2

The result is plainly wrong on the screen and picking again puts it right,
but it is the natural order of clicks for every cut made with a body.
