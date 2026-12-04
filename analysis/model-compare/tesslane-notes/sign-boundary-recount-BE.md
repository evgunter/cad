Shell-sign lane, RECOUNT parts B and E (D went ahead). Tree 520672fe92; the scratch is removed again and kept in my container (`re-signprobe.rs`, `re-hook.diff`, `re-cusp-test.diff`); nothing committed, pushed or running. Default ε, debug. Prototype of the signed read as described with A: pierces and coplanar overlaps exact; a touch confirmed by f64 winding samples.
Method for both: a mesh the first wording passed passes the signed read (its refusals are a superset, on either coordinate set), so I re-read only the 257 meshes of `mesh`'s suite the first wording did not pass on f32 or f64, by re-running the 36 tests that make them. 255 were re-read; 2 are not: two meshes of 3,680 triangles at δ 1e-2 that the first run logged from an unnamed thread (f64-only crossings, at rest).

B. THE f64-ONLY CROSSINGS: 135 of the 137 re-read (132 at rest)
| on f64, read as signed | meshes | what they are |
| fail part 2 | 50 (all at rest) | true pierces of interiors, EVERY ONE BELOW AN f64 STEP of the coordinates: depth over (largest coordinate norm × 2.2e-16) is at most 0.45, under 0.1 in 45 of the 50, median 0.011 |
| pass | 85 | touches only: an edge on an edge or a corner on a triangle, with every winding sample 1 behind and 0 in front |
On f32 all 135 pass.
By fixture (fail 2 on f64 / pass):
- `the_unit_funnel_cut_near_its_apex_meshes_at_every_delta` 9 / 28
- `round_inputs_never_refuse` 0 / 29
- `a_notched_sphere_face_meshes_on_the_sphere_row` 14 / 0 (the deepest: 4.6e-16 at coordinates 4.7)
- `a_cone_face_through_its_apex_meshes_at_every_scale_and_pose` 8 / 2
- `trimmed::collapsed_rows` (three rows) 0 / 14
- `a_needle_funnel_cut_at_its_apex_meshes_at_every_delta` 6 / 0
- `ringed_curved_faces_that_still_refuse_answer_by_cause` 5 / 0
- `a_cone_face_through_its_apex_meshes_on_the_cone_row` 1 / 4
- `a_cone_face_bounded_by_a_section_ellipse_meshes_on_the_cone_row` 4 / 0
- `a_cone_face_met_on_its_axis_meshes_at_every_delta` 2 / 0; `a_cone_wall_holding_a_ring_meshes_on_the_cone_row` 1 / 0
- `a_walked_face_whose_neighbour_holds_both_rims...` 0 / 3 (not at rest); and one each, all passing: `issue555_subfloor_cap`, `d9_mesh_goldens`, `m7_nurbs_trimmed::delta_pair...`, `probe_review::z1...`, `r2_annular_cap_with_subfloor_noise` (the 1e-45 fixture: a touch under this read).
So the cause is one: fan triangles at an apex, a pole or a collapsed side that share a corner and lie within rounding of one plane interpenetrate by a fraction of the last bit of their f64 coordinates. An exact read of the f64 positions refuses 50 at-rest meshes for that and nothing else; narrowing to f32 removes every one. My earlier guess that all 137 were of the 1e-45 kind was wrong for 85 of them: those are touches.

E. WHOLE-SUITE TOTALS, both wordings (per solid; at rest in brackets)
| instrument | meshes | first wording f32 | signed f32 | signed f64 | sign check |
| mesh | 13,528 | 120 (6) | 65 (1): 28 part 2, 37 part 3 | 98 (51): 65 part 2, 33 part 3 | 41 (0) |
| stl | 500 | 4 (4) | 4 (4), part 2 | 4 (4) | 3 (3) |
| tour | 96 | 0 | 0 | 0 | 0 |
| wild | 7 | 0 | 0 | 0 | 0 |
| built for item 4: 3 cusp bodies, 21 meshes | | 21 (21) | 0 | 0 | 0 |
No mesh fails part 1 (edge balance) anywhere, on either coordinate set.
Signed f32, what the 69 are: at rest, the thin-walled rod at 4 δ and the crossing rods at δ 0.5 (all part 2). Not at rest: the 31 reverted bodies and the 2 hand-built lens meshes (part 3; the sign check's 33), the 14 split-ball cells (part 2; 8 of them the sign check's), and 17 split cone bodies of `split_rulings` that fail ON f32 ONLY (13 part 2: pierces of depth 1e-7 to 6e-6 at the f32 step of their coordinates, or winding 2 at samples; 4 part 3: opposite coplanar triangles after narrowing).
The first wording's other 55 f32 refusals in `mesh` now pass: 5 at rest (the touch ×3, the collapsed cone ×2) and 50 split cone bodies not at rest (collapsed triangles and even-count edges).

ITEM 2 AGAIN, read as signed on f32
| | sign passes, read refuses | of those at rest | read passes, sign refuses |
| mesh | 24 | 1 (crossing rods, δ 0.5) | 0 |
| stl | 1 | 1 (thin-walled rod, δ 0.03) | 0 |
| tour, wild, the cusp bodies | 0 | 0 | 0 |
Everything the sign check refuses, the signed read refuses. The two at-rest meshes it adds are true crossings a finer δ cures. On f32 it refuses no at-rest mesh for a cause δ does not cure; on f64 it would refuse 50.

LIMITS OF THIS RECOUNT: the touch verdicts rest on f64 winding samples at 10 points a triangle and at most 300 triangles a mesh, not on an exact read; a pierce is counted as failing part 2 without asking whether the fan around it closes up again; sweep's suite not run; 2 meshes not re-read.
