---
id: a-pivot-and-a-flat-make-no-finer-pose
kind: issue
title: A pivot mate and a pair of flat faces make no one mate, so a keyed shaft cannot be levelled by picks
status: open
opened: 2026-12-25
priority: P2
cost: M
---


## What

A bolt or a shaft is seated by a pivot mate, which leaves its spin. The next
pick is a flat on it and a flat beside it, to end the turn. No one mate says
both: `cut_of` (`crates/editor-core/src/pose.rs`) has four cuts, and a pivot
cut by a plane that runs along its axis is none of them. So the second pair
is refused, in the placement editor and by `Doc.finer_mate` (which answers
`None`), and the spin has to be typed. The same holds of an axis mate beside
a flag.

A frame through an axis and a point off it (`PoseDef::Through`) says it only
where each part has such a corner at one height and one distance.

## Done when

- A pivot, and a flat along its axis, make a frame: the pivot held whole, and
  the plane read for the turn alone (DESIGN `[variables.poses]`, "A finer
  pose is built from a coarser one and one more pose"). Or it is decided not
  to, and the refusal says what to do instead.
- The clause's list of today's cuts is brought up to date with it.
