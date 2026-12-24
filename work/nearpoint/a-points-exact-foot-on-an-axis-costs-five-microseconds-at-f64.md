---
id: a-points-exact-foot-on-an-axis-costs-five-microseconds-at-f64
kind: issue
title: A point's exact foot on an axis costs about 5 µs, so a cylinder face reads five times slower at f64 than on the plain formulas
status: open
opened: 2026-12-24
priority: P4
cost: E
---


Found by `nearpoint/cylinder-axis` (2026-12-24), which reads every edge
end and rim centre of a cylinder face by its own foot
(`Real::axis_foot`).

## Measured

One face through `curved_face_loops`, optimised at level 3 on a shared
4-core box, the least of 30 repeats, main against the branch:

| face | `f64` | `Interval` |
|---|---|---|
| 4 edges | 11 µs → 60 µs | 77 µs → 165 µs |
| 19 edges (one ruling in 16 pieces) | 19 µs → 270 µs | 194 µs → 560 µs |

That is about 5 µs a foot. No body was timed.

## Where it goes

Read from the code, not profiled. `geom_core::exact::axis_foot` forms
the standing `K²·(|w⊥|² − r²)` as whole expansions, each step a `Vec`,
and its products take `mul_add`, which is a software routine on a target
built without FMA. The windings want the offset across the axis alone and
drop the standing.

## Cure

Only if a body shows it: a reading that gives the offset without the
standing, or expansions held in fixed arrays. The digits must stay as
`a_point_reads_its_foot_on_an_axis_to_its_own_digits` holds them.
