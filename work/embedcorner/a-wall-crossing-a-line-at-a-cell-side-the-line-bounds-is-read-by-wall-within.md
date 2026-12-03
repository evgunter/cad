---
id: a-wall-crossing-a-line-at-a-cell-side-the-line-bounds-is-read-by-wall-within
kind: issue
title: wall_within is strict at a side of r only where that side lies inside the cell, so where the cell stops at a corner's line a wall crossing the line's continuation in R is read
status: closed
opened: 2026-12-03
priority: P1
cost: M
pr: 8128
branch: embedcorner/wall-strict
closed: 2026-12-03
---


## Finding

Found by the delta review of PR 8062 (`embedcorner/short-other-edge`,
2026-12-03, `review/short-other-edge-delta.md` on
`embedcorner/review-short-other-edge-delta`, MAJOR-1 and its class).

`wall_within` (`crates/topo/src/injective.rs`) checks that a wall's part
in a rectangle `c` lies within `r`. Its `inside` is strict at a side of
`r` only where that side lies inside `c` (`r0 <= c0 || lo > r0`). Where
`r`'s side is `c`'s own, a wall touching or crossing it there is read.

`present_line_corner` passes `c` = the hull of `R` and the cell, and
`r` = that hull cut at the line on the face's side. When the cell stops
at the line, `r`'s face side is `c`'s own side. A wall that crosses the
line's continuation inside `R`, at `v < ½`, is then read. The face comes
round the crossing, so the line's continuation in `R` holds face points
that are not the line's edge, which the zero claims as shared.

**Witness:** the review's `probe_ruling_corner_reads_…` on
`embedcorner/review-short-other-edge-delta`. The ruling row's crossing
wall reads `Of` in the cell `(0.95, 1.0) × (0.45, 0.55)`, and `Local` in
the row's `(0.95, 1.03)`. This has held since `wall_within` gained the
`r0 <= c0` rule (`2375974a0`), well before PR 8062.

The widened-corner row
(`a_widened_line_corner_reads_a_wall_clear_of_it_and_refuses_a_lone_vertex`)
has a cell short of the ruling, so there `wall_within` can refuse no
wall at all. A crossing wall there is read for the same reason.

`beside_line` reads its wall through `wall_within` too, and its `r` can
share sides with the cell in the same way. It is not traced.

PR 8062 reverted its plane corner to a strict `y > 0` test for this
reason (`present_plane_corner`'s `above`). Its row pins the strictness
in a cell stopping at the line.

## The question

Can a wall that crosses or touches the line exactly at a cell side the
line bounds be read soundly? If not, the coordinate-line corner wants
the plane corner's strict test: every point of the wall in `R` strictly
on the face side, wherever the cell stops. Measure first: the tour walk
did not move when the plane corner went strict (the review's V2), and
the ruling's census rows have not been asked.

## Closed (2026-12-03)

Not soundly: the line corner's zero claims its side on the line in
`R`, the line's continuation past the vertex, as the line's edge, and
a wall touching or crossing the continuation there lets the face come
round it, whether or not that side is the cell's own.
`present_line_corner` now asks every point of a wall beside in the hull
of `R` and the cell strictly on the line's face side (`wall_past`, the
plane corner's test, which now reads through it too). `beside_line`
had the same hole at its zero's side, `S`'s line, where the cell stops
there: a wall on `S` read `Of`. It asks that side strictly too, and
keeps `wall_within`'s relaxed rule at the cell's other sides, where
its `R`, within the cell, claims nothing and a wall runs on through.
The review's probe is a row
(`a_rulings_corner_reads_a_wall_only_strictly_on_its_face_side_wherever_the_cell_stops`),
in a cell across the ruling and one at it, with one-ulp mutants on
each side red.
