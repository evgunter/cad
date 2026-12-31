---
id: an-edge-whose-closed-form-refuses-in-band-does-not-take-the-general-lane
kind: issue
title: An edge whose closed-form image is refused in band by its certificate does not go on to the general lane
status: open
opened: 2026-12-30
priority: P1
cost: E
---

A parallel of a torus of radii 1 and 0.5, on the tube's crest, tilted `k·ε` off
the torus's axis, and its arc of 0.2 rad from the corner that the tilt leaves in
place (`crates/sweep/tests/at_rest_pcurve_faces.rs`, `a_tilted_parallel_strut_is_read_by_its_own_arc`). Measured at `ε` 1e-9,
1e-6 and 1.37e-12, the same at each:

| `k` | Arc off the torus | Whole circle off | Answer |
|---|---|---|---|
| 0.5 | 0.099 ε | 0.5 ε | clean, closed form |
| 1 | 0.199 ε | 1 ε | **refused**, the certificate's `EnvelopeTerm(Radius)` in band |
| 1.5 | 0.298 ε | 1.5 ε | clean, projected |
| 4 | 0.795 ε | 4 ε | clean, projected |

At `k = 1` the circle is read on over its turn, so the arc takes the parallel's
closed form, and that image's certificate is then undecided. The arc is on the
torus, and its general image would certify, as it does farther off. The nearer
edge is the one that fails.

`crates/geom-brep/README.md` C2 (line 392) has a curve that is merely close take
the general lane. A form whose certificate is undecided has not been shown to be
the edge's, so it should go on to that lane. A certificate that is decidedly
missed stays a refusal.

Other forms stop at their certificate the same way. Of 1,500 random sections of a
neighbouring wall a kind, the review of PR 12363 had 13 refuse so on cones, 27 on
spheres and 9 on tori. To find out with it: a cylinder's, and a stored row's.

The row above pins the refusal at `k = 1`, and changes with this.
