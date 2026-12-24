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
