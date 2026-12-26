---
id: a-second-pair-of-picks-makes-the-mate-finer
kind: unit
title: In the placement editor, a second pair of picks makes the mate finer instead of being refused
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: H
pr: 11297
---


## What

A person rests a bracket's foot on a plate, then picks the bracket's side
and the plate's side to bring them level. Today the second mate is
refused as overconstrained, and the panel offers nothing. The way to say
it is one finer mate (`[placement.placement]`, "Constraints are on equal
footing", and `[variables.poses]`).

## Done when

- A second pair of picks that no separate mate can hold, and that adds
  something to the first, makes the first mate finer, in one undo step.
  The row lists every pair, and removing the last one gives back the
  coarser mate.
- A value whose freedom goes is said, as the viewer's README already
  asks. The slide that is left keeps the copy where it stands.
- Where the two bodies' angles differ, the draft says by how much. The
  editor measures this for its words only, and the kernel never does.
- A pair that adds nothing (two parallel pairs of planes) is refused as
  today, and its recourse is an assertion.
- `one_mate.rs`'s offer for an axis and a plane is the pivot, which
  leaves the spin free, and not a frame that freezes it as a number.
- `crates/viewer/README.md`, "The placement editor commits a placement's
  whole bundle", says so in place of "a mate that repeats an equation is
  refused where it is written".

## What it became (2026-12-25)

The design is in `crates/viewer/README.md`, "The placement editor commits a
placement's whole bundle", and the kernel's side in
`crates/editor-core/ASSEMBLY.md` (`finer_mate`, `said_apart`). What it leaves:

- A pivot with a pair of flats beside it, or a flag with an axis, is still
  refused, since no cut makes a pose of the two:
  `a-pivot-and-a-flat-make-no-finer-pose`.
- Of two edges picked on a rested part, a flag holds the one way round that
  sets both faces on one side of the line.
