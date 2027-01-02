---
id: a-draft-that-dips-a-little-into-a-curved-piece-is-said-undecided
kind: issue
title: A draft that leans a little way into a curved face of another piece says the pair undecided, where it overlaps
status: open
opened: 2026-12-26
priority: P3
cost: M
---

## Finding

What a draft adds is read exactly against another piece's flat faces, and
against a curved face by looking for a place in both
(`crates/topo/src/draft/added.rs`, `Pair::read`). A cell that a curved face
may be in is halved nine times over (`HALVINGS`) and the places are the cells'
middles, so a dip that is small beside the cell is missed, and the pair is
said undecided. It is never said clear.

A block `[0, 4] x [0, 3] x [0, 2]` whose wall at `x = 4` leans out by `z/2`,
beside a ball of radius 0.3 at `y = 1.5`: 0.1 deep in the added material it is
said, and 0.01 deep it is undecided
(`crates/sweep/tests/draft_beside.rs`,
`a_ball_that_dips_into_the_wedge_does_not_go_unsaid`).

## Owed

The deepest place of a curved face in a cell, or a place near it, so that a
dip past the band is found. Every cell of the added material is convex, so the
nearest place of it to a ball's centre or to a cylinder's axis would do for
those two.
