---
id: a-second-pair-of-picks-makes-the-mate-finer
kind: unit
title: In the placement editor, a second pair of picks makes the mate finer instead of being refused
status: open
opened: 2026-12-24
priority: P1
cost: H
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

## What PR 11087 has done of it (2026-12-25)

- `one_mate.rs` holds no table: it asks the kernel's `mate::finer_mate`, and
  offers a flag for two planes, a frame for that flag and a third, and a
  pivot for an axis and a plane, which leaves the spin a value.
- It is still a button under a refusal, for a draft of two mates, and only
  where the copy then holds both. The rest of the list above is owed: the
  second pair taken as it is picked, the row that lists every pair, the last
  pair's removal, the angle said where the two bodies' differ, and the
  README.
- A flag or a frame made from a mate with an offset keeps the number inside its
  cut, where the row neither shows it nor edits it. The button says so on hover.
  Still so with PR 11086, whose flag rows have an offset of their own, off the
  whole flag along its plane's normal: a number inside the cut is not read into
  it. Owed: the row shows it.
- The flag that the button writes turns a face that looks at the other over
  inside its cut, which is not the form that PR 11086's row reads seat by seat
  (`parts_of`), so such a row is shown whole and its faces are not picked again
  one at a time. Owed with the list of pairs.
- `finer_mate` holds the mate it is given first, so the picks' order is the
  caller's to pass.
