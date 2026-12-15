LANE_C3 on the sweeps, measured (the check pass and the gap log on).
- Dense gap sweep, tube 0.001: δ 1e9 54/54 mesh and δ 1e-3 54/54 mesh. 0 pass-2 rounds on all 216 face-runs.
  - LANE_REV identical canonical bytes at δ 1e9.
  - Buckets over both δ: decline 78, no_fold 96, kept 6. Check pass: 0 new declines.
  - Widest rim piece 1.0630, widest lattice gap 1.0630.
- Dense gap sweep, tube 0.01: δ 1e9 54/54 and δ 1e-3 54/54; 0 rounds; REV identical. Buckets: decline 78, no_fold 60, kept 90; check pass 0. Widest piece and gap 1.0750.
- At δ 1e-3 the SAG bound sets the step, not the cap:
  - n = 101 (tube 0.001) and 105 (tube 0.01), set by the lattice;
  - the bound turn_step(sagitta_step(1e-3, 1)) = 1.44 and 1.49 steps (the cap is about 14 steps there);
  - records: tube 0.001 no_fold 12, kept 6; tube 0.01 no_fold 6, kept 48;
  - NO decline at δ 1e-3 (no first-attempt fold touches a line); widest piece 1.000.
  - So every decline in the sweeps is at δ 1e9, under the 1.125-step cap.
- Tube sweep (gaps of 1e-3 to 6e-2 rad, both sides, δ 1e9):
| tube | meshes | pass-2 rounds | decline | no_fold | kept | widest piece |
|---|---|---|---|---|---|---|
| 0.01 | 16/16 | 0 | 14 | 42 | 24 | 1.0764 |
| 0.003 | 16/16 | 0 | 24 | 42 | 12 | 1.0624 |
| 0.001 | 16/16 | 0 | 30 | 42 | 6 | 1.0624 |
| 0.0003 | 16/16 | 0 | 42 | 36 | 0 | 1.0624 |
- (a)+(b) but not (c): 0 everywhere.

Next: the slanted cells, the two-rim body at tube 0.001 (main / corrected division / C3), the three-ε check (the refusing cell plus two controls), then items 1–6 from the records.
