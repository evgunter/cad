---
id: a-thin-lens-of-a-lofted-wall-misses-its-resolution
kind: issue
title: A lens a hundredth across of a lofted wall and a rod misses a resolution of ε at 1e-6, with a width half its volume
status: closed
opened: 2026-12-26
priority: P2
cost: M
closed: 2027-01-02
branch: quad/lune-pad-at-its-box
pr: 12542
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

**The width is the lofted face's, and it is not the quadrature's.** Each face
of the lens read alone (`topo::test_support::face_reading`), 1000 ε deep at ε
1e-9:

| face | area (m²) | its width | flux (m³) | its width |
|---|---|---|---|---|
| the rod's | 1.8138e-6 | 3.6e-16 | 4.534e-13 | 9.3e-16 |
| the lofted wall's | 1.6268e-6 | 5.46e-7 | 2.267e-12 | 1.66e-12 |

The wall's row reads the same to its last digit at a resolution of 1e-6, 1e-7
and 1e-8, met at round 10, 11 and 13: finer rounds narrow nothing. What holds
the width is not known. The two faces share one edge, the section's loop.

`a_rod_grazing_the_bulge_builds` pins only that the bracket excludes an empty
body, and takes a tighter bar once this closes.

**The flux's half has a cause** (ONEROUND, 2026-12-27): at the last round the
wall's flux is as wide as its lune pad, which reads the flux over the whole
knot span (`a-polynomial-walls-lune-pad-reads-the-flux-over-its-whole-knot-span`).
The area's width is not explained by it.

**At 1000 ε deep the body now builds at 1e-9** (PR 11224, 2026-12-27), for a
rod of radius 0.01 and of 0.02 (`a_thin_rod_grazing_the_bulge_builds`): the
sign is decided, and the bracket is still wide. It reads
2.0278613e-13 ± 1.66e-13 where the lens is 2.0278640e-13, and
2.8678478e-13 ± 1.73e-13 where it is 2.8678507e-13, the same at a width of
1e-6 to 1e-9. The 30 ε lens of `a_rod_grazing_the_bulge_builds` refuses as
before.

## First step

Find what a round leaves of the wall's 5.46e-7 m²: a third of the face's area,
which no resolution takes down.
`a-converged-face-takes-most-of-a-measurements-budget` is one thing to rule
in or out.

## Closed (QUAD, 2027-01-02)

The cause is the flux half's, and it is gone
(`a-polynomial-walls-lune-pad-reads-the-flux-over-its-whole-knot-span`): each
of these lenses meets a resolution of ε, and its bracket holds its volume.

| ε | radius, depth | volume (m³) | half-width asked at ε | share | stop |
|---|---|---|---|---|---|
| 1e-6 | 0.2, 30 ε | 8.162e-10 | 3.13e-11 | 3.8 % | `Met` |
| 1e-9 | 0.2, 30 ε | 8.162e-16 | 1.44e-17 | 1.8 % | `Met` |
| 1e-9 | 0.01, 1000 ε | 2.0279e-13 | 2.08e-16 | 0.10 % | `Met` |
| 1e-9 | 0.02, 1000 ε | 2.8679e-13 | 2.05e-16 | 0.07 % | `Met` |

The area's width was never what stopped them. The wall's, 1000 ε deep, is
2.4e-7 m² where it was 4.6e-7, since its lunes are read at their boxes too, and
no round takes the rest down, because an area is read only as far as its lever
needs. What refines it is
`trimmed-area-climb-does-not-refine-the-cells-that-carry-the-width`.
