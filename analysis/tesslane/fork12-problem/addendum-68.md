# Fork 12 — addendum 68: the agreed rule on the sweeps, the remaining lists, and the tables you asked for (2026-12-15)

Data only, as the implementer reported it (measured unless it marks otherwise). "LANE_C3" is the rule of addendum 66 as built; "LANE_C2" is the wide trigger of addendum 63; "State 3 corrected" is the division without either.

One thing is open and is being traced now: on one control cell (one-rim, r 0.1, c 0.95) the mesh's bytes differ across the three ε under the division, with or without the rule; whether the boolean's body differs across ε there is not yet known. You will get the trace when it lands.

## Part 1 — the sweeps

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

## Part 2 — the remaining lists and items 1–6

The remaining LANE_C3 lists, and items 1–6 from the records. Measured unless marked.

SLANTED (tube 0.01): as before. δu 0.3° meshes (128); δu 1° and 2° refuse FoldedTriangle on 8v1 (main refuses all three). LANE_C3 makes 0 records there.
TWO-RIM BODY AT TUBE 0.001 (item 6): NOT BUILT. With the brick floor at y = 0, 1e-4, 3e-4 or −3e-4 and c from 0.5 to 0.95, the boolean refuses `CurvedPierceUnsupported { operand B, face 3v1 (torus), edge 5v1, band 1e-9/1e-8 }`, on main and under every arm.
THREE-ε (ε 1e-9, 1e-6, 1e-12), LANE_C3:
- the refusing cell (tube 0.001, 0.0127 step): identical canonical bytes at 1e-9 and 1e-12 (fedca0278c873b3f). At 1e-6 the boolean refuses the body.
- one-rim r 0.1 c 0.56: identical at all three ε.
- two-rim r 0.1 c 0.8 (δ 1e9 and 0.1): identical at all three ε.
- one-rim r 0.1 c 0.95: bytes MOVE across ε (27ec… / 6928… / 92d9…; 188 triangles each). This is not LANE_C3's doing: State 3 corrected without C3 gives the same three hashes. Main refuses this cell at all three ε (FoldedTriangle 1v7). Not traced: whether the boolean's body differs across ε here.

ITEM 1 / ITEM 4, the pieces LANE_C2 left, against the sizing. The bound is turn_step(sagitta_step(δ, ρ_rim)); the cap is 9/64 of a turn.
| cell | n (set by) | piece left by C2 | sag step | cap | bound | within? |
|---|---|---|---|---|---|---|
| r 0.1 c 0.95 δ 0.1 | 12 (lattice of 1v7, step 30°) | 1.3935 steps | 1.7228 steps | 1.6875 steps | 1.6875 (cap) | yes |
| r 0.1 c 0.85 δ 0.2 | 9 (lattice of 5v1, step 40°) | 1.2053 | 1.8435 | 1.2656 | 1.2656 (cap) | yes |
| r 0.1 c 0.58 δ 0.1 | 12 | 1.1817 | 1.7228 | 1.6875 | 1.6875 | yes |
| r 0.1 c 0.8 δ 1 (and δ 1e9 and 0.3) | 8 (step 45°) | 1.1807 | 4.0 | 1.125 | 1.125 (cap) | NO, over the cap by 0.056 step |
- So LANE_C2's declines at c 0.8 broke the cap; the others stayed inside both bounds.
- No check reads a rim piece's width after a decline. The meshes passed check_mesh and the per-triangle certificate with no correction round in pass 2; no other read exists.
- Under LANE_C3 none of these is declined (they are bucket no_fold).
- The 5 folded cells under C3: pieces 1.0127 to 1.076 steps against a bound of 1.125 (the cap; sag is infinite at δ 1e9).

ITEM 3 (what separates the 13 from the 5): the column the designers asked for is the separator, measured.
- In every one of the 13 LANE_C2-declined control runs, NO first-attempt fold touched the division line. All 40 of those case-2 records are bucket no_fold, folds_at_line 0.
- In each of the 5 folded cells, two first-attempt folds per line have the serving section point and a point on the line as corners. The corners are in my earlier message: B17 / N(−270°, 45°) / B32 and their mirrors; at 0.076, B18 / N(−270°, 0°) / N(−315°, ±45°).
- In the same 5 cells the records on the OTHER face (5v1) are case 2 with no fold at the line, also no_fold.
- Offsets do not separate them. The 13: 0–1.53° (0–0.27 tube radii), end distances 0.11–0.39 step. The 5: 0.53–2.8° (4.9–48 tube radii), end distances 0.0127–0.076.
- Measured: the tube-radius offset is large in the 5 and small in the 13. Inferred: offset over minor radius would separate this data too, but it is not the rule's test.

ITEM 2 / ITEM 5 (cases 3 and 1, from LANE_C2's records):
- Case 3 (10 records):
  - cell A r 0.05 c 0.8798 δ 0.1: face 2v5 row 0 (v 225°), edges 30v1 (offset 1.62°, 0.57 tube radii) and 13v7 (−0.16°, 0.056), end distance 0.054 step;
  - two-rim r 0.1 c 0.8 at δ 1e9, 1 and 0.3, and c 0.85 at δ 0.2: face 2v5 row 1 (v 0°), edges 9v3 and 26v1, offsets ±1.66° (0.29 tube radii) and ±0.60° (0.10), end distances 0.18 and 0.21 step.
  - None of these edges shares a vertex with a rim carrying the point. Not traced: what each edge is (section edge of the other cut face, or a loop edge of another face).
- Case 1 (28 records):
  - one-rim r 0.1 c 0.54 δ 0.1: 8v1, edges 13v1 and 18v1, offset ±0.287° (0.050 tube radii), rows 0 and 1;
  - two-rim: faces 1v7 and 2v5, edges 21v1, 23v1, 9v3, 26v1, 13v5, 24v1, 13v1, 18v1, 19v1; offsets 0 to 1.79° (0 to 0.62 tube radii); end distance 1.000 step at δ 0.1, and 0.2 elsewhere.
  - All are kept, and all mesh with no round.

Done with the lists you gave. Probe 8a4c23afb9. Waiting.
