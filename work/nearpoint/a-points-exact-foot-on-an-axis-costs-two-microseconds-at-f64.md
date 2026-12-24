---
id: a-points-exact-foot-on-an-axis-costs-two-microseconds-at-f64
kind: issue
title: A point's exact foot on an axis costs about 2 µs, so a placed body with cylinder walls measures up to 1.8 times slower at f64 than on the plain formulas
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by `nearpoint/cylinder-axis` (2026-12-24), which reads a cylinder
face's edges and rim centres by their own feet on the axis
(`Real::axis_foot`).

## Measured

Release build, one thread pinned to a core, the least of three runs of 40
repeats, main against the branch, at `f64`:

| body | `mass_properties` | `finish` |
|---|---|---|
| rod at home | 26 → 33 µs | 1.05 → 1.07 ms |
| rod turned 1.3 rad and moved 600 m | 33 → 56 µs | 1.17 → 1.38 ms |
| rod tipped 30°, its origin 1 km off | 32 → 52 µs | 1.23 → 1.37 ms |
| plate with 16 holes, at home | 355 → 457 µs | 26.0 → 26.0 ms |
| the same plate, turned and moved | 470 → 851 µs | 27.8 → 30.1 ms |

One face about its own point (`curved_face_loops`), on an axis along
(1, 2, 3):

| face | `f64` | `Interval` |
|---|---|---|
| 4 edges | 5.9 → 14.6 µs | 83 → 102 µs |
| 19 edges (one ruling in 16 pieces) | 11.7 → 88.5 µs | 204 → 372 µs |

A 4-edge face reads seven feet: its two rims' centres, its two rulings'
ends and its anchor.

## Where it goes

Read from the code, not profiled. `geom_core::exact::axis_foot` holds
each expansion in a `Vec`, and its products take `mul_add`, which is a
software routine on a target built without FMA. An axis along a
coordinate has two zero components, and its expansions are short, which
is why a body at home pays least.

## Cure

Expansions held in fixed arrays, or a first pass in double-double that
falls back to the expansions where its error bound does not settle the
digits. The digits must stay as
`a_point_reads_its_foot_on_an_axis_to_its_own_digits` holds them.
