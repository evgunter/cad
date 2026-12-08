TESSLANE pieces-a-turn traces: report. Branch tesslane/pieces-a-turn-traces @ 0e7768fd6 (off main eaeb695ce), tracker files only, lint ok. Row section "## Traces (2026-12-08)" with one subsection per trace. Issue filed: work/tesslane/a-shallow-frustum-walks-into-a-fold.md.

FALSIFIER FIRST
- The forced walked cylinder (trace 2) did NOT falsify the designers. It folds at N = 4 and not at N = 5, with the threshold exactly at a quarter turn: reach 91° and 107° fold (raised by walk_face), 88° and 84.75° mesh.
- "5 is expected" IS falsified on other ground. At N = 5 a NATURAL body refuses with no test switch: a torus (R 1, r 0.25) less the box x >= 0.5 (join.rs's less_box(revolved(torus))) refuses FoldedTriangle on face 5v1 at δ 1e9 and δ 1. δ 0.3 and 0.1 mesh.
  - Raising site: the chart arm's fold cure. TrimmedFace::attempt ran 31 rounds and added 62 points, then the 32nd attempt met UnresolvedWinding, which mid_cure renamed FoldedTriangle.
  - At N = 6 and N = 8 the same face takes ZERO fold rounds at all four δ.
  - The first folds have a side on the tube's top rim (v = π/2), 80° wide in u. The cure's points walk onto that side (to within 1e-14) and never clear it.
  - Under the rule "a refusal the lane cannot cure", this holds N above 5. Its width is not derived.
- Two corrections to the row/brief:
  (a) join::tests::every_lane_reads_the_pieces_of_its_split's N = 5 refusal (face 5v1) is the torus less a box, NOT the bored ball.
  (b) It is not the switch's doing. A scratch test with plain tessellate reproduces it at N = 5. So "the natural refusals begin at 4" is wrong.

1. RAISING SITES (all instrumented on a local worktree, nothing committed)
- N = 4, bored ball, δ 3 (both split_rulings rows): raised by join::held, NOT walk_face.
  - The face is 3v1, the ball's TORUS face (ring 2, 1.05), meshed on the chart arm with 0 fold rounds.
  - The walked bore (4v1) laid 4 quarter-turn pieces matched on both rims and did not fold.
  - The census split 5 torus sides at their feet on the inner equator, v = π (two of those sides are quarter-turn diagonals). Two pieces fold, e.g. chart corners (π, 2.832), (3π/4, π), (π/2, π). Corner dots against outward: −0.50, −0.50, +0.06. Their parents read +0.67 at every corner (numpy, from the traced chart points). Reach in azimuth: a quarter turn.
- N = 5: see the falsifier above (mid_cure, torus less a box).

2. FORCED WALKED CYLINDER
- Built with Body::split_edge on the rims of a revolved tube (a public door; I found no boolean that puts rim vertices at chosen azimuths).
- 4 configurations × δ {1e9, 1}, all as tabled in the row. N = 4 folds iff reach > 90°. N = 5 meshes all of them.

3. walkable AND SHALLOW FRUSTUMS: a defect at N = 8, filed
- walkable reads no half-angle and no rim ratio.
- NATURAL reproduction, no split: revolve the polygon (0.5,0), (0.95,0), (1,0.01), (1,0.5), (0.5,0.5) full turn. At N = 8 it refuses FoldedTriangle, raised by walk_face, at δ 0.0728 and 0.075. δ 0.065, 0.07 and 0.08 mesh; a 40-point δ sweep found only 0.0728.
- The large rim takes 9 chords of 40°, the small rim 8 of 45°. The small-rim point at 225° lies past the large rim's 200°→240° chord in the development.
- Condition (computed, not run): r1/r2 > cos(w·sinα/2), here w > 37.1°. It goes to 0 as r1/r2 → 1, so no N cures it.
- This is not the brief's short-chord shape. A split_edge witness of the short-chord shape also folds at N = 8 (δ 1e9 and 0.1).
- Existing rows checked and they are not this class: a-ruling-split-a-hair..., a-needle-funnel...

4. FOLD-CURE COST (mesh --profile ci, 495 rows, debug; per chart-face meshing)
- N = 8: 0 red; 1008 meshings; 12 take any round; rounds 1 (×4), 2 (×6), 5 (×2); max 5 rounds / 18 points.
- N = 6: 13 red (the known count/volume rows); 896 meshings; the identical 12 with the identical rounds.
- N = 5: 14 red; 892 meshings; the same 12, PLUS one at 31 rounds / 62 points (the torus less a box, refused).
- Nothing creeps toward the budget of 32 at 6. One face exhausts it at 5 and takes no round at 8.

5. POLE-CIRCLE MAP (72 cells, every cell recorded)
- 24 cells (1e-5 from the pole) refuse the boolean at every N, as the row asserts.
- N = 8: all 48 others as the row expects.
- N = 6 = N = 5 cell for cell. Both add exactly the three cells 1e-7 × {a ∪ b, b ∪ a, a ∖ b} × δ 0.2: FoldedTriangle (5v1, 3v3, 5v1), raised by attempt at the end of the 32-round budget.
- That cell takes 2 rounds / 4 points at N = 8.
- The nine reds at 8 take 28, 32 and 31 rounds (750, 1937 and 866 points). The 1e-3 row's worst is 12 rounds.

Not done / caveats
- Every number is a local debug run on main eaeb695ce with PIECES_PER_TURN edited in a throwaway worktree. Nothing was hosted and the sweep suite was not repeated.
- The torus arm's binding width is not derived; nor is why a coarser pole lattice stops the cure converging.
- No PR opened. The scratch tests and instrumentation are not committed; the worktree has been removed.
