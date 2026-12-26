---
id: many-copies-of-a-part-are-drawn-by-coarsening-each-one
kind: issue
title: Many copies of a part are drawn by coarsening each one, until a thread's tolerance is wider than its wire
status: open
opened: 2026-12-24
priority: P2
cost: H
---

Measured on `newverbs/thread-scale-probe` (`probes/thread-scale`, 2026-12-24;
4 cores, release, debug assertions off). The spring is a square wire lofted
through 193 stations, with 1,544 control points, standing in for a bolt.

The viewer keeps a scene under 1,000,000 triangles by loosening its
tolerance for every part alike. For springs the tolerance goes from 0.1 mm
to 10 mm at 300 copies and 88 mm at 1,000, wider than the 2.5 mm wire.
Fitting it and meshing take 87 s at 1,000. No rendering was looked at.

One mesh drawn at each copy's place, and a tolerance that follows the size
on the screen, would keep both small. **Also met:** at 3,000 plain bolts it
fell to 60 triangles each, though 172 each would have fitted the budget.

## Read 2026-12-26 (nothing run)

Why 3,000 bolts got 60 triangles each where 172 would have fitted, likely:
`fit_delta` (`crates/viewer/src/scene.rs`) reads the count at a rung that it
places at an eighth of the budget (`PROBE_FACTOR`), then solves
`triangles = C/δ`. Its comment derives that law from a surface cut in both
directions, each as 1/√δ. A cylinder is cut in one, so its count grows as
1/√δ, and the δ solved for an eightfold count gives about √8 = 2.8 times.
172/60 is 2.9.

The error is on the safe side of the budget, and is a matter of the law and
not of the number of copies: one body of many cylinders would meet it too.
The ladder has the counts of its earlier rungs, from which the exponent could
be read; `answer` uses the last one alone. This part stands apart from
instancing.
