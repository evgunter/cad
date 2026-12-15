Case 2 (probe 1a85137eed) on both sweeps, with the check pass and the gap log. Measured. Pass-2 rounds come from the middle of each face's three fold-log rows (pass 1, pass 2, check).
- Dense gap sweep, tube 0.001 (2e-3 to 0.25 of a step, both sides, δ 1e9): 54/54 mesh. Pass 2 takes NO fold or correction round on any face. Pass 1 was the refusing and folding band.
  - With LANE_REV, the canonical bytes are identical on all 54.
  - Check pass: 0 new triggers.
  - Widest rim piece 1.0630 steps; widest lattice gap 1.0630.
- Dense gap sweep, tube 0.01: 54/54 mesh, no round in pass 2. LANE_REV identical on all 54. 0 new triggers. Widest rim piece and lattice gap 1.0750.
- Tube sweep (gaps of 1e-3 to 6e-2 rad, both sides):
| tube | meshes | pass-2 rounds | new triggers | widest rim piece |
|---|---|---|---|---|
| 0.01 | 16/16 | 0 | 0 | 1.0764 |
| 0.003 | 16/16 | 0 | 0 | 1.0624 |
| 0.001 | 16/16 | 0 | 0 | 1.0624 |
| 0.0003 | 16/16 | 0 | 0 | 1.0624 |
- Before case 2, these held refusals (tubes 0.003, 0.001 and 0.0003) and up to 23 rounds (tube 0.01). Main meshes all of them.
- The 100 controls, checked the same way: 0 pass-2 rounds on all faces.

Taken together, on this build:
- Every refusal and fold round in the thin-tube family is gone, the order is irrelevant (canonical), and no cell needed a second reading.
- On these cells the widest piece stays at most 1.0764 steps.
- The cost is on the thick-tube controls (my last message): declines where nothing folded, pieces up to 1.3935 steps (r 0.1 c 0.95 δ 0.1), and fewer triangles than State 3.

Next: the slanted cells (tube 0.01, δu 0.3°, 1° and 2°) under case 2, then cell 5.
