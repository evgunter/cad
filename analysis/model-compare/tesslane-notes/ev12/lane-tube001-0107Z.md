Item 2, first tube, measured (the probe is at 4d40724f68; my last message gave the wrong hash). Tube 0.01, State 3 corrected against main, δ 1e9; gaps of 1e-3 to 6e-2 rad (fractions of the step: 1.27e-3 to 0.076), both sides.
- main: all 16 mesh (108 triangles), no round, nothing under 1e3.
- State 3, end INSIDE the division point:
  - 1e-3, 2e-3, 5e-3 and 1e-2 rad: mesh, no round, nothing under 1e3. So at tube 0.01 the 1e-2 cell is fine.
  - 3e-2 rad (0.038 step): meshes after 23 fold rounds, with 580 triangles against 108.
  - 4.9e-2 rad (0.0624 step, just under 1/16): meshes after 14 fold rounds, 536 triangles.
  - 6e-2 rad (0.076 step, PAST 1/16): meshes after 1 fold round, 144 triangles. The first-attempt fold is reversed: dot ≈ −3.8e12 × the bound.
- State 3, end PAST the division point: all mesh, no round, nothing under 1e3.

Inferred, pending item 1's State 2 runs: at tube 0.01 the fold window moves outward with the tube, from 0.0127 step (refusing) at tube 0.001 to 0.038–0.076 (fold rounds) at tube 0.01. The 6e-2 cell lies past 1/16, so State 2 would lay that division point too and should take the same fold round. Whether 1/16 is a cure or a moved window is what item 1 (tube 0.001, State 2 vs State 3, dense around 1/16) and this sweep under State 2 will show. Tubes 0.003 and 0.001 are next in this sweep.
