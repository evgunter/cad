---
id: a-spline-pair-turned-off-the-axes-runs-out-of-search-cells
kind: issue
title: Two spline walls turned off the axes run out of section cells where the same pair square to them reads
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P0
cost: M
refs: [two-crossing-lofts-refuse-every-boolean]
---

A pair of spline walls whose section reads in a second or two square to the
world's axes refuses once both walls are turned together by an ordinary
angle: `SectionError::Spent`, `section_search_cells`, 200 000 cells
(`crates/geom-brep/src/ssi.rs`, `SEARCH_CELLS`). The refusal is typed and
nothing wrong is built. But a lofted body is seldom square to the axes once
it is placed in an assembly, so a boolean of two crossing lofts that builds
where it was drawn refuses where it is used. That is why the row is P0.

## Measured

At 1e-9, both operand orders alike, on poses written for PR 10960's review
(a bulged wall 2 m tall against flat, bent, dipped and uneven sheets, folds,
twisted and closed walls, and pairs of degree 1 to 5). Each pose is read as
drawn, turned 45° about `y`, and turned 0.7 rad about `(0.3, −0.5, 0.81)`:

| placed | poses | carried | out of cells |
|---|---|---|---|
| as drawn | 93 | 76 | 7 |
| 45° about `y` | 93 | 73 | 8 |
| 0.7 rad, no axis kept | 93 | 47 | 37 |

The rest refuse for reasons that are not this row's (a graze, a loop smaller
than the search's floor, two arcs that do not part).

The plainest one: the wall `y = 1.15 − 0.15·(z − 1)²` against a level sheet,
two straight arcs 0.18 m apart. It carries as drawn in 0.5 s and turned 45°
about `y` in 0.9 s, and is out of cells after 11 s under the third turn.

The same poses run out on the PR's first head, before its cells were
changed, and the search is not the PR's: `Section::all` reads the pair so
on main.

## Where to look

*By reading, not traced.* The search excludes a cell of the two charts where
the walls' boxes stand apart, and those boxes have the world's axes. Turned
off them, the box about a flat piece of wall is as thick as the piece is
wide, so two walls that are clear of one another by a little are parted only
in cells of that size. A pair read in a frame of its own (its mean normal,
or the first wall's chart directions), as it is already read about a point
of its own, would not turn on how the bodies are placed. Nor would an
exclusion that reads the walls' difference along their common normal.

## Closed (2026-12-26)

Two spline walls are held apart along each wall's own normal and tangent, the
first wall's and then the second's, at 4 stations a side of its chart, and
the world's axes are not read (`crates/geom-brep/src/ssi/own_frames.rs`).
The search's cells, the walk of the pair's faces and a carried arc's cells
all ask that one reader. The same table at 1e-9, `Section::all`:

| placed | poses | read | out of cells |
|---|---|---|---|
| as drawn | 93 | 80 | 5 |
| 45° about `y` | 93 | 78 | 5 |
| 0.7 rad, no axis kept | 93 | 78 | 5 |

The five are the same poses in every placement, and no pose read before is
lost. One frame for the pair, on the first wall's normal and tangent at its
middle, left 7, 7 and 6 out of cells, not the same poses. What still turns
on the placement is the arc's certificate:
`a-low-angle-pairs-arc-certifies-as-drawn-and-escalates-once-turned`.
