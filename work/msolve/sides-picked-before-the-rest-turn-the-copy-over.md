---
id: sides-picked-before-the-rest-turn-the-copy-over
kind: issue
title: Two sides picked level before the rest leave the copy upside down beside the plate
status: open
opened: 2026-12-26
priority: P2
cost: E
---

## What

A first pair of faces opens opposed, whatever it is
(`placement::opens_turned`, `MateRow::flip`), since nothing says what it is
for. A block's `+x` side and the plate's `+x` side both look along `+x`, so
picked first they turn the block half round, and the half turn is about an
axis across the face (`crates/editor-core/src/mate/turn.rs:59`, `across`),
which here turns the block upside down. The foot and the plate's top picked
next find the foot looking up, and bring the two level. The block hangs
beside the plate, upside down, where the same two pairs in the other order
stand it on the plate. The front picked first ends off the plate too, the
right way up: the block stands before the plate's front, and the rest picked
next brings its foot to the height of the plate's top, clear of it.

`crates/viewer/tests/finer_mate.rs`,
`a_first_pair_opens_opposed_whichever_it_is`, holds what each order gives.

## What might help

- A half turn that nothing decides could keep up what stands up: about the
  target's `z` where the face stands upright. The block then hangs beside the
  plate the right way up, and the rest sets it at the plate's height.
- The rule of a second pair (level where neither body is in the other) cannot
  serve the first: nothing yet says over what height the faces reach.

## Done when

- The two orders give one place, or the second leaves the copy the way up it
  was.
