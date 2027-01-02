---
id: a-split-or-a-cut-beside-a-spline-walls-collapsed-side-reads-no-arm
kind: issue
title: A split or a cut near the point a spline wall comes to refuses: the new edge's lever arm is Invalid
status: open
opened: 2026-12-30
priority: P0
cost: M
---

Found by the review of PR 12336, and measured again on its branch at f64, ε
1e-9. That PR did not cause it: it stops before tier 3.

A 20 × 10 rectangle is lofted to a circle of radius 4, 6 up. Each corner of the
rectangle is a point that a wall comes to.

| Operation | Refuses | Builds |
|---|---|---|
| the loft split level, above its foot by | 1e-6, 1e-3, 0.1, 0.2, 0.3 | 0.5, 1 |
| the loft less a box that takes, of one corner in `x` and in `y`, | 0.2, 0.1, 0.01 | 0.5, 1 |
| a spindle 2 tall, split level, below its tip by | 0.01, 0.05 | 0.1, 0.2 |
| an egg 2.3 tall, its meridian weighted, split level, below its pole by | 0.003 | 0.01, 0.1 |

The spindle and the egg are the fixtures of `sweep`'s
`a_wall_cut_clear_of_its_collapsed_side`.

- A split refuses `Finish(WedgeEscalated)`, rung `Arm`, margin `Invalid`
  (`splitting::finish`, `describe_section_boundary`).
- The box refuses `Escalated(AskedReading)`, decision `LeverArm(Seam)`, margin
  `Invalid`.

Both are one decision, `geom_brep::WedgeRead::Arm`. These are plain cuts of a
plain loft, 5 % of its height from its foot.

**Not traced.** By reading: beside a spline face the arm is the chart's length
scale at the edge (`geom_brep`, `offset_meters::chart_arm`), and a cell of the
chart that holds the collapsed side bounds no curvature. Where that cell also
holds the edge's point, there is no arm. The wall's bend at the point is
bounded all the same, by its distance from the collapsed side.
`embedsmooth/an-edges-chart-arm-is-bounded-over-whole-knot-spans-so-a-wide-or-polar-span-gives-none`
is the same bound met by the contact reader.

**Done when** each cut in the table builds and holds its volume, or refuses
only within some 100 ε of the point.
