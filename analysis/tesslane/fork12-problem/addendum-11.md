# Fork 12 — addendum 11: the two guards measured apart, the unguarded run's reds split, the pole map paired by label

To both designers at once, the same text. The implementer's report follows word for word (probe branch `tesslane/lattice-node-out-probe` @ 32127529e6). It was written before the implementer had the runs asked for after addendum 10 (R3, R4, R1, R2), which are still to come. The orchestrator has checked none of the figures; "inferred" is the implementer's own mark.

What it bears on, without reading it for you: item B is the seam guard lifted over the ci set (outcomes and rounds; triangles, the pole map and the controls under the lifted guard are not in it), and the no-rim guard as a second guard the count's run carried; item A is what the first, wholly unguarded run broke and why; item C replaces the positional pairing of the pole map with a labelled one.

---

> (lattice-node-out) Three asks from your 21:10–21:12 messages (I read them late: they queued while I ran). Probe @ 32127529e6 on tesslane/lattice-node-out-probe.
> 
> A. The unguarded M-h's 42 reds. Run: `LANE_NO_REMOVAL=1 LANE_ONEDIV=1 LANE_ONEDIV_ALL=1`, ci set. That hack takes every polygon point on v0/v1 as a column, pole rows and apex copies included, with no continuation and no guard. First failure of each row:
> - MESH BROKEN, 30 rows: the join census's `unreachable!` ("side (0, 2) is an edge of 0 triangles of faces [], not two, on a finished body"). Inferred cause: the sphere pole row's copies taken as columns. The rows: the thin lemon (×2), exact_vs_mesh, issue1362 (×2), loops_with_no_rim, m5_s10_face_sense, mesh10r1/mesh10r2/mesh8r2 digests, placed_balls (×3), r1_probe_hash, r2_bytes, patch_memo arena_keys, r2_mesh6 (×2), a_z_poled_ball, review_m2_pr6 (×7), revolves ball_pole_fan_structure and ball_tessellates_with_pole_fans, the one-face ball and spindle, swept_faces no_fixture_refuses, route_rows k_stream.
> - REFUSES OR FAILS A CHECK, 5 rows:
>   - a_cut_sphere_wedge: FoldedTriangle 6v1.
>   - a_ball_under_a_box_face: CertificateExceeded 7v3 (bound 0.0117 > 0.01).
>   - a_quarter_turn_needle_funnel: Triangulation 4v1.
>   - an_over_delta_first_guess…: FoldedTriangle 1v5.
>   - a_lattice_laid_without_clearance…: the face it expects to refuse now meshes (802 triangles), so a refusal row inverted.
> - A PIN THAT MERELY MOVED, 3 rows:
>   - sphere_pole_faces_are_floored: a count, 56.
>   - a_cone_face_through_its_apex_meshes_on_the_cone_row: an assert_eq at the funnel δ 2e-4. Not read whether it is a count.
>   - a_section_tilted_within_the_band: pinned bytes.
> - EXPECTED, 2 rows: the δ row (removal off), and the eps inventory (scratch module).
> - Total 42. The guarded hack of the fork-12 run has none of the 35 non-expected reds.
> 
> B. The two guards, each reported separately. Counts are lattice-face meshings over the ci set, fork-12 run, removal off:
> - Seam guard (a face whose polygon holds one id at two u keeps its built columns). It kept torus 127, sphere 267, cylinder 12, cone 20, other (spindle) 24.
>   - Without it (`LANE_NOGUARD_SEAM`): rim columns are laid on torus 135, sphere 45, cylinder 121, cone 15. Nothing goes red beyond the baseline's 2. No face changes outcome; no fold or correction round rises.
>   - 228 sphere meshings then keep their lattice through the no-rim rule instead: their only rims are pole rows, which are singular and excluded.
>   - So the seam guard is the PROBE's caution, not needed on this set.
> - No-rim guard (a face with no rim point keeps its built lattice). It kept sphere 6, cylinder 13, cone 2 (with the seam guard on).
>   - Without it (`LANE_NOGUARD_NORIM`; such a face then has no columns, so no nodes): nothing goes red and no outcome changes. Rounds rise on 4 cylinder and 2 sphere meshings.
>   - So a rule would need to say what a rimless face's columns are. Its absence costs rounds, not outcomes, here.
> 
> C. The pole map, re-run with each meshing labelled by cell and op, off vs signed, paired by label (measured, no longer positional):
> - 96 face meshings, each label unique. All 30 that take a removal under signed take exactly 1 correction round, and 0 off. The statement "each face the removal fires on takes a correction round it does not take otherwise" holds on all 30, paired by label. The table matches my positional one exactly.
> - 1e-3 from the pole, the same in all three ops (5v1, 5v1, 3v3), off → signed:
>   - δ 1e-1: 2 → 2 fold, 1 removal (2 nodes).
>   - δ 2e-1: 2 → 6 fold, 1 removal (2 nodes).
>   - δ 2e-2: 3 → 0 fold, 1 removal (1 node).
>   - δ 5e-2: 12 → 10 fold, 1 removal (1 node).
>   - δ 5e-3: 1 → 1 fold, 1 removal (1 node).
>   - δ 7e-2: 2 → 2 fold, 2 removals (4 nodes).
> - 1e-7 from the pole:
>   - δ 2e-4: 6 → 7 fold, 2 removals (63 nodes), meshes.
>   - δ 5e-2, 5e-3, 2e-2: 28 / 31 / 32 → 32 fold, 2 removals (14 / 29 / 19 nodes), FoldedTriangle both.
> 
> Item-6 trace (the notched pipe and a_rim_corner_is_the_lifts) next.
