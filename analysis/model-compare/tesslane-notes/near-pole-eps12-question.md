near-pole-circle: before the push, a ruling on one ε 1e-12 red. Everything else on the list is built or measured, and the rest of the pre-push list runs while you decide.

**The red.** `mesh`'s `spline_section_trims::a_thin_rod_by_a_balls_pole_meshes` (PR 8033's row, rod gap 1e-2), A ∖ B at δ 2e-2, ε 1e-12 only. It fails on this head (main merged at `ef8ec2442a`) and passes on that main alone. The refusal is `UnresolvedWinding` on the ball's cap face, raised where the patches join (`tessellate.rs`, after `join::split`), not by the trimmed lane's own check. The triangle is:
- the ball's pole vertex `(0, 0.3, 0)`;
- a second vertex 4.8e-16 from the pole, a distinct mesh vertex;
- a chord point at y 0.29.
**What is established:**
- The fold budget is not involved: it is the same at 6 and at 32, and no fold round runs on that face.
- No schedule piece on any edge is small: the smallest is 0.13 of its span.
- So the graded chord counts change the cap's boundary, and the triangulation then puts a second vertex within rounding of the pole, which the join reads as a sliver.
**What is not established:** whether that vertex is a pole copy or the join's split point. At ε 1e-9 and 1e-6 the row passes.

**Options:**
- (1) **[recommended]** Pin that one cell at ε 1e-12 to `UnresolvedWinding`, with a stand-down that says what is not asserted and goes red once it meshes. File a TESSLANE issue with the pose and the triangle, and push.
- (2) I take about an hour more to find which vertex it is and whether a drop of a two-pole-corner triangle at the join cures it, then push.

**The other ε 1e-12 reds are main's.** On main alone and here alike, at ε 1e-12: `perf1_torus_sizing::torus_sizing_sweep…`, the two `d9_mesh_goldens` rows, and `sweep`'s `spheres_crossing_off_every_edge::the_plain_witness_builds_its_seam_crossing_at_the_interval_scalar`.

**Status on main merged** (PR 8033 and PR 7615 are in):
- `mesh` 614/614 at ε 1e-9, slow set in.
- `sweep`'s 72 meshing modules: 688/693. The same five fail on main alone.
- ε 1e-6: `mesh` 614/614 after one stand-down (the rod a millionth short is inside the band there). The touched `sweep` files are 30/30.
- The beside-a-pole map moved with PR 7615. At 1e-7, nine cells fold (δ 5e-2, 2e-2 and 5e-3 under each op) and fifteen mesh. The longest converging cell takes 12 rounds, so the budget is still 32.
- `PIECE_SLACK` is retired: dropping it moves 25 chords of 21.3 million and costs 4 % more asks, so a finished search is now the least dyadic partition.
