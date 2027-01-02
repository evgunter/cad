---
id: a-sphere-faces-rate-is-wide-at-an-interval-dual-where-its-anchor-moves
kind: issue
title: A sphere face's flux rate at an interval dual is wide where the anchor's vertex moves
status: open
opened: 2026-12-27
priority: P3
cost: M
---


`curved_face_loops` of a face of parallels and meridians, at `DualInterval`,
encloses the rate of its flux widely where the parameter moves the vertex
that the face is anchored at. It holds the rate that `Dual64` reads, so it is
sound.

| sphere of radius 1.3, about `(5, 0, −7)` | rate of | width |
|---|---|---|
| sines −0.3 to 0.6 over 1.1, a side leans | flux | 19 |
| the same, the lower parallel leans | flux | 1.8 |
| the same, any other side or parallel leans | flux | under 2e-11 |
| sines 0.95 to 0.9999, a side turns about the axis | area | 0.2 |

The side and the parallel are the two that meet at the anchor's vertex.
Moving either off its distance is not wide (8e-12). A spheroid's face reads
its sphere's form (`crates/geom-brep/src/props/curved.rs`, `sphere_region`),
so it is as wide. The spheroid's own rule over its edges is not (1e-11).

Areas are as wide on some faces, with no parallel among their edges: by 14
times the face's size on one random face of 90.

Which term is wide was not found. The candidates are what reads the anchor:
`sphere_offset`, whose rate is the plain formula's, and `sphere_curvature`.

**True when done.** The widths are of the rounding, and
`a_spheroid_face_carries_its_rates.rs` in `crates/geom-brep/tests` asks it of
every face, where it now excepts those with a parallel.
