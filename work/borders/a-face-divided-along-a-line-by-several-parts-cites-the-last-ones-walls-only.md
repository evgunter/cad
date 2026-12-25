---
id: a-face-divided-along-a-line-by-several-parts-cites-the-last-ones-walls-only
kind: issue
title: A flat face divided along a line by several tools cites only the walls of the tool cut last, so its names turn on tool order, silently
status: open
opened: 2026-12-25
priority: P1
cost: M
refs: [a-piece-that-arrives-after-the-region-beside-it-was-lost-misses-its-wall]
---


Found by the review of PR 10872. Main has the same fault.

## What is wrong

One `Subtract` with a list of two tools. Boxes are `[x] × [y] × [z]`:

- `p` = `[0,8] × [0,6] × [0,2]`;
- `a`, a triangle in `(x, z)` with corners `(3,2) (1,-1) (5,-1)`, over `y` in `[-1,3]`;
- `b`, a triangle in `(x, z)` with corners `(3,2) (1.5,-1) (4.5,-1)`, over `y` in `[3,7]`.

Each tool is a keel that cuts a groove from below and reaches `p`'s top at `z = 2`
along the line `x = 3` only. Between them the two lines cross the whole top and
leave it in two pieces. By hand each piece cites one slant of `a`, which it meets
for `y` in `[0,3]`, and one of `b`, which it meets for `y` in `[3,6]`: the two
lines share the point `(3,3)`, so they are one divider.

With the tools `[a, b]` each piece cites `b`'s slant alone. With `[b, a]` each
cites `a`'s alone. Both build, with no error, so a selection on a piece misses
after the tools are reordered.

**A second fault in the same shape, not traced.** `a`'s end wall `y = 3` is left in
two slivers, one each side of `b`, and each should cite `b`'s slant on its side and
`p`'s bottom. With `[a, b]` both do. With `[b, a]` the one over `x` in `[1.67,3]`
cites the bottom alone. The body is its own mirror image, so what tells the two
slivers apart is a choice that the kernel made, and the line below is likely not
the cause.

With equal slopes the shape refuses in both orders, here and on main ("a copy of
a corner held as several meets no recorded discard between them").

## Why

The first keel leaves a slit in the top and no second piece. `name_parted`
(`crates/topo/src/boolean/ops.rs`) writes a discard only for a parting that
divided its face (`Parted::divided`), and `lines_lost` keeps a line only for
those, so the slit is recorded nowhere. The second keel's parting completes the
division and is the one line the names can read.

## What to build

The step records every parting as a lost line, whether or not it divided the
face, and `Obstacles::plane_walls` (`crates/editor-core/src/names/borders.rs`)
links the lines as it links any two lost regions on a plane. Two lines end to end,
or one over part of the other, are read by `topo::region_meeting` since PR 10872,
and this needs that reading.

A slit borders one face on both sides until a later step divides it, so its
stretch has to be read against the finished pieces and not against the face that
the step saw.
