---
id: a-short-side-of-a-mouth-between-two-square-ends-refuses
kind: issue
title: A side of an opening that the square ends on either side use up refuses, where those two ends would meet
status: open
opened: 2026-12-30
priority: P1
---

## What

Beside an opened face, a short side whose wall leans in under it ends on a strip,
and so do the sides next to it. Moved in, each strip's foot is shorter than the
side by what its neighbours take. Where they take all of it, `shell_open` refuses
`NoSquareEnd` with `Short`: "the ends of the walls on either side of it take its
whole length". Flat opens the same body.

`a_short_side_between_two_ends_refuses`
(`crates/sweep/tests/shell_square_ends_near_a_wall.rs`) pins it on a box of 4 with
one upright corner cut by a leaning face: with a wall of 0.2 a side of 0.3 at the
mouth refuses, and one of 0.9 opens. Among 4,730 openings of random trays
4 refuse so, and among 1,540 refusals on random polyhedra 40.

## Owed

The body that the definition gives there. The short side has no foot, its strip is
a triangle, and the strips on either side of it meet below. `lay_reaches`
(`crates/topo/src/shell/square.rs`) lays each strip between its neighbours' feet,
so it has to find which of the feet are left first.
