---
id: the-offer-to-move-an-added-part-into-the-world-raises-an-alarm
kind: issue
title: pressing "Move … into the world and add to the product" on a part just added says "a committed placement was discarded", for a move that the person never made
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/mate-sense
closed: 2026-12-23
pr: 10093
---

## Finding

Driven at 1280×800 on main `42c927aa7` (exploratory drive 3, things made of several bodies), from a fresh start each time.

Add a part, then press the button that its pane offers. It works, and the
status line says: "free move: a committed placement was discarded — pin 1
was free-moved in an unnamed space, which is not in the document, so that
free-move is gone". The person moved nothing. It reads as if work was lost,
at the first act on every added part.

Mating the copy with `Into the world` gives another form of it: "pin 1's
free-move moves Space, which is not shown — every body in it is read by an
operation and drawn there — so there is no picture …", cut off at the edge.

The part, `pin.txt`, and the plate, `plate.txt`, into one folder `a1`:

```text
window 1280 800
settle
click "Add"
click "New profile"
settle
click "m"
click "mm"
settle
click "Add circle loop"
settle
click "Extrude"
settle
type "20"
key Enter
settle
click "Place Extrude 1 into the world*"
settle
save a1/pin.pncad
```

```text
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
click "10 mm" 0
type "60"
key Enter
settle
click "10 mm" 0
type "40"
key Enter
settle
click "Extrude"
settle
type "5"
key Enter
settle
click "Place Extrude 1 into the world*"
settle
save a1/plate.pncad
```

Then:

```text
window 1280 800
open a1/plate.pncad
settle
click "Assemble"
click "Add part…"
settle
click "add" 0
settle
click "Move pin 1 into the world*"
settle
dump
```

## Where it comes from

**Add part…** draws the copy clear of the rest by writing a display frame,
`DisplayState::place_space` (`crates/viewer/src/display.rs`), "of the kind a
free-move commits". When the copy leaves its space the frame has nothing to
stand on, and it is reported as a person's lost free-move
(`AdmissionFault::NoSuchSpace`, `AdmissionFault::NotShown`).
`DisplayState::take_space_frame` already treats an undo of the insert as no
loss: "nobody's frame is lost".

## What would close it

A frame that the insert wrote, and that no gesture has moved since, is
dropped with nothing said.

## Band

P2: nothing is lost, and it comes up for every added part.

## Closed (2026-12-23)

PR 10093. A frame that an insert wrote goes unsaid. One that a person moved is still said.
