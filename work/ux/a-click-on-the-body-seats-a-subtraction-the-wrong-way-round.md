---
id: a-click-on-the-body-seats-a-subtraction-the-wrong-way-round
kind: issue
title: the Boolean tool opens with the newest body as the one to keep, so clicking the part then removes the part
status: open
opened: 2026-12-23
priority: P2
cost: E
---


## Finding

Driven at 1280×800 on main `0561d22df` (exploratory drive 3), from a fresh start each time, and replayed with the same result on `4e28e7d0e`.

A plate, a circle drawn on its top, extruded by a negative distance into
it, then `Combine`, `Boolean tool…`, `subtract`. The extrude is still
selected, so the tool reads "body kept: Extrude 2; body removed: none
picked", with an offer under the buttons, `Pick Extrude 1 too`.

- Pressing the offer gives "body kept: Extrude 1; body removed: Extrude 2":
  right.
- Clicking the plate in the picture gives "body kept: Extrude 2; body
  removed: Extrude 1", and Commit leaves what the plate does not cover of
  the plug.

So two ways of saying "the plate too" give opposite cuts. The tool's
sentence asks for a click ("pick the body to keep, then the body to
remove"), and there is no way to swap the two but `Clear picks` and both
picks again. The words are plain and the picture shows it, so it is
noticed, after the commit.

```text
click "Combine"
click "Boolean tool…"
settle
click "subtract"
settle
clickat 300 420
settle
dump
```

## Where it comes from

The offer puts the body stood on first (`stands_on_row`,
`crates/viewer/src/pane/create.rs`, and its hover says so). A click fills
the next seat. Which of the two code paths a click takes was not traced
further.

## What would close it

A click on the body that the first pick stands on seats as the offer does,
or the two seats can be swapped with one press.

## Met by a second drive on the same day

A cylinder drawn on a box's front face, extruded, then `subtract` and a click
on the box: "body kept: Extrude 2; body removed: Extrude 1", and after the
commit the box is gone. It reads the one short row as a confirmation. The
seats are filled in order by design (`crates/viewer/src/seats.rs`), which is
right for a part selected first and wrong for a cutter just made.

## Band

P2: a hole by subtraction is the ordinary case, and the result is seen.
