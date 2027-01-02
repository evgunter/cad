---
id: a-section-certificate-stops-short-of-the-printed-edges-end
kind: issue
title: A sound edge beside a spline wall refuses where its certificate stops short of one of its ends
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by the second review of PR 11743 (note n7), and the last two by its third
(n10). Five sound files refuse, each with the printed edge within the file's uncertainty of both its
surfaces:

| file | edge | off its worse surface | off the curve built |
|---|---|---|---|
| seed 23 of the review's survey, cut to 9 digits | #1203, wall × sphere | 0.79 | 1.33 |
| seed 39, to 8 digits | #2004, wall × cone | 0.91 | 1.09 |
| seed 9, its uncertainty stated coarser | #559, wall × sphere | 0.63, the wall (0.54 off the sphere) | 1.09 |
| seed 18, to 7 digits, at ε 1e-9 | #882 | within 1 | not read |
| seed 18, to 7 digits, at ε 1e-6 | #256 | within 1 | not read |

(both distances in the file's uncertainty; the last three rows are the
review's readings, not run again). The refusal says why: "at the
narrowest, the pieces stop short of an end of the carrier: no solution lies on the
slice through that end or within the tolerance of it".

`beside_a_wall` (`crates/step-import/src/build.rs`) asks
`geom_brep::ImplicitSection::runs_beside` of the printed trim. Its certificate
wants a point of the section on the slice through each end of the trim. The end is
a printed vertex, within the band of both surfaces and not on them. Why no piece
reaches that slice was not found out.

## Done when

The first two files import, each with its native volume, and a printed edge whose
end does leave a surface by more than the file's uncertainty still refuses.
