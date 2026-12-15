(a) The slanted cut, measured. The probe switch is LANE_PLANE, committed: a half-space through the ring point at 22.5°, normal leaning from the ring tangent toward y so the section moves δu in angle between the rim and the first row. δ 1e9 and 1 give the same result in every cell.
- Tube 0.001, δu 0.3°, 1° and 2°: NOT BUILT. The boolean refuses, `GermSectionUnbuilt { a: 3v1 Torus, b: 6v1 Plane, why: Carry(March(SelfCrossingLocus { cos_phi −0.9996, arc_length 0.199 })) }`. The nearly horizontal plane against the thin tube gives a self-crossing section locus. Unchecked: at what tilt it builds.
- Tube 0.01:
| δu | main | State 2 | State 3 corrected |
|---|---|---|---|
| 0.3° | REFUSES FoldedTriangle on 8v1 (4v1 takes 11 rounds, 8v1 21) | meshes, 128 triangles; 4v1 takes 5 rounds | the same as State 2 |
| 1° | REFUSES on 8v1 (4v1 17, 8v1 19) | REFUSES on 8v1 (4v1 9, 8v1 21) | the same as State 2 |
| 2° | REFUSES on 3v1 (3v1 19, 4v1 25, 5v1 3, 8v1 19) | REFUSES on 8v1 (4v1 22, 8v1 20) | the same as State 2 |
- State 2 and State 3 are identical in every slanted cell: no division point lies near the end, so neither rule acts.
- MAIN REFUSES every slanted cell at tube 0.01. So this fold is not made by the division arm; it is main's own on a slanted section.
- First folds:
  - main δu 0.3°: 4v1, N6 (241.107°, 45°), N7 (280.738°, 45°), B15 (242.643°, 90°). Two first-row nodes and a rim point between their columns, 1.5° from N6's line.
  - main δu 1°: 4v1, B21 (204.145°, 29.08°), B22 (203.676°, 20.34°), two section chord points, and N6 (239.313°, 45°), a node.
  - main δu 2°: 3v1, B64 (24.964°, 200.94°), B6 (0°, 225°), B63 (24.516°, 197.0°); section points and a seam point.
  - States δu 1°: 4v1, N0 (205.916°, −45°), N1 (225°, −45°), B28 (200.855°, −29.08°). Two first-row nodes, one on an end line (205.916), and a section chord point 5° outside them, between the rim and the row.
  - States δu 2°: 4v1, B23 (205.952°, 30.64°), B24 (205.459°, 25.92°), N8 (225°, 45°).

Read (measured): a slanted section on a thin tube folds on main and under both states. The corners are section chord points between the rim and the first row against nodes a column away. That is case (i)/(iii) territory (an edge crossing between the rim and the first row), and no division-point rule reaches it.
Inferred, not traced: the arm meshes δu 0.3° where main refuses, because its end lines put columns at the section's ends.

Next: the count (three cases plus the interior-row variant), then case 2 built in wording 2, then cell 5 (the end 0.38 of a step away).
