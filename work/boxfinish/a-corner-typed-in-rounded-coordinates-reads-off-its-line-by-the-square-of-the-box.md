---
id: a-corner-typed-in-rounded-coordinates-reads-off-its-line-by-the-square-of-the-box
kind: issue
title: Where coordinates are typed in rounded, a corner that slides along its edge reads off its line by about 4.6 times the square of the box's half-width, so a dimension's box takes many leaves
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Two flush blocks turned by 0.3 rad, the turned coordinates typed as the numbers
they round to, one corner or the far side of the outer one sliding along its own
edge (the document of
`a-flush-union-turned-off-the-axes-certifies-over-no-box`, `ZZ_ROUND` in its
harness). Somebody who types the coordinates of a turned sketch has this.

**What happens.** The corners stand a rounding, about 1e-16 m, off one line. No
expression says that they are on it, so none is zero, and what is left is an
enclosure. At `f64` every member tried reads zero. Over the box, main
`99853dd0702`, ε 1e-9, in one leaf:

| half-width | the corner `(0, 0)`, inserting a crossing | the far side, a point against a loop |
|---|---|---|
| 1e-2 | 4.7e-4 m | 4.8e-4 m |
| 1e-3 | 4.6e-6 m | 4.8e-6 m |
| 1e-4 | 4.6e-8 m | 4.8e-8 m |

The first is `CertifyRead::OnSurface2`, at the crossing's `SurfaceResidual`
check, the second `ContainRead::Vertex`. Both go with the square of the box, so
**leaves cure it**: all five moves certify in one leaf at ±1e-6 and in two at
±1e-5. By that law ±1e-3 would take some thousand leaves.

**It is not the coefficient cap.** A ring of 2048 bits in the retry changes
nothing here.

**What the cure would have to be**, as far as is known: a reading in which the
second order cancels as the first does now. The point and the wall's normal move
together, and their product is enclosed from two boxes. A centred form of the two
together, or one factored so that the slide along the wall drops out before it is
enclosed, would leave the rounding. Not tried.

**Done** when the corner `(0, 0)` certifies at ±1e-3 in 16 leaves.
