---
id: the-mesher-refuses-a-torus-face-that-is-the-rest-round-a-loop
kind: issue
title: The mesher refuses a torus face that is the rest round one loop as wound the wrong way
status: open
opened: 2026-12-25
priority: P2
cost: M
---

A torus is closed both ways, so a loop that winds neither channel bounds a
patch and the rest, and a face may be either. The mesher
(`mesh::tessellate`) takes it as the patch: on a face that is the rest it
refuses the body as `TrimLoopOrientation`.

Measured 2026-12-25 at ε 1e-9 on `notched((0.4, 1.3), 0.9, tol)`, the donut
(1.5, 0.5) with a notch in its top
(`crates/sweep/tests/a_torus_is_claimed_once.rs`): its
volume is the closed form's, `point_in_solid` reads four points right, and
`mesh::tessellate` at 5e-3 refuses its torus face.

**It refuses and answers nothing wrong**, and no kernel door is known to build
such a face: the Booleans keep a donut's seams, and those faces mesh. Nor does
such a face of arcs finish yet
(`a-torus-face-outside-its-loops-is-refused-until-the-at-rest-gate`), so the
mesher is not asked. So P2.

The chart-region door had the same reading, and refuses such a face by name
since PR 11121 (`the-region-door-reads-the-rest-of-a-torus-as-its-hole`).
