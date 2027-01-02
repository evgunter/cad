---
id: a-loft-whose-height-is-a-box-reads-a-volume-thirty-times-as-wide-as-the-boxs-own
kind: issue
title: A loft whose height is a box reads a volume thirty times as wide as the box's own
status: open
opened: 2027-01-02
priority: P2
cost: M
---


The volume of a loft from `z = 0` to `z = [1 − d, 1 + d]` at `Interval`, over what
the height's box alone moves it by. At ε 1e-6, asked for ε itself, on main
`fa9f9d3302`, with `d` 2e-7 (1e-8 and 1e-7 read within a sixth of it; a wider box mostly
refuses at the loft's turn):

| sections | radii | as it reads | the trim's charge left out |
|---|---|---|---|
| a circle in two arcs | 1, 1 | 30 | 24 |
| | 1, 0.6 | 42 | 34 |
| a circle in three arcs | 1, 1 | 33 | 25 |
| | 1, 0.6 | 39 | 30 |
| a square, flat walls | 1, 1 | 37 | 21 |
| | 1, 0.6 | 33 | 14 |

Each as it reads stops at `Floor`. The bracket holds the members; it is wide, not
wrong.

**The strips of PR 11816 are not the cause.** With them switched off every digit
is the same. Weights that are computed are brackets, which are not shown to stand
still along `v` (`PatchNet::weights_constant_along_v`), so these walls never reach
a strip, and the square's walls are polynomial. The review of PR 11961 met a round
loft of this kind at 3.0 to 4.9 times the box's own and put it down to the strips.
Its body is not in its branch, so the two figures are not reconciled.

**Two causes, by the table.** The charge for how far the trim stands off its
rectangle (`boundary_defect` in `nurbs_patch` and `read_patch`,
`crates/geom-brep/src/props/quad/`) reads 1.1e-6 to 1.4e-6 m at `d` 2e-7, three
times the box's width or more: an edge and its wall wear the same height, and each
is read over the whole box. The rest is in the nets' products. Read, not traced:
each control point's box is taken as free of the others', so a slope along a level
row, zero for every member, is as wide as the box.

## Done when

A loft over a box of heights reads its volume within a few times what the box
moves it by, or this row says what part of that an enclosure cannot give.
