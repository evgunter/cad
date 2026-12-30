---
id: a-flat-over-slots-with-no-tried-meridian-between-them-refuses
kind: issue
title: A flat milled over two slots of a ball refuses where no meridian that is tried passes between them, and says nothing of why
status: open
opened: 2026-12-29
priority: P2
cost: M
---



## What a user meets

A flat milled over two slots of a ball that end close to one another, or run past
one another. All four ops refuse:

> null face has a side-mixed section loop: its two copies do not read as one
> above and one below, so which one bounds the result is undecided

It names neither the slots nor the cut.

## Measured

`f64`, the default ε, with the meridians of
`a-flat-across-the-mouth-of-a-balls-hole-refuses`. A ball of radius 1, a flat 0.8
from the centre, and two slots, each from radius 0.5 out and all inside the flat's
circle but for their far ends, at 33 degrees to either side.

| First slot ends at, second begins at | Heights | Seam in the flat | Seam 60 degrees off |
|---|---|---|---|
| 13.2 and 15.4 degrees, a turn between them | both 0.04 to 0.1 | builds | builds |
| 16.7 and 18.0, no turn between them | both 0.04 to 0.1 | builds | refuses |
| 16.7 and 16.0, past one another | 0.04 to 0.1, -0.1 to -0.04 | builds | refuses |

**Ordinary parts do not get here**, so P2. Rings of 4, 6, 8, 12, 16, 24 and 36
round holes in the flat build, nested rings and a grid of 16 too.

## The cause

The ball is cut along a meridian that crosses the flat's circle, and any that
meets nothing between the circle's two crossings would do. Fifteen are tried
(`interior_cuts::meridian_turns`). In the second line of the table a free one
exists and is not among them. In the third none exists.

## What would cure it

For the second line, one meridian in the widest free place of the circle, in place
of a list. That needs how far each hole reaches round the axis, which is read
today for no edge but a circle's. For the third, a cut that ends on a hole and
joins it to the outline, as `a-flat-between-two-slots-of-a-ball-refuses` needs.

## Done when

Both lines build, or refuse in words that name the holes in the way.
