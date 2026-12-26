---
id: a-thin-lens-of-a-lofted-wall-misses-its-resolution
kind: issue
title: A lens a hundredth across of a lofted wall and a rod misses a resolution of ε at 1e-6, with a width half its volume
status: parked
opened: 2026-12-26
priority: P2
cost: M
blocked_on: [main-red-a-rod-grazing-a-barrel-refuses-at-1e-6-since-pr-9607]
---

## Seen (SECTARMS, PR 10281, 2026-12-24)

What the barrel of `crates/sweep/tests/a_rod_through_a_lofted_wall.rs` and a
rod that grazes its bulge 3e-5 deep have in common, at ε = 1e-6: a cap of the
rod and a disc of the lofted wall, a hundredth across. Asked at ε, the finest
width a volume may be asked at, it stops at `Wall` with 8.17e-10 ± 4.38e-10,
about four times the width asked and 54 % of the volume. The true volume,
8.162e-10, is inside.

**The cause is not known.** The body does not build on main today
(`main-red-a-rod-grazing-a-barrel-refuses-at-1e-6-since-pr-9607`), and with
the rod's seam turned 0.7, 1.5 or 3 radians the intersection refuses too
(`FallbackExtentUnsupported`), so nothing here is measured since.

`a_rod_grazing_the_bulge_builds` pins only that the bracket excludes an empty
body, and takes a tighter bar once this closes.

## First step

Once the body builds, print each round's work and width per face.
`a-converged-face-takes-most-of-a-measurements-budget` is one thing to rule
in or out.
