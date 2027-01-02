---
id: a-cell-that-holds-a-cones-apex-is-halved-round-it-as-often-as-down-so-a-cut-near-the-apex-costs-double-at-each-halving
kind: issue
title: A cell that holds a cone's apex is halved round the cone as often as down it, so a cut near the apex costs twice as much each time it halves its distance
status: open
opened: 2026-12-29
priority: P2
cost: H
---

## Finding

A 45° cone of height 1 cut parallel to its axis and 1e-4 off it
(`reach_cone_split::a_cut_near_a_whole_cones_axis_splits_it`), the half that holds the
apex. Measured on main at `bfd23e4bd5f` with PR 12193 and with a corner's next edge cut
to the cell (`a-corners-next-edge-is-cut-by-its-span-and-not-by-the-cell`), which it needs
to be embedded at all:

| Half | 1e-9 | 1.37e-12 |
|---|---|---|
| with the apex | 8,407 splits, 37 s | 8,952 splits, 41 s |
| without it | 111 | 301 |

8,379 of the 8,407 are of the wall and the cut, `Departure`, at the vertex where the
hyperbola turns, 1.4e-4 up the ruling from the apex. Neither face is read there while the
wall's cell holds the apex, so the cell has to be 13 halvings shorter than the wall.

`split_axis` cuts a cell that meets the apex by its share of the window (PR 9448), so each
halving down the ruling comes with one round the cone. Every cell round the apex is near
the turn, so there are 2^13 of them. The count doubles each time the cut halves its
distance, and by that the pair budget goes at about 1.3e-5 of the height. Not run.

## A way

PR 9448's closed row
(`embedwalk/a-cone-cell-whose-speed-varies-eightfold-is-halved-by-window-fraction-so-a-long-cell-beside-a-cut-near-the-apex-is-halved-round-the-cone`)
names a candidate that it did not build: the window's share only while one axis's reach is
within some multiple of the other's. The turn has to be narrowed at the apex too, which is
why the share is used, so its five cone rows have to stay green.

## Close when

The half with the apex is embedded at 1e-4 and 1e-5 in hundreds of splits.
