---
id: a-reflex-corners-open-wedge-crossed-by-a-plane-is-parted-by-nothing
kind: issue
title: A plane that crosses the wedge a reflex corner leaves open is parted from it by nothing, so a sound cut is refused
status: open
opened: 2026-12-29
priority: P1
---

## Finding

`sweep`'s `a_boolean_where_a_face_touches_itself::a_crossing_along_an_edge_is_its_own_vertexs`,
"a slanted prism along an edge": the cut `a − b` is refused at ε 1e-9.
Its finding is `EmbeddingUncertified`, `Departure`, `spent: 40`, faces 10v3
and 20v9 at vertex 41v1. Main builds it with its closed-form volume, and the
geometry below is a sound corner, so the refusal is of a good body.

Read off the body at 41v1, which stands at (1, 1.25, 0.75). Both faces are
planes, 65.9° apart.

| Face | Normal | Its two edges leave along | Its corner |
|---|---|---|---|
| 10v3 | (−0.408, 0.816, −0.408) | (−0.894, −0.447, 0) and (0.707, 0, −0.707) | 129.2° |
| 20v9 | (−1, 0, 0) | (0, −0.894, −0.447) and (0, 0, −1) | 296.6°, the reflex one |

The two planes' common line leaves the vertex along (0, −0.447, −0.894). That
is inside 10v3's corner, and inside the 63.4° that 20v9 leaves open: 37° and 27°
from its two edges. So 10v3 passes through the face's plane, in the wedge where
the face is not. The two meet at the vertex alone.

20v9 also touches itself there: its own edge 41v5, from (1, 1.5, 0.75) to
(1, 1.1875, 0.75), runs through the vertex, and the touch is on record.

Cut at the vertex, 10v3 is presented in two pieces and 20v9 in four. Seven of
the eight pairs of pieces have a plane between them, and the eighth has none.
Which pieces those are was not read.

## Main refuses it too

Main's own question at `a0396423040` stops earlier on the whole body, at the
touch, since it reads no record. Asked of 10v3 and 20v9 alone, it refuses them
by `Sliver` (`SelfGap`): edge 41v5 runs through the vertex, and it has no
record to know that by. Main's finish does not ask, so main builds the body.

It is no small lean, so it is not the reading of a reflex corner that is a
quadrant (PR 12061's lane says so).

## What to do

Find the eighth pair, and cut the reflex corner where a plane parts each piece
of it from 10v3's: the open wedge is under a straight angle, so the complement of
a cone about it is held by pieces that each have one.
