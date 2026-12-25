---
id: a-named-side-that-is-a-flip-cannot-be-turned-over
kind: issue
title: the sense of a mate whose named side is itself a flip cannot be changed
status: open
opened: 2026-12-25
priority: P3
cost: E
---


## Finding

A flag or frame mate is turned over by a flip on one of its sides. Where
that side is a named variable whose definition is itself a `Flip`, choosing
the other sense is refused with "this edit leaves an unnamed variable with
no name and more than one reader", and the row stays held.

The viewer writes a `Flip` of the named variable (`toggled` in
`crates/viewer/src/placement.rs`). The edit door folds a flip of a flip into
the pose under both (`crates/editor-core/src/edit.rs`, at
`PoseDef::Flip`), so the mate then reads the unnamed pose that the named
variable flips, which has two readers from then on.

Found by the review of PR 11086 (`p22_` on the branch `review/11086`).

## What it should do

The sense changes, or the row says what stands in the way in words about
the mate: that the side is the named pose, and that the pose under it needs
a name. Turning the other side over instead would write a mate with neither
fault, where that side is not such a variable too.
