(lattice-node-out) Items 0 to 2 of your 22:14Z list. Probe @ 3ed0b285ce.

0. MEMO, key read (TRACED in `memo.rs` and `tessellate.rs`):
- Plain `mesh::tessellate` calls `tessellate_impl(…, None)`: NO memo. Every scratch cell, control, constructed cell, pole-map run and R3 run in this fork went through plain `tessellate` (my lane_torus_cells / lane_sphere_cell and sweep's lane_pole_map), so none could be served from a memo. That covers addenda 3, 4, 7, 10, 13 and 15 and R3.
- Only ci rows that call `tessellate_with` use one (patch_memo, a few others), each with its own memo. There the key (`FaceInputs::gather`) is read AFTER my post-passes and folds each edge's chord PARAMETERS and chord-point POSITIONS. So a cut or division that changes a face's chords changes its key.
- What the key does not hold is the env-driven column rule, which is constant within one process. The one exception: under `LANE_DIV` a face's n is a property of its run, not of its own inputs. Two bit-identical faces in different runs, met by one memo, could share a patch. Inferred, not observed. No ci figure I sent rests on such a hit to my knowledge, but I have not proven none occurred in the memo rows.

1. THE COUNT, changed as you specified: n = the largest, over the run's faces, of the face's lattice count over a full turn on u at its own step after the angular cap (`AnalyticRow::axis_count(U, 2π, arm_steps(row, δ).0)`), never span/count. The old rule stays behind `LANE_DIV_SPANCOUNT`.
- Logged per rim: step, count, span, the old turn-count, and which face's lattice set n.
- Two-rim bodies at δ 1e9: n = 8 on every cell (both designers' expectation holds), set by the lattice of 1v7 or 2v5.
- The y = 0 arcs' old turn-counts were 9 to 19 (one chord over 19° to 43°), which is what inflated n before.

2. Under the corrected n, δ 1e9 and 1, removal off / signed / wide (identical outcomes across the three in every cell):
- The 10 one-rim cells: all MESH, no fold, removal or correction round.
- Two-rim tube 0.1, c 0.8 and c 0.85: MESH (138 and 142 triangles), no round.
- Two-rim tube 0.05, c 0.8 and c 0.85: FOLD, under off, signed AND wide. The designers' prediction of the fold holds. "Signed then meshes it" is refuted: signed refuses too.
  - First fold, c 0.8: N14 (−315°, 225°), a lattice node on the division column −315°; B9 (−360°, 225°), an interior chord point of the seam ruling 1v1; B5 (−327.363°, 180°), the END VERTEX of the y = 0 arc 24v1, where it meets the section edge 21v1. No lattice line passes through −327.363°: the columns are the 45° multiples.
  - c 0.85: the same triangle, B5 at −333.475°.
- Tube 0.02, c 0.617 (arc end at −50.980°): FOLDS. First fold: N17 (−90°, 225°) and N18 (−45°, 225°), two lattice nodes on division columns, and B7 (−50.980°, 180°), the y = 0 arc 13v5's end vertex. That is the designer's predicted shape: two lattice nodes and one boundary point, a fold the signed removal does not fire on (and it did not). No lattice line through −50.98°.
- Tube 0.05 c 0.877691 and tube 0.02 c 0.905403 (arc end at −22.5° from the seam, i.e. at −337.50°, mid-step): both FOLD with the same triangle shape as c 0.8 (N14 at −315°, B9 on the seam, B5 the arc's end at −337.501° / −337.500°).
- Variants (one switch, `LANE_DIV_ENDS`), removal off and signed:
  - (c) "face": each rim's end vertex is also a lattice line on its own face, and the face's other rims take a chord point there.
  - (b) "run": the same, shared across the run.
  - ALL the folding cells above MESH under both, at δ 1e9 and 1, with no round. Under (c): 182 triangles (170 at c 0.617). Under (b): 210 (198).
  - The 10 one-rim cells and the tube-0.1 two-rim cells still mesh under both, no round.
  - So the fuller rule is identified on these cells: a rim's end must be a line on its own face, with the face's other coaxial rims cut there. (c) is enough; (b) adds lines and nothing else here.
- Not yet measured: what (c)/(b) do where two ends of different rims sit within a rounding (the pipe's π/2 vertices), and the shortest piece they lay. Both need the ci run.

Next, unless you reorder: the ci set and pole map under the corrected n (plain arm, and variant c), then items 3 (origin mismatch), 4 (the seam-weld trace), 5 (`repeat_columns`) and 6 (E-res).
