---
id: two-balls-refuse-across-their-circle-where-ones-seam-ends-on-it
kind: issue
title: Two ball faces refuse Departure across the circle they share, where one ball's seam ends at the circle's vertex
status: open
opened: 2026-12-29
priority: P1
cost: M
refs: [the-at-rest-gate-certifies-embedding, a-reflex-visit-with-a-curve-is-read-at-no-depth]
---

## Finding

A unit ball's face and a small ball's face that share an arc of the circle
they cross in are refused at that arc, `Uncertified`, `Departure`, `spent`
40. Main's own question says so on main `549f255621d` (PR 10438 in it), at
f64, ε 1e-9, of three bodies of one `sweep::all` test,
`a_crossings_path_cut_in_is_made_only_where_its_closing_is_total::a_trimmed_ball_crossing_the_cut_face_is_read_by_its_radical_plane`,
which passes, main's finish not asking. The gate's merge
(`a0016677372`) refuses the first of them too. The other 20 questions of the
test are embedded.

| body | the pair (unit ball / small ball) | shared edge | splits |
|---|---|---|---|
| 9 faces | `5v1` / `11v1` | `16v1` | 687 |
| 9 faces | `9v3` / `7v1` | `26v1` | 687 |
| 4 faces | `5v1` / `7v3` | `16v1` | 434 |

## The body

The unit ball about the origin, against a tool of two pieces: a box above
`z = 0.6`, and the upper half, `z ≥ 0`, of a ball of radius 0.3 about
`(0.9, 0, 0)`. The two balls cross in the circle `x = 0.955556` of radius 0.294811; its half above `z = 0` is the shared
edge, from `(0.955556, -0.294811, 0)` to `(0.955556, 0.294811, 0)`. In the
4-face body it is two arcs, and the shared edge named is one of them.

## The corner

At each end of the shared arc, in the first body `12v1` and `11v1`:

- **The unit ball's face turns 270°.** It passes the vertex twice, because its
  seam ends there: its edge along `z = 0` (`9v5`) runs straight on into the
  seam (`5v1`, `1v1`), 180°, and from the seam it turns 90° onto the shared
  arc.
- **The small ball's face turns 90°**, the shared arc against its own circle at
  `z = 0` (`23v1`).

The angles are worked out from the edges' tangents and the faces' normals in
the bodies written out on main `c8dd1fbfa51`, where the same three pairs are
refused. The landing census's trace of 24 December, on the gate's tip
`be8ea023f5`, had one ball's cell beside the arc unread down to 2e-5
(`present_posed`, `present_chart_in`); it was not taken again.

**Not traced:** which end the walk is stuck at, and whether the 270° is what
stops it. `a-reflex-visit-with-a-curve-is-read-at-no-depth` is near, but is of
a vertex shared alone; here the faces share an edge.

## What to do

Trace the 4-face body: which ball's cell is unread, and at which vertex. If it
is the unit ball's 270° corner, it needs a reading of a face that passes a
vertex twice, once straight on, beside a shared edge.
