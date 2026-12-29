---
id: a-cone-cut-near-its-axis-spends-its-pairs-beside-the-hyperbolas-turn
kind: issue
title: A cone cut parallel to its axis and near it spends the pair budget beside the hyperbola's turn, where neither face's cell is read at any size
status: open
opened: 2026-12-28
priority: P1
cost: H
---

## Finding

`a_cut_near_a_whole_cones_axis_splits_it`
(`crates/sweep/tests/reach_cone_split.rs`) cuts a 45° cone of height 1 parallel to
its axis, `d` off it. Its halves were asked for their embedding at 1e-9, on a scratch
merge of main at `ac81a5ccb3`, the section ellipse's closed form and PRs 10686 and
12045:

| `d` | Above | Below |
|---|---|---|
| 3e-2 | `Embedded`, 4,866 splits | `Embedded`, 3,408 |
| 1e-2 | 65,536 pairs, 105 s | 65,536 pairs, 109 s |
| 1e-4 | 65,536 pairs, 104 s | 65,536 pairs, 220 s |

The at-rest gate's merge of main (`embedgate/merge-main-6`) refuses the half above
at 1e-2 alike. Main alone has not been asked.

**Where they go.** At `d = 1e-2`, 35,311 of the 36,300 pairs printed are of the
cone's wall and the cut along one of the two arcs that the hyperbola is stored as,
within 1e-3 of its turn, `d` off the axis and 1.4e-2 up the slant from the apex. In
each both faces' cells are not presented (`Unpresented::Local`), at cells down to
8e-6 across. Pairs along the other arc, its mirror image, are presented and parted.
Why one arc's cells are read and the other's are not was not traced.

It is not `an-open-conics-image-has-no-closed-form-so-no-carrier-signs-a-side-along-it`:
there one face is presented, and here neither is.

## Asked again on main (2026-12-29)

On main at `8e8afd57a5` with PRs 12098 and 10686, at 1e-9. **No half spends the budget
now**, and none at 1e-2 or 1e-4 is embedded:

| `d` | Above | Below |
|---|---|---|
| 3e-2 | `Embedded`, 153 splits (4,866 before) | `Embedded`, 175 (3,408) |
| 1e-2 | `Departure`, depth 40 spent, 493 | the same, 704 |
| 1e-4 | the same, 490 | the same, 31,414 |

It refuses at the vertex where the hyperbola turns and its two arcs meet, between the
wall and the cut, each face unread in every cell that holds it.

**Why, traced at 1e-2.** The hyperbola's two arcs are read as one run through that
vertex, over the azimuth. The arc that the run goes on along starts there, and its speed
is a hundred times larger at the vertex than at the rim. So the first of its 64 equal
pieces reaches 0.019 across the turn, where the turn is 0.01 off the axis. Over so long a
piece the azimuth's rate is enclosed between -7.8 and 1.2, so it isn't shown to go one
way, in any cell. The other arc runs into the vertex slowly, and its last piece is fine.
At 3e-2 the piece is short beside the turn, and the vertex is read.

It is `embedchart/a-corners-next-edge-is-cut-by-its-span-and-not-by-the-cell`: the finer
cut that PR 12036 gave the curve read is not made of the next edge. That row knew no
body, and this is one.

## Close when

Both halves are embedded at 1e-2 and 1e-4 within the walk's budget.
