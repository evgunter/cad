---
id: a-lofts-walls-meeting-at-a-vertex-a-leaning-cut-makes-on-a-section-refuse-departure
kind: issue
title: Walls of a three-section loft that share only a vertex refuse Departure where a leaning cut meets the middle section
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
pr: 11171
---

## Finding

The body is a loft of the `lune()` of
`crates/sweep/tests/self_intersection_proves_injectivity.rs` through three
equal sections at heights 0, 0.5 and 1, degree 1, cut by a brick whose face
passes height 0.5 leaning 0.2 rad (`cut_loft(&sections, &[0.0, 0.5, 1.0], 1,
(0.5, 0.2))`). In the part above, five pairs of spline walls refuse
`Uncertified` with `Departure`, each across a vertex the pair shares alone:

| pair | vertex | spent | splits |
|---|---|---|---|
| `10v1`, `17v3` | `21v1` | the depth | 5314 |
| `11v1`, `15v1` | `21v1` | the depth | 5314 |
| `15v1`, `17v3` | `21v1` | nothing, at once | 0 |
| `7v1`, `8v1` | `18v1` | the depth | 110 |
| `8v1`, `13v1` | `19v1` | the depth | 109 |

Leaning -0.2 rad, five pairs of the part below refuse the same way. The body
turned about a generic axis refuses the same pairs, with the same splits to
within one. The same loft cut level at 0.5, or leaning 0.1 rad at 0.4, refuses
none of its pairs of walls. f64, ε 1e-9.

The pairs refuse alike with and without the wedge that a line corner's side
carries (`Presented::on_its_edge`), so this is not
`a-spline-walls-side-an-ulp-past-its-seams-end-is-read-under-no-graph`.

**Not traced**: which presentation or separator each cell at the vertex lacks,
and whether the five are one cause. The one that refuses with nothing spent is
the place to start.

## Traced (2026-12-25)

It takes both the lean and the section. The lune's corners `(0, 0)`, `(0, 2)`
and `(0, 4)` lie on the line that the plane leans about, so the cut passes
through the middle section's three vertices there (`21v1`, `19v1`, `18v1`),
and below the section it leaves each lower wall a sliver that ends at one. A
level cut leaves no sliver, and a cut at 0.4 meets no vertex of the section.

**One cause for all five.** A sliver's corner at the vertex is a coordinate
line of its chart, the section, and a row, the cut. Where the pair shares the
vertex alone such a corner is read as a quadrant, and a spline chart was given
none (`injective.rs`, `line_quadrant_chart`). So the sliver was presented in no
cell that holds the vertex, by a refusal that no smaller cell mends. `15v1` and
`17v3` are both slivers and refused at once. The other four pairs have one
sliver, and were split to the depth.

**Two more at `21v1`**, where the lune's arcs leave along one ray:

- `10v1` with `17v3`, and `11v1` with `15v1`, lie on the two sides of the
  section and are parted by the tie of the arcs, once the sliver's side along
  the section is read tightly enough to lie on the tie's plane at more than a
  hair's length. It is read off the net now, as a side of the chart's own
  rectangle is (`chart_side`). Without that the cell that holds the vertex was
  parted only under `3e-5` across, and the cells beside it stay within the band
  out to `2e-4`.
- `15v1` with `17v3` lie on one side of the section, tangent over the whole
  sector between it and the cut. No reading holds that yet.

## Closed (2026-12-25)

Four of the five pairs hold, leaning either way, as built and turned
(`self_intersection_proves_injectivity::a_leaning_cut_through_a_lofts_section_parts_the_walls_at_its_corners`).
The fifth, `15v1` with `17v3`, refuses `SecondOrder` at the vertex, with nothing
spent. That is Ev's ruling on PR 9909: the side of two faces tangent over a
sector is a fact that tier 3 keeps, and with no fact the question refuses,
naming the vertex. It goes on as the witness of
`embedcorner/two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact`,
whose reading `embedcorner/tier-3-keeps-no-tie-at-a-lens-node` builds.
