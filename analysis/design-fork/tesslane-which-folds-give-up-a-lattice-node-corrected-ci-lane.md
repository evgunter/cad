CORRECTED CLAUSE (State 3 K 1024, LANE_R2C, anchored run-level clusters): ci set and pole map. Measured.

ci set (mesh, profile ci, removal off):
- 418 pass and 6 fail out of 424, the same 6 reds as the run-wide probe and the old-clause State 3.
- Against the old-clause State 3: 0 face rows change outcome or rounds, and the triangles are equal (299956 against 299956).
- Against today's main: 4 face rows differ in rounds or outcome.
  - pi6 cone and patch_memo are the known moved pins and the probe artefact.
  - m5_pr11_trimmed::a_wide_tilted_cylinder_meshes_at_every_delta 3v1: main takes correction rounds there (1 round at one δ, 3 at another); the arm takes NONE at every δ, with slightly more triangles. This is the wide tilted cylinder item: the arm removes its correction rounds.
- Triangles against main: 298272 → 299956, +0.56%.
- Rim pieces under 1/16 of a step: 61 of 1,993 rim-calls (it was 63). The SHORTEST is now 8.89e-4 of a step (it was 1.59e-11 before the rule), above 2^-20 (9.5e-7). Widest rim piece 1.000 step; widest lattice gap 1.000 step.
- Division points dropped beside an undroppable line: 7, in a_hole_in_a_concave_arcs_lens_refuses (×3), patch_memo (×2) and a_pipe_notched_on_its_seam (×2).
- Clusters with more than one member: 1,069 logged. The widest is 2.8e-16 rad, so every cluster on ci is a pair of ends one or two ulps apart; nothing wider merges.
- laid_once 21; end_served 0, since the rule now serves those as merged lines.
- Your reopen test (i), a piece between 2^-20 and 1/16 of a step costing a correction round or changing an outcome under State 3 on ci: NONE SEEN. Rounds are unchanged from the old clause, and the only change against main is the wide tilted cylinder losing its rounds.

Pole map: identical to the old-clause State 3. 39 mesh; the 9 that refuse are exactly main's pinned FoldedTriangle cells (1e-7 × δ {0.05, 0.02, 0.005} × 3 ops). Rounds against main: not yet compared.

Still running: the 100 controls (bytes against the old State 3), the regression sweep, the notched pipe (two rows, against main), and the tangent cell's State 3 K 1024 runs.
Pole map under the corrected clause against today's main, measured: all 96 face rows are identical in fold rounds, correction rounds and outcome (0 differences). The 9 pinned refusals are unchanged.
