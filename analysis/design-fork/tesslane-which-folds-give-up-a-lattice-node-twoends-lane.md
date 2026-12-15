DECIDING CELL 3, the two-ends cell: main and State 3 K 1024 are in; State 3 K 16, State 2 and today's arm are still running. Measured.

The cell: the one-rim torus less a brick, its face at x = c = cos 67.5°, turned about z through (c, 0, 0) so the top and bottom circles end g apart round the turn. The ends sit at 67.5° and 292.5°, mid-way between division points (n = 8). There is no division point near either end. Faces 5v1 and 8v1 both hold both rims, rims 5v3 and 6v3.
- Tube 0.1: g = 1e-16, 1e-15, 1.5 A, 2 A, 2.5 A, 1e-14, 1e-13, 1e-12 and 1e-11 m.
- Tubes 0.005 and 0.001: g = 0.99 and 1.01 × 2^-20 of the step (7.42e-7 m and 7.56e-7 m on the radius-1 rim).
- δ 1e9 and 1. At g = 1e-10 (tube 0.1) the boolean refuses the turned brick; my scratch reports it as "boolean panics". That is the CurvedBooleanUnsupported refusal kind I saw before, though I have not checked the text for this cell.

Measured:
- main: every cell meshes (92 triangles). No triangle under 1e3 × the bound.
  - Main also lays the other rim's end as a point on each rim (for example B24 at u 1.1780972450966725 beside the rim's own end B0 at 1.1780972450961722, at g 1e-12). So the two ends' lines already meet on main. Nothing there reads near 1, because the third corner is a section chord point far off.
- State 3 K 1024: every cell meshes (108 triangles) at both δ, with no round and nothing under 1e3.
  - From g ≥ 1e-15 up to 0.99 × 2^-20 of the step, the two ends are ONE line (DIV2MERGE logged).
  - At 1.01 × 2^-20 they are two lines: the rim keeps a piece of 9.63e-7 steps (112 triangles), and its least dot is still above 1e3.
- The stand-off case you asked for, under State 3 at the largest merged gap (0.99 × 2^-20 of the step = 7.415e-7 rad between the ends):
  - tube 0.005: meshes, no round, no triangle under 1e3 × the bound;
  - tube 0.001: the same.
  - So the end that stands off the merged line by nearly the whole fraction reads at least 1e3 × the bound.

The merged line against the end, bit for bit (tube 0.005, 0.99 frac, State 3 K 1024):
- On 5v1 the one line is u = 1.178096874334186e0. The rim 6v3's own end B0 there has urad 1.178096874334186e0, the same bits. The other rim's end B1, 1.178097615858102e0, is served on its own rim (5v3), and the line does not pass through it.
- On 8v1: B0 = 1.178096874334186e0, also the same bits as the line.
- B1 on 8v1 reads 1.1780976158581018e0, one ulp from 5v1's 1.178097615858102e0 (the two faces' charts). It is not a line, so it does not matter here.
- In this cell both faces own both ends, so no face owns neither. The "lesser coordinate" branch therefore never ran here. The code takes the first owned member, which here is the lesser, and the lesser on any face that owns neither. Unchecked on a body with such a face.

Next: the tangent cell under State 2 and State 3 (running), then the remaining states of this cell.
