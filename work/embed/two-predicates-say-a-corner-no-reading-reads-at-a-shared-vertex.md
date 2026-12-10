---
id: two-predicates-say-a-corner-no-reading-reads-at-a-shared-vertex
kind: issue
title: Two predicates say a corner no reading reads at a shared vertex: the posed path's unread_corner and beside_curve's
status: closed
opened: 2026-12-01
priority: P1
cost: M
branch: embed/one-unread-corner
closed: 2026-12-06
pr: 8404
---


## Finding

From `embed/stuck-typing` (PR 7974, 2026-12-01), disclosed in its sweep
as not searched and filed at the reviewer's finding.

Two functions in `crates/topo/src/injective.rs` decide the same
question, "a corner no reading reads, at a vertex the pair shares", by
different tests:

- `beside_curve` (the stored chart and the plane): per vertex of the
  cell on the shared cell, the walls ending at it, at least one curved,
  with no reading from `corner_of` + `reading` and none from
  `vertex_corner`, each asked with the near cells AT that vertex (since
  PR 7974);
- `unread_corner` (a sphere face's poses, `poses_of`): only where
  exactly ONE shared vertex is in the cell's reach, two or more edges
  of the face meet at it, and in the stored chart and in every pose one
  of them is no coordinate line.

They can disagree on one cell (true of the code; measured on no cell of
the embedding suite's `self_intersection_proves_injectivity` or the
tour walk, 2026-12-05, below): the posed predicate declines to type a
corner where two shared vertices are in reach (its own doc: "a split
parts two such vertices"), which was the right caution before a stuck
part named its vertex and is now a second rule for the same fact.
Both read corners through `corner_read` (the posed one adds coordinate
lines, and asks every pose in reach as well as the stored chart).
`present` combines the two answers (`Stuck::meet`).

## What it costs

Not measured. A corner the posed predicate calls unread that a corner
reading reads would be a face typed stuck where it is not (a refusal a
split would decide); the reverse costs a walk. No wrong `Embedded`.

## What is needed

One predicate, or the posed one stated as `beside_curve`'s asked in
the pose's chart; and the "one shared vertex in reach" guard re-read
now that the locus is per vertex.

**Banded P1** (the review of PR 7974, 2026-12-01): two implementations
of one underlying logic, which is `work/README.md`'s own example of the
band.

## Measured and landed (2026-12-05/06, `embed/one-unread-corner`)

**Measured on main** (`1d0c60299a`), with a scratch probe in `present`
and `first_order`, ε 1e-9, on `self_intersection_proves_injectivity`
whole (146 rows, slow set included) and the tour walk (85 bodies):

- Cells where both were asked (a sphere face at first order whose
  stored chart reached `beside_curve`'s corner test, and whose poses
  were built): 14,941 in the sweep, 0 in the tour. They agree on every
  one, and neither calls a corner unread on any of them: 0
  disagreements either way. `unread_corner` fired on no cell of any
  kind, with its guard or without it, in either population. No verdict
  could move by taking the other's answer.
- `beside_curve` calls a corner unread on cones (8,526 first-order
  cells), cylinders (23,041), tori (304) and planes (1,239), where no
  pose exists; on a sphere only in the one-shared-vertex arm's unposed
  re-presentation, whose `Structural` is not read.
- The guard declined 8,030 sphere first-order cells with two or more
  shared vertices in reach; none had a corner unread in every chart.
- On `posed_rows`' spherical triangle, a cell holding `E1` and `T` with
  the pair touching at those two vertices alone: `beside_curve` said
  unread at `E1` and `T`, the guard declined, and the cell read `Local`.
  By the charts: no chart reads `T`, the pose about `x` reads `E1`. So
  `Structural` at `T` alone is right; the guard cost a split.

**The premise the fix needed, measured false**: "a smaller cell's poses
are a subset of its parent's". A cell's reach is not monotone under a
split (`a-cells-reach-is-not-monotone-under-a-split`), so asking only
the poses in the cell's reach did not make `Structural` at a vertex
true by construction.

**Landed**: one predicate, `unread_corners` (beside `corner_read`),
`beside_curve`'s per-vertex loop lifted: the vertices of the cell on the
shared cell (a shared vertex or an end of a shared edge) where two or
more walls meet, one curved, and no chart of the given set reads the
corner. `beside_curve` asks it of its own chart; `poses_of` asks it of
the stored chart and every pose of the face, in reach or not, so the
answer is a fact of the face and the vertex. The guard is gone.
`present`'s meet is unchanged. Rows:
`posed_rows::a_corner_no_chart_of_the_face_reads_is_structural_at_its_own_vertex`,
`posed_rows::the_corner_at_t_is_stuck_down_a_halving_and_in_halves_reaching_t_anew`.

**Before and after** (sweep file whole at ε 1e-9, 1e-6 and 1e-12, tour
walk at 1e-9): no verdict, refusal or receipt moves on any row or body.
First-order `Structural` typings by surface kind are identical (1e-9:
cone 20,337 edge + 8,526 vertex, cylinder 23,347, plane 2,698 + 1,239,
spindle 416, torus 8 edge; sphere 0), and so are the splits (1e-9:
1,052,346; 1e-6: 1,086,077; 1e-12: 938,153, on main's 139 of 146 there).

**The review's fix pass (2026-12-06).** The review found a pose credited
with reading a corner at its own pole, where `posed_cell` places no
cell: the "pie" (a cap `x ≥ 0.6` between two great circles through the
`x` axis, the apex `(1, 0, 0)` the cap circle's pose's pole). Asking
every pose of the face had spread main's flaw (main `Local` where the
cell reached the cap circle, `Structural` below) to every cell holding
the apex. A pose now reads nothing at its own pole, and the
apex is stuck at every width of the ladder, the cells reaching the cap
circle included: main's older flaw is fixed with it. Rows:
`posed_rows::a_pies_apex_at_a_poses_pole_is_stuck_in_every_cell_holding_it`,
`posed_rows::a_pie_with_perpendicular_walls_is_read_at_its_apex` (the
control). After it, on the review's eleven convex fixtures (38,424 cells
holding their vertex, 8 shared configurations each), asking every pose
and asking the poses in reach differ on no cell, nor does asking the
poses without the stored chart. The same class in the stored chart, at
its own pole or a cone's apex, is filed:
`a-stored-chart-is-credited-with-a-corner-reading-at-its-own-pole-or-apex`.

**The delta review (2026-12-06).** The first pole rule read the vertex's
own point (`frame.azimuth(p)`), a second spelling beside `posed_cell`'s
box test: with the pie's walls turned 1e-15 to 1e-9 off the cap's axis
(a computed apex), the point was decided off the axis and the pose
credited again, `Local` at every width, where main is `Structural`. The
rule is now read off the walls (`at_its_pole`): two walls at the vertex
that the pose holds as meridians of two great circles meet at its pole
alone, by the same decision its lines carry, and the vertex's point is
not read. Row:
`posed_rows::a_pies_apex_a_rounding_off_a_poses_pole_is_stuck_in_every_cell`
(turns 0, 1e-15, 1e-13, 1e-11, 1e-9, 1e-6, stuck at every width). After
it, every pose and the poses in reach differ on 0 of the review's 100
ladder asks on ten pies, and on 0 of 38,424 fixture cells.
