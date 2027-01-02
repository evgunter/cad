---
id: an-offset-fit-keeps-every-knot-it-refined-to
kind: issue
title: An offset fit keeps every knot that its refinement added
status: open
opened: 2026-12-23
priority: P4
cost: H
---

## What

Disclosed at `crates/geom-brep/README.md:889`. The fit refines until
every cell certifies and removes nothing afterwards: `offset_fit.rs`'s
module doc (`crates/geom-brep/src/offset_fit.rs:59`) says that the
compression half of the algorithm is not built.

**What they cost.** A wall that is straight along `v` has an offset that
is, and its fit is refined along `v` all the same. The extruded bulb of
`work/shell/an-edge-that-crosses-itself-is-served-by-the-shell-and-the-offset.md`,
3 units tall and moved in by 0.1 at a unit of 1000 ε, has a fit of 49 spans
by 20, where one span along `v` would do. One reading of its shell's volume
takes 84 s in a debug build, and the shell, which reads it more than once,
123 s; the offset alone is 12 s. At ε = 3e-4 and a unit of 1 m the shell
takes over four minutes, and a sample of the stack stands in the finish's
volume (`props::quad_lane::cut_face_cells`). So the time goes as the spans:
0.8 units tall the same wall has 54 by 6 and reads in 42 s.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

Knots that the certificate does not need are removed and the fit
certified again, or a measurement shows that they cost nothing.
