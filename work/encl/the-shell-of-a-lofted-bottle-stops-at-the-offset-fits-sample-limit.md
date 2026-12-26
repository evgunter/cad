---
id: the-shell-of-a-lofted-bottle-stops-at-the-offset-fits-sample-limit
kind: issue
title: a bottle lofted from a rectangle to a circle cannot be hollowed: one wall offset fit stops at 2304 samples with 1.45e-9 m against 1e-9
status: open
opened: 2026-12-23
priority: P1
cost: H
refs: [a-loft-between-a-rectangle-and-a-circle-refuses]
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

A bottle: a 40 × 30 mm rectangle lofted over 40 mm to an 8 mm circle
split into 4 arcs, a 12 mm neck of the same circle extruded and joined, then
the whole shelled open at the neck at 0.5 mm. After about 16 s:

> the shell op refused: a face could not be offset inward: the offset
> surface's fit reached its limit of 2304 samples, and its best certified
> error was 0.0000000014459086693172432 m against a tolerance of
> 0.000000001 m. Recourse: split the face so each piece needs fewer samples

Without the shell the part builds at every step. The recourse is not
something a person can do to a loft's wall in the viewer.

The whole script, as run (about 20 s):

```
window 1280 800
settle
click "Add"
click "New profile"
settle
click "m"
click "mm"
click "Add rectangle loop"
settle
click "width = "
type "40"
key Enter
click "height = "
type "30"
key Enter
settle
click "Add"
click "New profile"
settle
click "Add circle loop"
settle
click "Add"
click "Loft tool…"
settle
clickat 325 416
settle
clickat 422 456
settle
click "Commit loft"
settle
clickat 300 142
settle
click "circle"
click "split circle"
settle
click "radius = "
type "8"
key Enter
settle
click "phase = "
type "-135 deg"
key Enter
settle
clickat 440 470
settle
click "10 mm"
type "40"
key Enter
settle
click "Zoom to fit"
settle
click "Add"
click "New profile on a face…"
settle
clickat 420 268
settle
click "New profile on a face"
settle
click "Add circle loop"
settle
click "radius = "
type "8"
key Enter
settle
click "Extrude"
settle
type "12"
key Enter
settle
click "Combine"
click "Boolean tool…"
settle
click "Pick Loft 1 too"
settle
click "Commit boolean"
settle
click "Reshape"
click "Shell tool…"
settle
clickat 420 142
settle
click "Commit shell"
settle
dump
```

## Where it comes from

`crates/geom-brep/src/offset_fit.rs` (near :862), the total cap
`OFFSET_FIT_SAMPLE_CAP`. `shell/a-saddle-walls-offset-fit-stalls-short-of-the-default-eps`
(closed) chose 48² from the twisted loft's saddle wall, which certifies on
49 × 26. This wall runs from a straight side to an arc. Not verified: which
wall it is, and what grid would certify it.

## Why P1

Hollowing a bottle is what a person makes one for. It is not P0, because a
rectangle-to-circle loft is past the everyday shapes, but nothing on the
screen leads out of it.

## Read 2026-12-26 (nothing run)

Is there a way out that is not splitting the wall? In the API, yes. The cap is
multiplied by the call's work allowance (`OFFSET_FIT_SAMPLE_CAP`'s doc,
`crates/geom-brep/src/offset_fit.rs`), `topo::shell` takes a `WorkAllowance`,
and `EvalOptions` holds one (`editor-core/src/eval/mod.rs`, 1 by default). The
refusal's words now offer it first: "allow more work, with a work factor above"
the one in force, "or split the face". The text quoted above has only the
second, so it is likely from before that.
On the screen, no: nothing under `crates/viewer/src` names an allowance or a
work factor, so the recourse's first half has no control there either.
Next step: evaluate the row's document at a factor of 2 to learn whether one
more round certifies 1e-9, and on which wall and grid.
