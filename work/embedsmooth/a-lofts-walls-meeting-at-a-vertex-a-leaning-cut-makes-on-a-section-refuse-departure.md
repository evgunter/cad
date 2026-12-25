---
id: a-lofts-walls-meeting-at-a-vertex-a-leaning-cut-makes-on-a-section-refuse-departure
kind: issue
title: Walls of a three-section loft that share only a vertex refuse Departure where a leaning cut meets the middle section
status: review
opened: 2026-12-25
priority: P1
cost: M
branch: embedsmooth/loft-vertex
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
