---
id: a-charts-nappe-is-taken-from-one-face-past-another-in-band-of-the-apex
kind: issue
title: A cone chart's nappe is taken from one face past another whose corner is in the band of the apex, so a chart on both sides of it is answered
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-25
pr: 10913
---

`topo::group_nappe` answers which side of its apex a cone chart's faces lie
on, and the offset doors turn the distance by it. A face whose nearest corner
was in the band of the apex was read undecided, and passed over where another
face decided. So a chart with one face at −0.7 to −0.5 m and the other from
5 nm to 0.7 m answered `Mirror`, in either order, where the same chart with
that corner at 0, 0.5 or 30 nm is refused as standing on both sides. Over a
box, 783 of 2,051 random boxes that answered held a member that refuses.

**Nothing is built on it.** With such a chart (two bands with a cylinder
between them, one cone re-anchored under both), both public doors refuse
behind it, for a reason that is not the chart's:

- `replace_faces_offset`: `ApexWindow`. The window that the mint reads spans
  every corner of the group, so where they stand on both sides it holds the
  apex.
- `offset_charts_together`: `TogetherEdgeDisagreement`, a gap of 11.8 mm, from
  the band moved the wrong way against its neighbour. That is what this shape
  gives. It is not shown for every shape.

Cured by reading the group with `climb_differing`: it answers only where every
face decides. Rows: `topo`'s `group_nappe_rows`, and
`a_chart_across_its_apex_is_refused_wherever_its_corner_stands` in `sweep`'s
`shell6_nappe_home`.
