---
id: two-pockets-that-touch-a-blocks-walls-refuse-as-the-tools-of-one-subtract
kind: issue
title: One Subtract by two pockets whose corners touch the block's walls refuses naming, though the same two cuts one after the other build
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## Scene

A block x from 0 to 4, y from 0 to 3, z from 0 to 4. Two pockets go into it along
y, both with the diamond outline (2, 0), (4, 2), (2, 4), (0, 2) in z and x, so that
each corner of the outline lies in a wall of the block. One runs from y = 1 up by 2,
the other from y = 0.5 up by 0.5. `f64`, ε 1e-9, through Python, on main at
`979e1c84c`:

| Cut | |
|---|---|
| one `Subtract` with both pockets as its tools | refuses |
| the same, with the pockets overlapping | refuses |
| the same, each pocket round a pin [1.5, 2.5]² | refuses |
| one `Subtract` after the other | builds, valid |
| the two tools united first, then one `Subtract` | builds |
| one pocket and a notch far from it, as two tools in either order | builds |

> name emission found a kernel bug: a copy of a corner held as several meets no
> recorded discard between them. There is no way through

A user has a way round, the two cuts one after the other, but nothing says so.

## Why

Not traced. Each pocket leaves the block pinched along a line where its corner
touches a wall. The refusal is that of `Obstacles::split_corner`
(`crates/editor-core/src/names/borders.rs`), so a corner that the cut holds as
several vertices has no discard on record between them. It takes two tools that
both touch the walls.

It is not `work/refs/a-pinch-carried-through-a-later-fold-step-refuses-naming.md`:
the block has no pinch of its own here, and that row's cure leaves this refusal as
it was. That row held an older witness, the same two pockets as two `Subtract`s,
which builds now.

## Done

When one `Subtract` by both pockets builds and is named, in both orders of the
tools, and the two orders publish one table.
