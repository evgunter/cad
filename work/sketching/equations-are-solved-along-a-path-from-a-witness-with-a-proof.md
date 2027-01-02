---
id: equations-are-solved-along-a-path-from-a-witness-with-a-proof
kind: unit
title: A system of equations is solved along a straight path from a witness, with a proof that the solution is unique all the way
status: closed
opened: 2026-12-26
priority: P1
cost: H
closed: 2027-01-02
pr: 11573
branch: sketching/solve-from-a-witness
---

DESIGN `[sketches.drawing]` and `[sketches.solve]`; W2, W3, W6 and W7 in
`crates/editor-core/README.md`. A pure function with no knowledge of
profiles, so it waits for nothing.

## What

Given equations that can be evaluated at `f64`, at an interval and with
derivatives, a witness (the unknowns, and the values they were drawn at)
and today's values:

- **Eliminate what is linear** in the unknowns, exactly in form.
- **Follow the rest.** Every value moves in a straight line, and so does
  each equation's miss at the witness, down to nothing. Newton's method
  proposes at each piece of the way, and an interval containment on a box
  carried along the solution proves that it is the only one there. The
  number of pieces is bounded.
- **Answer** with the solution and the box that holds it, or with where
  the way stopped: the values reached, and the equations involved. Where
  equations depend on one another at the witness, say which.
- At an interval of values, the `f64` answer is what the containment is
  taken about. A dual's derivative is one linear solve.
- Bit-identical across builds and platforms, by `libm`'s transcendentals
  and fixed orders.

`sketching/solver-spike` (`analysis/sketch-solver-spike/`) has a rough
version and the measurements to beat or match. It is evidence and is not
merged. ezpz may serve as a test oracle.

## Done when

The spike's seven sketches, as equations, build from their edits of 1%,
half and three times as the report has them. The triangle stops at its
wall, and the four-bar figure (sides 50, 30, 50, 30, its angle from 20° to
−20°) stops at 0°.

## Closed

Built as `geom_core::homotopy`; its module docs hold the argument. Left
open in rows of their own:
`a-direction-told-by-its-cosine-is-not-followed-close-to-its-line` and
`stating-a-system-of-equations-is-slow-and-has-no-bound`.
