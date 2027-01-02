---
id: which-crossing-a-fillet-rounds-where-its-sides-meet-twice
kind: issue
title: Which crossing a fillet rounds where its two sides meet twice
status: closed
closed: 2027-01-02
opened: 2026-12-26
priority: P1
cost: M
pr: 11378
branch: repeat/one-fillet
---


A line meets a circle at two points, and so do two circles. So a fillet
with an arc on a side may have two corners to round, and it rounds one.

`docs/PATHS-DESIGN.md` section 2 says that the point of `Line::along`
"only fixes the line". Built to that rule (PR 11378, `fillet_one`), a
fillet from an arc onto such a line always rounds the second crossing
where both can be rounded. The arc then runs on across the line to meet
it again. The first crossing can be had only by `ends_at` a point between
the two, which puts a vertex there.

Measured by the lane of PR 11378, and in that PR's body:

- 60,000 random arcs into lines where both crossings are ahead and the
  second can be rounded: the second was taken in all, and 41,124 could
  have been rounded at the first as well.
- `docs/GUIDE.md`'s own example of the fillet, the circle of radius 5 from
  (5, 0) and the line y = 3 heading west with radius 0.5, moves from
  (3.742, 3) to (-4.243, 3). So do 12 outlines in `profile`'s tests and
  one in the viewer's.
- Today's `arc_fillet(spec, r).toward(...).at(p)` reads the line's point
  for this: a point between the crossings takes the first, a point past
  both the second.

Among the corners that remain, `crates/profile/README.md` ("Which fillet a
call asks for") takes the fillet that its ladder ranks first.

`work/profile/a-fillet-whose-near-corner-overruns-is-built-at-the-carriers-far-crossing.md`
is about the same choice.

## Decided (Ev, PR 11492, 2026-12-26)

The author writes it: where a side is an arc, the round is
`Radius { r, side }`, and `side` is the way the fillet turns
(`docs/PATHS-DESIGN.md` section 2, "Fillet"). Between two straight sides
it is a length. There is no default, and a pairing without its round is a
missing `impl`.

PR 11378 builds it into `fillet_one`, and this row closes with that PR.
The two *Not yet* marks in `crates/profile/README.md` are about the four
old verbs: they go with
`the-four-fillet-verbs-and-their-arrival-states-retire`.
