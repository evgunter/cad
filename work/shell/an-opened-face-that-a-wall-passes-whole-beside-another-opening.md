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

The end square to the wall has one answer under either reading, since the end runs straight in from
the wall's own edge.

## Owed

Ev's reading of the flat sentence for this body. Until then it refuses while
the walls are moved in: "a wall this thick leaves the flat face, 0.0014142136 m
across, no width: the walls on either side of it meet across it. Recourse: use a
thinner wall" (`MovedEdgesMeet`, naming the chamfer). That is so of the hollow's
face behind the chamfer, and does not say that the front is open beside it. Once
the end square to the wall is built, the words can offer it. The row is
`a_chamfer_opens_with_the_front_where_it_is_wider_than_the_wall`
(`crates/sweep/tests/shell_openings_that_meet.rs`).

A chamfer wider than the wall opens beside the front, and one of any width opens
with both the front and the left. At 3 mm the first is 16,550 mm3, which is
71,865 less 26 x 2,127.5, and at 1 mm the second is 14,694. Over the random
openings of `shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue`, a face
that the walls use up is what refuses 21 of 360 convex ones and 40 of 5,912 on
outlines with a re-entrant corner. How many of those are of this kind, and how
many are a kept face used up, was not counted.
