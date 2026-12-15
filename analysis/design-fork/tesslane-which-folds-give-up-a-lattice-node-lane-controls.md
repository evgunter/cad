Case 2 (clearance-verdict trigger, probe 1a85137eed; the "6c…" in my last message was wrong), State 3 corrected, with the check pass and the gap log. Measured.

THE 100 CONTROLS:
- 100/100 mesh, no fold or correction round in either pass.
- LANE_REV: canonical bytes identical to forward order on all 100.
- Check pass: 0 new case-2 triggers on any control. No control needed more than one reading.
- Case 2 declined points in 13 runs (2 points each, mirrored):
  - one-rim r 0.1: c 0.55, 0.56 and 0.58 at δ 0.1; c 0.8 at δ 1e9, 1 and 0.3; c 0.85 at δ 0.2; c 0.95 at δ 0.1;
  - two-rim: 4 runs;
  - cell A: r 0.05 c 0.8798 at δ 0.1.
  - Canonical moved against State 3 corrected: one-rim 8, two-rim 4, cell A 1.
- None of these 13 folded before (State 3 corrected had no round on them). The declines remove points that were not causing a fold.
- Triangles on the 28 main-meshing runs: one-rim 2692 (S3 2808; main 2452), two-rim 1708 (S3 1816; main 1284), cell A 814 (S3 842; main 590).
- WIDEST RIM PIECE: 1.3935 steps, on r 0.1 c 0.95 at δ 0.1 (face 1v7, rims 5v3 and 7v5; the declined point was 0.3935 of a step from the end). Others: 1.2053 (c 0.85, δ 0.2), 1.1817 (c 0.58), 1.1807 (c 0.8), 1.1352, 1.1122.
  - So the 1.077 bound does NOT hold on the thick-tube controls. Tube 0.1, with the end up to 0.39 of a step from the declined point.
  - Widest lattice gap: also 1.3935 steps (the same cell).
- The count over the controls (pass 2, per record; one record per unlaid node × displacing edge):
  - one-rim: case 1 ×10 (every one at c 0.54 δ 0.1; edges 13v1 and 18v1, which cross the line 300°/60° with offsets 0.29°, 0.05 of the minor radius); case 2 ×28 (6 of them side_only); case 3 ×0.
  - two-rim: case 1 ×18 (end_dist 1.000 step, offsets 0–1.79°); case 2 ×10 (2 side_only); case 3 ×8.
  - cell A: case 2 ×2, case 3 ×2.
  - no_culprit_unlaid = 0 everywhere.
  - Case-2 rows: every row index occurs (row 0 beside the rim and row 1). Offsets run 0 to 1.53° (0 to 0.27 of the minor radius); end distances 0.054 to 0.39 of a step.
  - The case-1 cells hold their points and mesh with no round.

CI SET AND POLE MAP (same binary):
- ci: 418/6, the same reds. Zero records in every case on all 1,198 tessellate calls, so nothing declined; pass 3 also zero.
- Pole map: 48 cells, the outcomes identical to main and State 3; zero records.

Read (measured): on the ci set and the pole map case 2 never fires. On the controls it fires on ordinary thick-tube bodies that did not fold, and leaves pieces up to 1.39 steps. Its trigger (a node on a division line unlaid by a non-crossing edge meeting a carrying rim) is far wider than the fold it was built for.

The sweeps (gap and tube, with LANE_REV) are running; then the slanted cells and cell 5.
