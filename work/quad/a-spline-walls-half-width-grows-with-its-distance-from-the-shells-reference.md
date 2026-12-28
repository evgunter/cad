---
id: a-spline-walls-half-width-grows-with-its-distance-from-the-shells-reference
kind: issue
title: A spline wall's half-width grows with its distance from the shell's reference
status: open
priority: P1
opened: 2026-12-24
---

## Seen (SECTARMS, 2026-12-24)

The twisted loft of `crates/sweep/tests/a_rod_through_a_lofted_wall.rs`
(PR 10281) in common with a ball of radius 0.2 poled along `z`, its centre
on the wall: two faces, a cap of the sphere and a disc of the lofted wall
under one closed trim image of 900 knot spans, neither with a ring.
`mass_properties` at the suites' resolution and budget answers
`Unmet { stop: Wall }` at ε = 1e-9. The same ball poled along `x` meets it.

| pole | wall's flux | its half-width | sphere's half-width | budget to meet |
|---|---|---|---|---|
| `z` | 2.93e-4 | 1.46e-6 | 3.4e-11 | twice `KERNEL_QUESTION_WORK` |
| `x` | 5.65e-5 | 3.30e-7 | 3.6e-11 | that budget |

Both walls stop at one round, and each round takes the width down
fourfold. The whole width is the wall's, and it goes with the wall's flux,
which is about the shell's reference (`shell_reference`,
`crates/topo/src/props.rs`): a vertex of the first quadrature face in
stored order. Here that is an end of the ball's seam, which lies about
five times as far from the wall's plane for the `z` pole. So one shape
meets or misses a resolution by where a seam's end happens to be.

No verb's own check refuses on it: the body builds, passes tier 3 (which
asks for a sign and not a width) and its volume is right within what it
states. That is why this is P1.

## The same stop on a thin lens, its cause not shown (PR 10281)

What the barrel of that file and a rod that grazes its bulge 3e-5 deep have
in common, at ε = 1e-6: a cap of the rod and a disc of the lofted wall, a
hundredth across. Asked at ε, the finest width a volume may be asked at, it
answers `stop: Wall` with 8.17e-10 ± 4.38e-10, about four times the width
asked and 54 % of the volume; the true volume is inside. Whether the
reference carries that width was not looked at. The row
`a_rod_grazing_the_bulge_builds` pins only that the bracket excludes an
empty body, and takes a tighter bar once this closes.

## Owed

A reference near the faces that carry the width, a spline wall's own vertex
or a point near its middle, chosen by a rule that does not follow the
stored order, or a reason why it stays the first face's. The width at one
round for both poles is the measure.
