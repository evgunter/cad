---
id: two-skew-walls-touch-point-is-placed-by-a-quotient-by-their-axes-sine
kind: issue
title: Two skew walls' touch point is placed by a quotient by their axes' sine, and at the least epsilon stands off it by more than the band
status: open
opened: 2026-12-27
priority: P2
cost: M
parent: site-rounding-charges-owed-a-re-posing
---


`census::point::Skew::at` places two skew walls' touch along the first axis by a
quotient by the axes' sine, with no charge, and `skew_cylinders` then places that
point in both faces as if it were exact. The gap that it is read behind is good
at any angle (`UnitVec3::cross`), and its family `skew_axes` holds the gap alone.

Measured by the review of PR 11767 on a copy of the formula, just past the angle
at which `κ_rel` decides (4e-6 rad):

| ε | axes out to | the point off by, at most |
|---|---|---|
| least | 1 m | 80ε |
| least | 300 m | 1.2e4 ε |
| 1e-9 | 300 m | 0.5ε |

The form before it was far worse, so nothing regressed. No wrong in-face answer
was shown to follow.

**Three spellings of one common perpendicular.** `Reach::common_perpendicular`
and `Skew` each read the cross, its length, a gap along it and a foot over the
sine, and the ray's edge pass of PR 11767 reads the same. They share the cross,
which was the defect. The feet differ on purpose: one steps from a pivot near the
region, one from the stored origin, and the ray's is an advance. Whoever re-poses
the feet, here and in `RuledCylinders::charge`, gives them one home.
