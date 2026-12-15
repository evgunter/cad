DECIDING CELL 2, the small far rim, measured. One-rim torus scaled ×1e-6 (ring radius 1e-6 m, tube 1e-7), moved by (500, 500, 500), so |p| ≈ 866.
- Allowance A = 8ε·|p| = 1.538e-12 m. 2^-20 of the step in space = 7.49e-13 m = 0.49 A. So the fraction is SMALLER than the allowance here, as you asked.
- End inside or past the 45° division point by g = 0.5, 1.2, 1.5, 1.8, 2.5, 5, 20 and 1100 A. δ 1e9, removal off. The probe is a66f101e80 (LANE_TAU / LANE_R2).

Outcomes, least corner dot/bound:
- main: all 16 mesh (108 triangles), no small triangle.
- Today's arm (laid once within 1 A) and State 1 (2^-20 OR 1 A), identical:
  - in at 1.2 A: UnresolvedWinding (a fold round on 5v1 first); least 0.990; piece 2.35e-6 steps.
  - past at 1.2 A: meshes after 1 fold round on 5v1; least 0.990.
  - 1.5 A: 1.026 in / 1.231 past. 1.8 A: 1.203 / 1.497. 2.5 A: 1.698 / 2.076. 5 A: 3.40 / 4.15. 20 A: 13.5 / 16.6. 1100 A: 744 / 914. All mesh.
  - 0.5 A: merged; meshes, nothing small.
  - So K = 1 refuses in a window just above one allowance, as predicted (here 1.2 A refuses; 1.5 A meshes at 1.03).
- State 3, K = 16:
  - 0.5–5 A: the division point is dropped (4 per cell, in-span), 120 triangles, nothing under 1e3, no round.
  - 20 A and 1100 A: laid, least 13.5 and 744.
  - Past cells: nothing under 1e3 up to 5 A. At 20 A, 16.6.
  - All mesh.
- State 3, K = 1024: dropped up to 20 A (nothing under 1e3); at 1100 A laid, least 744 / 914. All mesh.
- State 2 (1/16, K 1024): dropped at every gap (1100 A = 1.7e-9 m ≪ step/16 = 4.9e-8 m); nothing under 1e3. All mesh, 120 triangles.

Measured: the least dot at a laid piece is about 0.68 × (piece / A) on this body, consistent with the unit body's 0.64. K = 16 leaves the least laid piece at ≥ 13.5 × the bound, and K = 1024 at about 744 ×.

Unchecked: the bytes at three ε on these cells, and δ 1 / 0.1 here (only δ 1e9 was run).

Still running: the tangent cell (State 2 and State 3) and the two-ends cell. Main on the tangent cell: every cell it built meshes; the 7 cells at α = 1e-4 printed no CELL line, which I have not looked into yet.
