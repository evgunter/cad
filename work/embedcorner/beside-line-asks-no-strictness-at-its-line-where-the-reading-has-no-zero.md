---
id: beside-line-asks-no-strictness-at-its-line-where-the-reading-has-no-zero
kind: issue
title: beside_line asks its wall strictly off S's line only where S's reading zeroes that side, so with no zero a wall on S in a cell stopping at S is read
status: open
opened: 2026-12-03
priority: P3
cost: M
---



## Finding

Found by `embedcorner/wall-strict` (PR 8128), untraced at a body.

`beside_line` (`crates/topo/src/injective.rs`) reads a cell holding a
straight wall `S` and a curved one `W` by `S`'s reading alone, `R`, and
asks `W` within `R` through `wall_within`, which reads a wall on a side
of `R` that is the cell's own. PR 8128 adds a strict test at `S`'s line
(`wall_past`) where `R`'s zero names that side (`Zero::leaving`):
there, with no vertex in reach, a wall on the side would meet `S` off
any vertex. Where `S`'s reading has no zero on its line (`S` not
shared with the pair's partner, so `Zero::None`), the strict test is
not asked, and a wall lying on `S`, in a cell stopping at `S`, is read.

That reading makes no claim on `S`'s line, so no presentation claim is
false there. What is unread is the face's boundary meeting itself at
`S` off a vertex. The cell across `S` refuses it (`wall_within` is
strict at a side inside the cell), but where the cells stop at `S`,
as at the face's extent, no cell may.

## The question

Is a wall meeting a straight edge of its own face off any vertex
refused elsewhere (an edge-pair check, the cell across)? If not,
`beside_line` wants `S`'s side of `R` asked strictly whatever the zero,
which needs that side found from `S`'s own clip rather than the zero.
Witness to build: `a_ruling_with_a_wall_beside_it_is_read_only_where_the_wall_is_on_its_face_side`'s
`w = 1` in the cell `(0.95, 1.0) × (0.7, 0.8)`, with the ruling not in
`near_edges`.
