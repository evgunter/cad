---
id: a-second-hole-does-not-end-the-turn-of-a-pivot
kind: issue
title: A second hole on a second hole does not end the turn that a pivot mate leaves
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## What

A flange is set on another by rim on rim, and then a bolt hole on a bolt hole.
The second pair is refused, as a face beside a pivot is
(`a-pivot-and-a-flat-make-no-finer-pose`), and the person sets the turn by its
number. The hole ends the turn by where it stands off the axis and not by the
way it faces, so the direction that serves a face does not serve it.

DESIGN `[variables.poses]` has the principle: the pivot is held whole, and the
second is read for what is open, here the way to the second hole's axis from
the first. `PoseDef::Through` already builds a frame through an axis and a
point off it, so the reading may belong beside that. How far the two holes
stand apart is each part's own, as a face's distance from the axis is.

Found by all three designers of the fork on PR 12232.

## Done when

A second pair of parallel axes off a pivot's axis makes a frame, and an axis
with one a flag, by picks and in `finer_mate`; or the row says why not.

## 2026-12-29

The placement editor refuses the second pair by saying that it runs along the
first's axis and says nothing of the turn (`Why::AlongTheAxis` in
`crates/viewer/src/one_mate.rs`), and so does `finer_mate`
(`NoFinerMate::OneSays`, a direction mate that the pivot holds already).
