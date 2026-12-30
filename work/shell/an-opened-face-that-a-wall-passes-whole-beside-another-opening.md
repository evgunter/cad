---
id: an-opened-face-that-a-wall-passes-whole-beside-another-opening
kind: issue
title: Under flat, a wall whose moved face passes a narrow opened face whole and meets the opened face beyond it has two readings
status: open
opened: 2026-12-30
priority: P2
cost: M
design: true
---

## What

`crates/geom-brep/README.md` O4 says that a flat end runs on to where the
wall's moved face meets the opened one, and that a wall has no flat end where
it does not reach the opened face. With two opened faces that share an edge,
the wall's moved face can miss the one beside it and meet the next.

A box of 60 x 40 x 30 mm, wall 2, its upright edge between the left wall and
the front chamfered by 1, opened at the chamfer and the front. The left
wall's inner side, 2 in from the left, passes the chamfer (which ends 1 in)
and meets the front.

- **The opened faces are one opening.** The chamfer is all rim, the rest of
  the wall's end lies in the front, and every rim lies in an opened face. The
  body is 72,000 - 15 - 56 x 38 x 26 = 16,657 mm3. As the chamfer shrinks to
  nothing the body goes to the plain box's opened at its front, 16,672.
- **Each opened face is an opening of its own.** The wall does not reach the
  chamfer, so it has no flat end there, and the opening refuses. It refuses
  for every chamfer narrower than the wall, however small, and the box with no
  chamfer opens. In its favour: whoever opened the chamfer gets a chamfer that
  is all rim, and with that one opened face alone the kernel refuses as
  `OpeningFilled`.

Square has one answer under either reading, since the end runs straight in from
the wall's own edge.

## Owed

Ev's reading of the flat sentence for this body. Until then it refuses by name
under flat, and the words offer square.
