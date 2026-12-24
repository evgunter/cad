---
id: a-line-carriers-parameter-and-its-projection-coordinate-part-on-the-rounded-axis
kind: issue
title: A line carrier's parameter and its projection coordinate part on the rounded axis: the census reads an edge's far end in two families
status: open
opened: 2026-12-19
priority: P3
cost: M
parent: site-rounding-charges-owed-a-re-posing
---


Found by PR 9599 (U9, span projection), in its second fix pass, while pinning the end
sites the delta read named (`oneround/review-span-projection-5d6cc33c` @ d5b186222a,
`review/PR-9599/delta-report.md`, D3).

## Two families of one coordinate

The census reads where a point lies along a line edge in two ways.

- **Projection family:** `t(p) = (p − p0)·û`, the coordinate ruling (b) makes every
  span end read. These sites read the far end as `t(p1)` (`EdgeGeo::far`,
  `census.rs:378`): the span ends (`Span::far`), the collinear overlap and `a`'s side of its
  bounds (`bound_vertices`, `census.rs:6302`), and the overlap midpoint's clip.
- **Carrier family:** a `CarrierSpan` on the line carrier `Curve3::line(p0, û)`. These sites
  read the far end as the edge's arc length `len` (`Span::arc`, `EdgeGeo::len`):
  `on_edge_interior_reading` (`census.rs:3581`), the boundary meetings' segment
  (`census.rs:5086`), the cell distance (`census.rs:1584`), `Span::extent`, the two end-cut
  lists that `order_cuts` compares against the carrier's parameters (`census.rs:4628`,
  `4816`), and `b`'s side of an overlap bound, read through `Line::param`.
- `edge_vertex_at` takes its far end from its caller's family (`cut_vertex`, `census.rs:4016`, passes
  `len`; `bound_vertices` passes `t(a1)` on `a`'s side and `len` on `b`'s), so neither family is
  read against the other's end.

On the rounded axis, `|û| = 1 + δ` with δ about a `u`, so the two families part. `t(p1)` is
`len·(1 + δ)`, which is up to three ulps of the length off `len`. The carrier evaluates a
parameter at `p0 + û·s`.

**On the admission floor of PR 9580 no verdict sees it.** The least `ε` is `1.37·10⁻¹²` m
there, and over 1.6 million edges drawn in the session box, 100 m to 3.4 km long,
`|len − t(p1)|` reached `1.364·10⁻¹²` at most: three ulps past 2048 m. With `t(p1)` for
`len` at the carrier spans, the probe below escalates none of 300 pairs at the least `ε`, at
400–850 m, 850–1360 m and 1300–2080 m. What is left is two numbers for one end.

On the floor before it (least `ε` `1.97·10⁻¹³` m) the parting passed `ε` from about half a
kilometre, so a reading that mixed the families escalated where neither alone would. The
counts below are that floor's.

## The probe

A turned square prism of side 1.6–2.3 km, placed where it fits in the session box, with a line
edge in its top face ending on the corner's stored point. The edge has no point keys, as
another body's edge would have none. `ef_overlap_cells` at the least band, 100 draws, two
fixed seeds. Counts are pairs that escalate and read no cell:

| far end at the carrier spans | 1.3–3.2 km, seed 1 | seed 2 | 1.0–1.7 km, seed 1 | seed 2 |
| --- | --- | --- | --- | --- |
| `t(p1)` at both | 55 | 52 | | |
| `len` at both | 7 | 2 | 3 | 4 |
| the carrier's own foot parameter, `param(p1) = t(p1)/|û|²` | | | 29 | 30 |

At `10⁻¹²`, `t(p1)` and `len` both read every pair, 100 of 100. The pinned row
`census::two_carrier_records::end_coordinate_rows::a_line_carriers_span_ends_at_its_arc_length`
(slow set) draws 400–850 m edges. On that floor, with `len`, 0 to 4 pairs in 300 escalated at the end (mean 2 over five seeds);
with `t(p1)` at either site, 2 to 12 in 100 did.

The arc length is the end the carrier's readings agree with best. The foot parameter
`t(p1)/|û|²`, which evaluates back onto the line nearest `p1`, does worse than either. So the
carrier's end readings measure the span against the stored ends' chord `|p1 − p0|`, not
against the evaluated foot. How exactly is not pinned down here: the first account given in
PR 9599, that `t(p1)` evaluates `2δ·len` past `p1` where `len` evaluates `δ·len` past it,
does not explain the foot parameter's result. Even `len` leaves a residual at the least band
past about 850 m (3–4 in 100 at 1.0–1.7 km), the carrier's own parting from the stored
point.

## The fix this item owes

One line carrier whose parameter is its projection coordinate, so that both families are one
and every end site reads one number. Two ways in: a carrier that evaluates and measures its
span in the coordinate `t(·)`, or a census whose line readings never hand a projection
coordinate to a carrier. Neither is weighed here. Until then, the two families sit at the
sites above, and the row pins the carrier family's end.

The cut lists' end (`census.rs:4628`, `4816`) is not pinned by a row of its own; `cut_vertex`'s
pairing with it is (`a_cut_at_an_edges_end_reads_its_vertex`).
- A crossing at the edge's end reads as an end hit, so the end cut is never tied against a
  crossing.
- A boundary vertex within `Kε` of the end escalates its own carrier gap first.
- In every construction tried, `t(p1)` there moved nothing.
