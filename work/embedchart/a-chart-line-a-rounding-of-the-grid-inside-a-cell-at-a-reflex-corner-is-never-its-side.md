---
id: a-chart-line-a-rounding-of-the-grid-inside-a-cell-at-a-reflex-corner-is-never-its-side
kind: issue
title: A chart line through a reflex corner that lies a rounding of the window's grid inside the cell is never its side: the cell is cut, its edges stop at the vertex, and it refuses at every depth
status: closed
opened: 2026-12-05
priority: P1
cost: M
closed: 2026-12-05
pr: 8309
branch: embedchart/grid-on-line
---


## Finding

From `embedchart/reflex-present` (PR 8275), 2026-12-05. That unit
presents a cell whose own side holds a reflex corner's vertex: the clip
on the side is open (`Clip::open`), cutting nothing, and its edges need
not cover it. Its review made the side's reading **one-sided**
(`on_cell_side`, read by `within_touch`): a line is the cell's side
only where it lies at the side, or outside the cell past it by no more
than `few_ulps`. A line inside the cell by any amount cuts, and is asked
to cover.

**Traced** (`TMP_TR3` on `embedchart/reflex-present-measure`, the
census door on the bar on the donut's meridian plane,
`germ_plane_torus_chord::a_bar_on_the_donuts_meridian_plane_builds_its_true_body`).
The torus's meridian, the reflex corner's line, is stored at `u = 0`.
The window's grid starts at `u = −3.4878684980086323e-16`, so on face
`4v1` (and `10v3`) every cell along that side has the line
`3.49e-16` inside it, and on face `5v3` (and `11v5`) `1.16e-16` inside.
`few_ulps` at 0 is `1.78e-15`. Splitting never moves the grid's first
line, so the cell is cut at every depth, its edges stop at the vertex,
and it is `Local` at every depth: main's refusal.

**Census door** (validate, refused / asked, dev opt-level 1):

| witness | main | two-sided touch (PR 8275 at `4cb19f2d4`) | one-sided (final) |
|---|---|---|---|
| bar on the meridian plane | 9/20 | 0/20 | 9/20 |
| box edge | 27/60 | 6/60 | 18/60 |
| coaxial seam | 3/9 | 0/9 | 0/9 |
| one-face torus, vertex on the box face | 9/20 | 0/20 | 0/20 |

The coaxial seam survives only because its window's grid lands exactly
on `π/4`. PR 8275's body rows pin the bar's `T ∪ P` and `T − P` at
`f64` refusing in all five poses, and the vertex-on-the-face's mirrored
`T ∪ P` and `T − P` (pinned under this cause, untraced).

**Candidates, not weighed:**
- (b) a stated two-sided touch: a line inside the cell by no more than
  `few_ulps`, its edges not covering, is the cell's open side, and the
  rectangle moves in to it. That drops the strip between the cell's side
  and the line along the uncovered part, face interior past the vertex
  and possibly far from any edge, so it would be an eighth concession
  of its own, not the touch's (both PR 8275 reviewers showed the strip,
  `review_a_a_line_a_few_ulps_inside_is_open_and_cuts_face`,
  `review_b_a_clip_a_few_ulps_inside_the_cell_is_open`).
- (c) the window's grid snapped to the face's stored chart lines, so a
  line on a cell's side is exactly on it, and the one-sided reading
  holds with no concession.

**Reproducer:** `sweep::all a_reflex_corner_on_a_cells_side::the_bar_on_the_meridian_plane_at_f64`.

## Weighed (grid-on-line design pair, 2026-12-05)

Neither (b) nor (c) as filed. The cause is the window's slack on a
whole-turn hull, and the cell is the L shape. This row is taken by the
unit on `a-cell-with-a-reflex-vertex-strictly-inside-is-cut-at-the-vertexs-line`
(W, a whole-turn window with no slack anchored in the widest gap; K,
the walk's corner cut), which closes it when it lands.

## Closed by `embedchart/grid-on-line` (2026-12-05)

W gives a whole-turn channel no slack and starts it in the widest gap
between the face's lines, so no line sits a rounding inside the cells
along the window's end; K cuts the cell holding the corner at its line.
The bar's `f64` rows go 10/20 → 2/20 (the mirrored pose's own row) and
its census door 12/26 → 0/26; the reproducer is re-pinned embedded.
