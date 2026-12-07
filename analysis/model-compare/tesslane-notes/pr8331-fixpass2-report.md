PR 8331 join pole-split fix: done. Frozen head 828def5e06, hosted gate ok green (closure green too). Fix: the split lands on a held apex, by the winding read's own test, not the band.

HEAD: 828def5e06 (tesslane/near-pole-circle). Hosted run on it: gate ok success; test (kernel), test (app), lint, budget meter, merge ref, closure all green. This pass's commits: a395bf95ec (fix and rows), 54da66f1f0 (row closed), ccb402c421 (rule moved from the band to the winding read), 81d04091ff (sweep finding filed), plus two merges of main (1755e3ee18: mesh README conflict; 828def5e06: nextest slow-set line conflict). Main's new commits touch no mesh file.

1. MEASURED (release, ε 1e-12, A∖B). Same as the reviewer: Err at δ 2e-1, 1e-1, 7e-2, 2e-2; Ok at the other eight (5e-2: 92 triangles … 2e-4: 13840). It is the row's mechanism at all four cells:
- The side is (12,18) at the three coarse δ and (19,31) at 2e-2, with identical ends: (−1.4907e-11, 0.29, −0.0768) and (1.4906e-11, 0.29, 0.0768). Chart u: 1.57079632699 and 4.71238898058, 1.2e-14 short of half a turn, so point_at's range test passes.
- Straight midpoint (−4.835e-16, 0.29, −6.9e-18); foot (−4.846e-16, 0.3, −7.0e-18). Nearest held vertex: the pole, id 0, 4.85e-16 away. It is the apex of one of the side's two triangles.
- Unresolved piece: (end, split point, pole), height 4.846e-16, allowance 5.3e-16.
- Census: the side is both overused (the rod wall 6v3 has it inside too) and paired.
- At 5e-2 and 3e-2 no side crosses the axis.

2. FIX: split at the held apex, mint nothing (join::landing, join::flip). The other triangle's two halves are the split's pieces with the apex as the split point. The apex triangle's halves would hold the apex twice, so they are dropped; the result is the quad's other diagonal.
- Why split at the vertex rather than leave the side: the census asked that the side leave the patch with a point of the face's surface between its ends. The flip does exactly that, and its pieces are held like every other piece (certificate, fold, winding).
- RULE: the split lands on the apex where a half of either triangle on the minted point fails validate::resolved_normal. That read takes no ε.
- BAND rejected, on measurement. I implemented the band first. It is a classifying ε read, and it flips in the tree: reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta has a split point 3.37e-10 from a held apex (one vertex at ε 1e-9, two at 1e-12). Under the band rule that row went red at ε 1e-6, and the inventory pin (the_eps_inventory_is_pinned) moved. With the winding-read rule the inventory is unchanged.
- Refusals (Triangulation): halves of both triangles unwound, or the split point within the rounding allowance of a held vertex that is no corner of the side's triangles.
- Non-singular held vertex: possible. A held vertex at the foot is the apex of a triangle whose plane holds the surface normal there, i.e. a triangle standing across the surface (fold dot zero but for rounding). The lane emits one at the pole because the chart spreads the pole over a row. No natural body in the suites does it at a regular vertex. The unit row covers both cases.

3. WHY ε 1e-9 AND 1e-6 MESH:
- ε 1e-9: the same side is laid at the same four δ. Its ends sit 2.65e-9 off the axis, so the split point lands 1.45e-13 from the pole. The pieces are 270 times the allowance high and wind: not luck of rounding, but a second pole inside ε. Under the winding rule it still mints. That is the cost of not taking the band.
- ε 1e-6: the side is never laid.

4. ROWS:
- join::tests::a_split_at_a_held_vertex_mints_no_second_copy: pole apex (the cell's chart points), regular sphere vertex at the foot, and the no-apex refusal. Red without the fix (a sixth position is appended). 0.01–0.05 s.
- spline_section_trims: the pin and every_op_meshes_but are gone; at ε 1e-12 the rod row also reads δ 2e-1, 1e-1 and 7e-2, every op, with the file's battery. Already in the slow set; 457 s at 1e-12 (the toml note says 458).

5. WHAT MOVED (release, profile ci --ignore-default-filter, final code). I logged every landing hit, since a None answer runs the old code path unchanged.
- mesh ε 1e-9: 621/621. mesh ε 1e-6: 621/621.
- mesh ε 1e-12: 620/621. The one red is perf1_torus_sizing::torus_sizing_sweep…, which the PR body records as red on main alone. Six rows were OOM-killed at 4 jobs and passed one job at a time: two_rods_crossing (1217 s), the three spline_section_trims ball/cone rows, reach_probes sphere-face, chords near-apex. The d9 goldens now pass.
- sweep's 66 meshing modules: ε 1e-6 655/659, ε 1e-12 651/659. Every red is a boolean-side refusal (TiedVertexUnread, Escalated, Uncertified, operand order, one pinned escalation). The prior pass listed four of them, and spheres_crossing…plain_witness is red on main at 1e-12. The landing log is empty in both sweep runs, so the join ran the old path there.
- The split lands on an apex ONLY at the four rod cells at ε 1e-12. No natural body at 1e-9 or 1e-6. No pinned count moved.

7. SWEEP. Pattern: positions/interior/points.push( in mesh/src production code. Second pass: .extend(, collect::<Vec<Point3>>.
- join::cut and the join's planar branch: fixed, same rule on both.
- chords pass, chord points at schedule params: probe against every body vertex over all the runs above. One true duplicate, filed: work/tesslane/a-chord-point-lands-on-a-body-vertex-at-a-held-pierce.md (P3). sweep a_pierce_held_in_a_curved_face, δ 1e-4: a chord point 4.6e-16 from body vertices 1/6/7 at the pierce point; allowance 3.7e-15; the row passes. Not established whether one patch holds both. The winding_rows frustum fixtures are within ε but distinct at f64, by design.
- Trimmed lane, fold-cure and correction inserts: a chart-equal duplicate refuses (insert_points). A probe of every interior point against the polygon's points within 1e-9 over mesh at ε 1e-9: one hit only, trimmed::tests::a_lattice_laid_without_clearance…, a unit row whose subject that is.
- curved (rectangle lane) grid and correction points: refuse at an existing CDT vertex. Argued, not probed.
- tessellate (body vertices) and correction's Pass queue: not constructed points.
- BLIND SPOT: identity by chart ≠ identity in 3-D (a singular row or a seam). Probed for the join, the chord pass and the trimmed lane; NOT for the rectangle lane, and the trimmed lane only at ε 1e-9. Outside mesh (topo's minted vertices) not swept.

6. ROW: the-join-splits-a-side-through-a-pole-at-the-pole-vertex.md is closed (Measured at every cell, Pinned: nothing, Closed). log.md untouched. Filed: the chord-point row above.

PR BODY PARAGRAPHS
(a) "What still refuses": delete the line "At ε 1e-12: one cell of spline_section_trims' rod by the pole (below)."
(b) "The ε rows", ε 1e-12 leg: replace the bullet "One cell fails that main meshes: …" with:
  - The rod by the pole (spline_section_trims::a_thin_rod_by_a_balls_pole_meshes), A ∖ B, refused UnresolvedWinding at δ 2e-1, 1e-1, 7e-2 and 2e-2 on the first fix pass, where main meshes all twelve δ. One mechanism at all four. The graded schedule puts two section chord points 1.5e-11 either side of the ball's pole axis, and the cap joins them by a side through the axis whose triangle has the pole vertex as its third corner. PR 7573's join split that side at the foot of its midpoint, the pole, and minted a point 4.8e-16 from the pole vertex, leaving a piece f64 cannot wind. Fixed here ("The join's split at a held vertex"): all twelve δ mesh at ε 1e-12, and the three coarse δ join the row's grid there. Filed and closed in this PR: work/tesslane/the-join-splits-a-side-through-a-pole-at-the-pole-vertex.md.
(c) New subsection after "What changed", "The join's split at a held vertex": the full text is in my scratch file pr-paragraphs.md. It is items 2 and 3 above in PR prose, plus: under the band rule the needle funnel row went red at ε 1e-6.
(d) "Rows": add the join unit row and the rod row's change (item 4).
(e) "Suites": replace with item 5's numbers. Hosted: 828def5e06 gate ok.
