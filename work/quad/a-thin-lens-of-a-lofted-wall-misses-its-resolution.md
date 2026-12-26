---
id: a-thin-lens-of-a-lofted-wall-misses-its-resolution
kind: issue
title: A lens a hundredth across of a lofted wall and a rod misses a resolution of ε at 1e-6, with a width half its volume
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## Seen (SECTARMS, PR 10281, 2026-12-24)

What the barrel of `crates/sweep/tests/a_rod_through_a_lofted_wall.rs` and a
rod that grazes its bulge 3e-5 deep have in common, at ε = 1e-6: a cap of the
rod and a disc of the lofted wall, a hundredth across. Asked at ε, the finest
width a volume may be asked at, it stops at `Wall` with 8.17e-10 ± 4.38e-10,
about four times the width asked and 54 % of the volume. The true volume,
8.162e-10, is inside.

**The cause is not known.** The body builds again at 1e-6 (PR 11605). With
the rod's seam turned 0.7, 1.5 or 3 radians the intersection refuses
(`FallbackExtentUnsupported`).

**At ε 1e-9 the same width refuses the body** (PR 11605). At 30 ε and 300 ε
deep the intersection ends on one `VolumeSignUnresolved`, limit `Quadrature`:
the sign's bracket holds zero. Its middle is the lens's own volume at both
depths, so the body reads right and the width is what refuses it. The union and
the difference build.

| depth | bracket (m³) | its middle | the lens's volume | half-width |
|---|---|---|---|---|
| 30 ε | -1.585e-14, 1.748e-14 | 8.163e-16 | 8.162e-16 | 1.67e-14 |
| 300 ε | -8.440e-14, 2.476e-13 | 8.162e-14 | 8.161e-14 | 1.66e-13 |

The half-width goes as the lens's area, about 3e-7 m times it at both depths,
where the volume goes as the area times the depth.

`a_rod_grazing_the_bulge_builds` pins only that the bracket excludes an empty
body, and takes a tighter bar once this closes.

## First step

Print each round's work and width per face.
`a-converged-face-takes-most-of-a-measurements-budget` is one thing to rule
in or out.
