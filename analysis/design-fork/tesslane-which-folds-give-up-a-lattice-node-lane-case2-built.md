CASE 2 BUILT (wording 2, any row, trigger on the run). Probe switch LANE_C2, on top of State 3 corrected or State 2. Measured on the cells that refused or folded.

How it works:
- Two passes, because the clearance is computed inside the trimmed lane after the rims are laid.
- Pass 1 tessellates with the division as usual and records every lattice node the clearance leaves unlaid, with the boundary points inside its box, by edge, and that edge's u-range on the face.
- Pass 2 classifies each unlaid node on a division line that a rim of the face carries:
  - case 1: the edge crosses the line;
  - case 2: it meets a carrying rim (a shared vertex) without crossing;
  - case 3: it meets no carrying rim.
- Pass 2 then declines every case-2 division point for the whole run (on no rim and as no line on any face), and tessellates again.
- One re-read was enough in every cell below. Pass 2's own clearance was not re-checked for new case-2 triggers; unchecked.
- Approximation, said plainly: pass 1 finds the displacing boundary POINTS inside the box. A side that crosses the box with both its points outside it is not caught.

Results, δ 1e9 and 1 (the same at both):
| cell | before | case 2 | declined | widest rim piece |
|---|---|---|---|---|
| tube 0.001, 0.0127 step (the original refusal), State 3 | REFUSED | meshes, 108 triangles (= main), no round | the 2 mirrored points (−315° and −45°) | 1.0127 steps |
| tube 0.001, 0.03 step, State 3 | REFUSED | meshes, 108, no round | 2 | 1.030 |
| tube 0.001, 0.063 step, State 2 and State 3 | REFUSED | meshes, 108 (= main), no round; identical bytes under both | 2 | 1.063 |
| tube 0.01, 0.076 step (the middle-row shape), State 3 | 1 round | meshes, 108, no round | 2 | 1.076 |
| tube 0.01, 0.04 step, State 3 | 4 rounds | meshes, 108, no round | 2 | 1.040 |
- The trigger rows, per declined line, on the face that triggered:
  - 0.0127 step: 5v1 at v 135° and 225° (row 0, beside the rims) and v 180° (row 1). Offset of the section point from the line 0.61–0.63°, which is 10.7–11.0 tube radii.
  - 0.063 step: 8v1 at v ±45° (row 0) and 0° (row 1), offset 2.77–2.79°, about 48 tube radii.
  - 0.076 step at tube 0.01: 8v1 at v 0° only (row 1), offset 2.78°, 4.9 tube radii.
- Measured: every widest piece is 1 + the end's distance in steps, under the designer's 1.077 bound. The widest lattice gap: not logged in this run (the gap log was off).

Next: the full lists under State 3 + case 2: the gap sweep (tubes 0.001 and 0.01, dense), the tubes, the slanted cells, the 100 controls, the ci set and the pole map. Also the count (the three cases plus row index, offsets, minor radius and end distance) over the ci set, the controls and the pole map, from the same pass-2 log. Then cell 5 (the end 0.38 step away). Pass 1 doubles the run time.
