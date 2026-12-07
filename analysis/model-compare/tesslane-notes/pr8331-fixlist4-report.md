PR 8331 fix list 4: done, but gate ok is RED on the final head 3f19863361 (test (kernel)): three of the branch's sweep rows hit main's PR 8579 departure refusal. Your ruling is needed; I pinned nothing on them.

THE RED. The three rows:
- spheres_crossing_off_every_edge::a_circle_beside_a_pole_builds_and_draws_but_folds_nearest_the_pole
- …::a_circle_beside_a_pole_meshes_across_the_delta_sweep_where_the_fold_cure_converges
- …::a_trimmed_face_cut_beside_its_pole_builds

All three fail at ε 1e-9 on the union of the unit ball and the r 0.01 ball whose circle passes 1e-5 rad from the pole: Escalated { Coincidence(SectorSide, Moot), margin 4.9997e-9, band (1e-9, 1e-8), predicate curve_face_departure }. They fail before any meshing.
- Cause: main's PR 8579, the same class as the tilted pair, not this branch. The branch's only geom-brep change is a bit-for-bit cached Pcurve speed reader, and the departure read uses geom::carrier_speed.
- main's own copy of the file still expects these poses to build, so main's nightly should go red on them too.
- Pinning these would mean re-designing three rows' grids (which ops refuse at 1e-5 is not measured, since each row panics at its first op). Your ruling; one line from you and I pin them the way the tilted pair is pinned.
- Every other kernel step and app job is green on this head (budget meter green, closure green).

1a. Body: the cone of base 1.2 and half angle 30° about y (apex a vertex), less and with a rod of radius 0.1 along z whose wall passes `gap` below the apex. Through the public doors, δ 2e-1, 7e-2, 2e-2, 2e-3, ε 1e-12 and 1e-9.
- gap 1e-2 (a∖b, a∪b) and 1e-4 (a∖b): every cell meshes, and landing is never called; the census splits no side.
- gap 1e-6 (both ε) and 1e-9 (ε 1e-12): GermSectionUnbuilt { Cone, Cylinder, why: Carry(March(TubeProbeSilent { rungs: 2 })) }, raised by topo's section germ march.
- gap 1e-9 at ε 1e-9: Escalated { Coincidence(VertexOnCurvedFace, Moot) }.
- A spindle sheet was not tried.

→ 1c LANDED (982b6e0382's parent).
- split reads every side's point (landing) before it cuts any. A point that is its triangle's apex refuses Triangulation (reused; it is the stray and two-apex arms' variant), so the answer cannot turn on side order. Then it cuts in order.
- flip, the landing phase and their rows are deleted.
- Rows: a_split_at_a_held_vertex_is_refused (pole and regular vertex: Triangulation, nothing cut). a_split_reads_every_side_before_it_cuts_any: both orders → Triangulation with the patch untouched; the pole side alone → FoldedTriangle. It goes red if either refusal is answered by the other.
- landing_refuses… (stray, two apexes, second half) kept.
- Text trued: join.rs's module, split and landing docs; spline_section_trims' rod doc ("the fold's cure re-lays the cap"); the closed join item (present tense: one fold round on the ε 1e-12 cap, no side handed to the join).
- Filed work/tesslane/a-split-point-on-its-own-triangles-apex-refuses-where-a-cure-is-possible.md (P3, M) with the 1a measurement and what re-opens it.
- The 1e-13 P3 row stays true: re-measured on this head at ε 1e-9, the rod cap's side (12,18)/(19,31) split point is 1.447e-13 from the pole at δ 2e-1…2e-2. At that ε the fold read does not flag the triangle.

2. Mutants, each red with the mutant and green without (lib):
- schedule: a_root_whose_count_does_not_read_is_a_leaf (mutant: `!p.count.is_finite()` dropped).
- chords: a_side_asks_infinity_of_a_piece_its_bound_does_not_read. On Side::over itself, the equator quarter's projected image read past its domain, against the arm asking (1, 0).
- trimmed: the rename lifted into mid_cure(e, fk, curing) with its invariant at the site; row mid_cure_renames_only_the_cures_own_debris (mutant: narrowing undone).
  - The sweep run of that mutant (spheres_crossing and tilted_sphere_pair at 1e-9) is inconclusive: the rows that reach a cure now die on the escalation above before meshing. tilted_sphere_pair is green.
- Also: the tilted pair at d 1e-4 unspun is added to spun_pair's refusal table at ε 1e-9 on curve_face_departure (SPLICE's item cited), stood down loudly. near_a_pole… is green at all three ε and with --features budget.

3. Numbers on 3f19863361. Yardstick, busiest edge at δ 1e-2 for d 1e-2/1e-3/1e-4/1e-5/1e-6:
- ε 1e-9: 144 / 212 / — / 344 / 412 (d 1e-4 stood down)
- ε 1e-6: 144 / 212 / 276 / 344 / — (d 1e-6 stood down)
- ε 1e-12: 144 / 212 / — / 344 / 412 (d 1e-4 stood down)

So every decade's count is read at some ε row. The decade through d 1e-4 alone is read only at ε 1e-6, which the per-PR gate runs for mesh changes and the nightly always. At 1e-9 and 1e-12 the row reads 1e-3→1e-5 as one two-decade step, bounded by twice the levels. "+64 to +68 a decade" (+68, +64, +68, +68) is true of the counts, from the 1e-6 run for the d 1e-4 decade.

The rest re-taken:
- The 1e-7 circle at ε 1e-9, under a∪b, b∪a and a∖b: FoldedTriangle at δ 5e-2, 3e-2, 2e-2, 5e-3, 2e-3, 5e-4; meshes at 2e-1, 1e-1, 7e-2, 1e-2, 1e-3, 2e-4. Unchanged.
- The rod by the pole a∖b at ε 1e-12: all 12 δ closed. 41/82 tris at 2e-1, 1e-1 and 7e-2; then 46/92, 64/128, 101/202, 171/342, 324/648, 753/1506, 1459/2918, 2824/5648, 6920/13840.
- Census and suite totals: hosted CI on the final head (red as above).

PR BODY, the join paragraph replaced by: **The join's split at a held vertex.** split reads every side's point against the vertices its patch holds before it cuts any, and refuses Triangulation where a point is a held vertex: its triangle's apex to f64 (the winding read on the halves the split would make; no ε), or one that is no corner of the side's triangles. A cure (split at the apex, mint nothing) was built and taken out: no body through a public door reaches it. On a face whose lane reads folds the triangle reads as a fold first, and the cone apex was measured (filed row). The band was measured and not taken (the needle funnel flips; red at ε 1e-6 under it). Drop the "Order", "Planar faces" and "Since main's fold-read merge" paragraphs: the read-before-cut sentence replaces Order; planar faces cut as before.

Rows filed: the cure-possible row above. HEAD 3f19863361; pushing nothing more until you rule on the three sweep rows.
