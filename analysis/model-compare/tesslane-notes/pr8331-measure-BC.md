PR 8331 measurements B and C, stopped at the 40-minute bound: no body reaches landing's Some(apex) on this head as far as measured. Nothing pushed; the head stays frozen at 91d8b9a9f2.

B (landing answering None always):
- 144-cell grid, ε 1e-12: identical to the head by construction. The mutant differs from the head only where landing answers non-None, and the head's grid run (taken at 91d8b9a9f2 with the landing log on) logged none: every cell's landing answered None. So nothing refuses, mints a second copy or changes.
- mesh at ε 1e-12 with the mutant: NOT run (about 40 minutes at two jobs; over the bound).

C (any body reaching Some(apex) on this head):
- mesh whole at ε 1e-9, slow set in, landing logged: 627 rows passed. No Some(apex), stray or two-apex outside join::tests.
- Three slow rows (spline_section_trims::a_thin_rod_by_a_balls_pole_meshes, a_thin_rod_round_a_balls_pole_meshes, quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale) were killed by my 590-second call limit (SIGTERM), not red. They are unread for C, though measurement A covers the rod cell's mechanism.
- NOT taken: mesh at ε 1e-6 and 1e-12, and sweep's meshing modules at any ε, after the merge.

So, as far as measured, on this head the landing is reached by the unit rows alone. The one body that reached it before the merge (the rod cap) is now cured upstream by the fold read, which flags the through-axis pole triangle (18, 0, 12) before the join sees it.
