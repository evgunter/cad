Trace 7: report. Branch tesslane/pieces-a-turn-traces @ 3d9f05019 (main merged in, tracker text only, lint ok). "### 7." is under Traces. The shallow-frustum row gains the flat ring as evidence.

7a OUTCOME FIRST: PREDICTION HOLDS.
- Body: the polygon (0.5,0), (0.95,0), (0.95,0.3), (1,0.3), (1,0.5), (0.5,0.5), revolved full turn. It has a flat annulus (face 6v1) between rims of radius 0.95 and 1.
- Swept the frustum's 40 δ plus 0.0728 and 0.075, main 72fd64ee6, N = 8: 39/42 mesh closed.
- δ 0.0728 (both copies) and 0.075 refuse Triangulation{6v1}. Raised in planar::triangulate_chart where try_add_constraint answers empty (a boundary segment crosses a constraint).
- The loops there are a 9-gon (large rim, every 40°) and an 8-gon (small rim, every 45°). Three 8-gon points lie outside the 9-gon (point-in-polygon on the traced loops): one at a chord's middle and two 5° off. 0.950 and 0.9464 against cos 20° = 0.9397.
- The counts differ at 15 other δ (71/69 down to 10/9) with no crossing and no refusal. An n-chord rim of radius 1 reaches inside 0.95 only for n <= 9.
- Filed as evidence on a-shallow-frustum-walks-into-a-fold (same boundary; the walk reads it as a fold, the planar lane as a crossing). Not a separate row.

7b (N = 5, torus R 1 r 0.25 less x >= 0.5, sweep's torus helper, inner face 5v1), measured:
- u window 50.34° to 309.66° (span 259.31°). axis_count gives 4 columns; repeat_columns leaves 4; width 64.83°. Interior nodes at 115.17°, 180°, 244.83°.
- Rim points at 60°, 140°, 220°, 300° (chord middles 100°, 180°, 260°). Lattice rows at v 150° and 210°.
- So the outer nodes are 15.17° off, not 14.1° and not 25.2°.
- CORRECTION to my trace 6: "25.2° off" was my arithmetic slip. −115.2° against the middle −100° is 15.2°, and ρ·cos φ = 0.756 < 0.766. Fixed in the row. The 6/6 agreement of the projected fold test was computed from the chart points and stands.
- Why 50.34° and not 48.2°: the window is the trim polygon's u extent, not the curve's. The section curve's least u (48.19°, at v 180°, ρ 0.75) falls between chord points. Its polygon points stand at v 150° and 210° (ρ 0.7835), and acos(0.5/0.7835) = 50.35°.

7c (frustum, δ 0.0728), computed from the walk's traced polygon:
- Small-rim points 135°, 180°, 225° lie past large-rim chords in the development: 0.95·cos(0.981·φ) of 0.9465, 0.950, 0.9465 against 0.9420. Three folds.
- 90° and 270° (φ 10°, 0.936) do not, nor does 315° (15° off).
- walk_face raises only the first (225°, chord 200°→240°); the other two are computed.
- Other faces: the outer cylinder (5v1) and the bore (3v1) entered the walk, and both annuli entered the planar lane (4v1 with loops 9/8, 7v1 with 8/8). None raised an instrumented refusal before the call returned on the cone's fold. Whether each would have completed is not read.

Caveats: local debug runs only; scratch tests and instrumentation not committed; worktree removed.
