---
id: two-lofts-that-share-a-side-with-a-slot-in-it-do-not-unite
kind: issue
title: Two lofts that share part of a wall's side refuse to unite where a slot parts that side on either
status: open
opened: 2026-12-29
priority: P1
cost: M
---


## What

A loft stands on the wall of another along part of its side, and unites with it
(`crates/sweep/tests/walls_that_share_a_side.rs`). Where a slot parts that side
on either body, the union refuses, in both orders. Measured on PR 11582 at
1e-9, 1e-6 and 1.37e-12, the same at each where it was asked:

| lower | upper | answers |
|---|---|---|
| the plinth | a boss, `y` −0.8 to 0.7, a slot −0.2 to 0.3 through it | `SplineCrossingUnsettled`, `Floor` |
| the plinth | the slid loft, the same slot | the same |
| the plinth, a slot −0.1 to 0.2 | the slid loft | the same |
| the plinth, that slot | a boss, `y` −0.5 to 0.6 | the same |
| the plinth, that slot | the slid loft, that slot | `CurvedPairUnsupported` at `InteriorLoopGuard` |

The plinth is squares of half-width 1, 1.3 and 1 at `z` 0, 0.5 and 1; the slid
loft squares of 1, 1.2 and 1 at `z` 1, 1.5 and 2, moved 0.4 along `y`. A boss
is `x` 0 to 1 (1.2 at mid height) at the same heights. A slot is a brick from
`x` 0.5, or 0, out through the wall `x = 1`, over the body's whole height.

## Two causes

- **An edge that runs along the side past the slot.** It lies in the wall's
  chart, partly in its face and partly in the gap, and the edge's reading
  against the face reaches its floor on it (`Floor`). Not traced further.
- **The stretch of the side across the slot is an edge of neither body.** The
  two walls still share it, each reaching past its own faces, and what is
  handed to the walls' reading is what the faces' edges show
  (`boolean::spline_known`). So the reading meets a section along the side
  there that nobody told it of. *By reading, not traced.*

**So no whole operation is known to need two face pairs' shared rows at once**:
that the table gathers them is held by the unit rows of `spline_known` alone.
The row that cures the second cause should bring the whole operation too.
