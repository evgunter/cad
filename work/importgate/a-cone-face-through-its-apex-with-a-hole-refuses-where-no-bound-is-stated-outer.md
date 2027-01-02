---
id: a-cone-face-through-its-apex-with-a-hole-refuses-where-no-bound-is-stated-outer
kind: issue
title: step-import refuses a cone wall with a hole whose edge runs through the apex, where the file states no bound outer, or every one
status: closed
opened: 2027-01-02
priority: P1
cost: E
closed: 2027-01-02
pr: 12431
---

Found by the review of PR 11932 (its sweep of sound cones).

Half a cone with a pocket in its wall refused, "a face bound whose ring does
not lie on the face's own surface chart", wherever its file stated every bound
as `FACE_BOUND`, or every one as `FACE_OUTER_BOUND`, as many exporters do. With
the right bound stated outer, it read.

`chart::image` (`crates/step-import/src/chart.rs`) takes the azimuth of every
sample of a bound, and a cone has none at its apex.

## Closed

Where a cone's chart does not say which bound is outer, the same rule is read
on the cone seen along its axis (`chart::outer_along_the_axis`), where the apex
is a point like any other. Held by
`a_ringed_curved_face_reads_back::a_ringed_cone_wall_cut_by_its_apex_reads_back`.
