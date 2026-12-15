REOPEN TRIGGER (i) FIRED: a piece between 2^-20 and 1/16 of a step changes an outcome under State 3. Measured.

Cell: one-rim torus, tube r 0.001 (ring 1), LANE_YLO −2, with the section end 1e-2 rad (0.573°) inside the 45° division point. The rim piece is 1.273e-2 of a step (DIV2RIM, rims 5v3 and 6v3): above 2^-20 and below 1/16 = 6.25e-2.
| state | δ 1e9 | δ 1 | δ 0.1 |
|---|---|---|---|
| main | meshes (108) | meshes (108) | meshes (140) |
| State 2 (1/16, K 1024) | meshes (108) | meshes (108) | meshes (156) |
| State 3 K 1024, corrected clause | FoldedTriangle on 8v1, after 32 fold rounds | FoldedTriangle | meshes (156) |
| State 3 K 1024, old clause | FoldedTriangle | FoldedTriangle | meshes (156) |
| today's arm (run-wide) | FoldedTriangle | FoldedTriangle | meshes (156) |
- The neighbour cell (c 0.7000004167) meshes in every state.
- At tube 0.1, 0.05 and ×100 the same gap meshes, with nothing under 1e3 × the bound. Only tube 0.001 refuses. I have not swept tube 0.01 at this gap.

The first-attempt folds on 8v1 (4 mirror triangles). One is:
- B17 (−315.532°, 45°): a chord point of the section edge 13v1;
- N10 (−270°, 45°): a lattice node;
- B32 (−315°, 90°): the division point on rim 5v3. The rim's end B1 is at −315.573°, 1e-2 rad from it.

Its numbers: |n| = 2.26e-3, bound 1.38e-15; dot −1.44e-3 at B17 and N10, −2.25e-3 at B32. So this is a GENUINE reversed triangle, not a rounding one, wound against the face by about 40% of |n|.

Inferred: on the thin tube the chart is very anisotropic (a 45° column step on the ring against a 1 mm tube). The node 45° away in u, the section point and the division point beside the end form a triangle across the tube's top that turns past square. The centre cure does not converge (32 rounds).
- Main has no division point there; its rim chords come from the chord pass, so it never makes this triangle.
- State 2 drops the division point (within 1/16 of the step), and the end serves.

So the sixteenth does something the fraction does not, on a real body (thin tube 0.001, end 0.57° off a division point).

The rest of the regression sweep under the corrected clause:
- r 0.1 at δ 1e9, 1 and 0.1; ×100, r 0.05 and r 0.001 at δ 1e9; g from 1e-16 m up to 7.85e-2 m, both sides: every other cell meshes.
- No cell other than this one has a triangle under 1e3 × the bound, and none takes a round.
- Main meshes every cell of the r 0.1 sweep.

Notched pipe: both rows (a_pipe_notched_on_its_seam_meshes_at_every_delta, which runs δ 5e-3, 1e-3 and 2e-4, and a_notched_or_holed_pipe_wall_meshes) PASS under the corrected clause and on main. The seam row drops 1 division point per run.

Controls under the corrected clause: all 100 mesh with no round. 55 runs have a different index hash from the old-clause State 3 at equal triangle counts. I am re-running the old clause with the canonical (order-free) hash to tell renumbering from geometry.
