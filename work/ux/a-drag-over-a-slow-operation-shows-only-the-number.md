---
id: a-drag-over-a-slow-operation-shows-only-the-number
kind: issue
title: While a value that a slow operation reads is dragged, the picture shows nothing of the new value
status: open
opened: 2026-12-24
priority: P2
refs: [a-cheap-result-waits-for-the-slow-one-beside-it]
---

## What a person sees

The design in `crates/viewer/GUI-DESIGN.md` GQ6 leaves a body's last
picture in its place, faded, while the body is worked out again. Over an
operation of a few seconds, a person who drags a hole's diameter sees
the old holes until they stop, and judges by the number alone. The only
thing that moves is the profile's outline, which the plate mostly hides.

## What was tried

Mock-ups, `scratch-pictures/held-plate.png` and `held-copies.png` on
`scratch/designer-b-beside` (fc44923eb):

- **The changed inputs' own edges, drawn over the faded body: does not
  work.** A cutting tool is longer than the plate is thick, so its
  circles float off the holes, and with one hole changed it cannot be
  told which. Over copies the lines gather at the original's place.
- **Circles on the plate's face: reads well.** But that is where the
  tool meets the plate, which is part of what the subtract is working
  out, and over copies each has to be carried through its placement.

## What it has to decide

Which curves to draw, for which operations, how far downstream, and
whether they show through the body. It wants a design of its own, judged
in the app once the faded picture exists.

## What is left of it (2026-12-25, PR 11194)

A drag's runs now come to their end while it goes on, so the body itself
follows, a run or two late: a cut of half a second is drawn two or three times a
second. What is left is an operation of some seconds, whose body is as late as
the operation is long.
