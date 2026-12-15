(one-division implementer) **Frozen** at `tesslane/one-division` @ 51aaec6f85 (PR 9351). Hosted on 51aaec6f85: gate ok, slow set, app, budget meter, lint, closure all green.

**Where it lives.** `crates/mesh/src/division.rs` (new, crate-private; no public surface changes). Laid by `chords::compute_chords` between the floors (`chords::chains`, now returning the floors too) and the lens cut; read by the chart lane (`trimmed::lattice_columns`, `trimmed::declines`); the second meshing in `tessellate::tessellate_impl` (`touched`, `renaming`, `memo::Placement::renamed`). Membership: `trimmed::lattice_row` (the walk's own `walkable`, apex read only on a walk-shaped face). Ends: `trimmed::row_ends`, the polygon's corner expression. Memo key: `memo::DivisionInputs`.

**Requirements** (rows in `mesh/src/division/tests.rs` = D, `mesh/tests/one_division.rs` = O)
1. Principle on every lattice face with a rim, one division per run, order-free: done. D `the_division_reads_no_order` (rims met reversed: same chord bits, same FaceDivision); O `holds_the_division` read on every O row; three cause rows O `a_lattice_line_inside_a_rim_chords_span…`, `a_rims_end_between_two_lattice_lines…`, `a_rims_end_inside_another_rims_chord_span…` (base refuses each).
2. `LINE_MERGE`, `LINE_RESOLUTION` and the clearance means: done. Both sides: D `two_lines_within_line_merge…`, `two_lines_within_line_resolution…`; body side O `a_rims_end_an_ulp…` (incl. c 0.7071067811865493, 1.5 allowances inside: reds with no merge). Docs re-stated to the README's record (fails at 1.5, resolves at 2; picks inside brackets). No third constant needed. Finding: no body reds with `LINE_RESOLUTION` alone removed (2⁻²⁰ of a step covers 1.5 allowances at unit scale); only the unit row pins it.
3. Lens cut after the division, a cut point a line: done, fixed point (divide → cut → any new rim point becomes a line → divide again; bounded by MAX_LENS_ROUNDS, refusing as the cut does). D `a_point_the_lens_cut_adds_to_a_rim_is_a_line_of_its_run` (pocketed cone: a column; rounded puck: the torus face's other rim takes a chord point there).
4. Second meshing only where the means fires: done. Pass 2 re-meshes only faces whose chords or division reading changed (`touched`), renaming the rest. Declining faces return after their first attempt. Means read only on a first attempt that asks a rebuild (test builds also read accepted first attempts, for the count row; with no fold they cannot decline). Time: below.
5. Every body that meshes on main still meshes, same verdicts: done (ci set 1243 meshings: 0 outcome changes; full mesh suite incl. slow green after the re-baselines below; pole map 48/48 same outcome and count).
6. One home: membership `trimmed::lattice_row`; end bits D `an_end_line_is_its_polygon_corner_bitwise…`; box step `trimmed::lattice_columns` + `trimmed::tests::a_run_faces_clearance_box_reads_the_divisions_step`.

**Unit bullet items**: order bytes (D order row); notched pipe δ 0.005 (O); pole-guard cell (O wedge row + D `a_span_between_a_vertexs_two_copies_never_holds_one_line_alone`: the latitude wedge raises n 8→13) and #678's body (`revolves.rs` rows, ci, unchanged); memo key holds the columns (`memo::tests::the_key_holds_each_field_of_the_faces_division`, neighbour rim's end among the 11 single mutations — key holds every run line, a superset of the window's columns); end-line bits (D); planar cap asks nothing (D `a_planar_cap_asks_nothing…`); least-key walk + route assertion (D `a_run_is_read_from_its_least_face_and_a_second_route_must_agree`, should-panic on a moved phase); constructed floor case (D `a_rim_a_floor_holds_past_the_division…`, floor handed in on the one-rim cell: no suite body has one); box u step (trimmed row); membership from the lane (D `a_face_is_in_a_run_where_its_lane_lays_a_lattice`); window end an ulp off (O ulp row + D `a_line_within_the_merge_of_the_windows_end_is_not_laid`); first attempt kept + time (req 4); count of each kept case (D `the_means_keeps_its_line_in_each_way…`); cut with division, two bodies (req 3); middle-row cell 0.076 (O `the_cells_that_fold…`).

**Re-measured beside the log entry** (local, debug unless marked)
- 100 controls: base 17/50, 8/20, 3/30 (28); head 100/100; triangles on base-meshing runs 2808/1816/842 vs 2452/1284/590. Entry: same, every figure. 0 declines.
- Five folding cells + worked case: 108 triangles each, 2 points declined (k 1, 7), widest piece 1.0127 steps on the worked case; past-the-point twins 108, no decline. Entry: same.
- Dense sweeps (54 × tubes 0.001/0.01 × δ 1e9/1e-3) and tube sweep (16 × 4): all mesh; 108 wherever the means fires; never fires at 1e-3 or past the point. Entry: same.
- Kept-case counts over the controls: crosses 28, meets no carrier 10, bound 0, no-fold 40 (the committed row drops 3 slow-to-build cells: 28/10/38/0). Entry/filed row: 28/10/0, no-fold 40. Same.
- ε: worked case canon fedca0278c873b3f at 1e-9 and 1e-12, boolean refuses at 1e-6; tube 0.1 c 0.95: 27ec…/6928…/92d9… (the probe's three); two-rim and quarter cells identical at all three. Entry: same.
- ci set (head 51aaec6f85 against main 0a0b0a967e): 0 outcome changes over 1243 meshings; 364,576 → 366,166 triangles (+0.44%); 120 move; largest face 9800 both. Entry: +0.56% on 298,272 (an older main).
- Pole map: 39 mesh / 9 refuse both, counts identical, 0 declines. Entry: same.

**What moved** (all re-baselined; none weighed against the change)
- `route_rows` cone K-stream (run and hit digests): the chord pass reads a walk-shaped face's apex to know it lays no lattice. Bytes unchanged.
- `patch_memo::the_trimmed_lane_misses_when_a_pcurve_changes…`: the face across the wall's rim now misses too (it reads the rim's division chords, laid in the wall's chart).
- `d9_mesh_goldens`: 14 digests (tilted_above/below δ 0.01, wide_tilted_above both, notched/holed/wide_barred walls both, both filleted holes both): their walls' rims divided. 1 and 4 threads agree.
- `rowless_cylinders` (slow): inserted points move both ways — walls 18 → 14 (the four old cells now 0; four others 5, 5, 2, 2), two holes 23 → 14.
- `winding_rows::the_cut_frustum…` (slow): 165 → 166 thin triangles, least height 7–8e-10 → 3.5e-10 m (~2e5 allowances).
- `the_one_slit_band` (slow): reading fixed, not the pin — its column width assumed uniform columns over the window; now the widest gap (identical on main's uniform lattice).
- **Question for you:** trimmed cylinder walls (no rows, no lattice node) are run members, as in the probe. Dividing their rims moves correction points (above) and most of the ci set's moved meshings. Excluding them (`chorded_to_lattice`-style) would leave cylinders as main. I kept the probe's reading; say if you want the other.

**Cost** (best of 3, same machine, base = main 0a0b0a967e)
| | test | release |
|---|---|---|
| ci set, common tests | 8.81 → 9.28 s (+5.3%) | 2.74 → 2.70 s (−1.2%) |
| 100 controls (sum of meshings) | 5.14 → 4.76 s (−7%) | 1.22 → 0.87 s (−29%) |
| 5 folding cells, each | — | 3.3–4.3 → 4.2–4.9 ms (−1% to +39%) |
| half-step cell (base folds, refuses) | 99 → 15 ms | 45 → 4.3 ms |
Finding: the declining cells pay the second meshing (+14 to +39% on four of five). Tried: the declining face returns after its first attempt; untouched faces renamed not re-meshed; both chord passes share one schedule read (cut them from +68–136% to this).

**Mutation table** (each detail removed or perturbed → rows that red)
- the clearance's means off → the_means_keeps_its_line, the_cells_that_fold_under, the_worked_case_declines_the
- columns from the face's own lattice (no division) → the_means_keeps_its_line, a_lattice_line_inside_a, a_rims_end_an_ulp, a_rims_end_between_two, a_rims_end_inside_another, the_cells_that_fold_under, the_worked_case_declines_the, the_worked_case_half_a
- rim ends not lines → an_end_line_is_its, the_means_keeps_its_line, a_rims_end_between_two, a_rims_end_inside_another, a_run_faces_clearance_box
- LINE_MERGE → 0 → ends_either_side_of_the, two_lines_within_line_merge
- LINE_RESOLUTION → 0 → two_lines_within_line_resolution
- no merge at all → ends_either_side_of_the, two_lines_within_line_merge, two_lines_within_line_resolution, a_rims_end_an_ulp
- a merged line at the greater member → ends_either_side_of_the, two_lines_within_line_merge, two_lines_within_line_resolution
- the turn read from θ 0, not past the widest gap → ends_either_side_of_the
- a division point within the merge of an end laid → ends_either_side_of_the, two_lines_within_line_merge
- a rim takes a point at a line it owns a member of → a_rims_chord_points_stand
- the floor clause off → a_rim_a_floor_holds
- the run-count guard off → a_span_between_a_vertexs
- a cut point not fed back as a line → a_point_the_lens_cut
- an end line read mapped, not at its corner bits → an_end_line_is_its
- a column within the merge of the window end laid → a_line_within_the_merge
- route check removed → a_run_is_read_from
- run read from the greatest face key → a_run_is_read_from
- a walked neighbour's ask ignored → a_walked_face_beside_a
- the decline bound ignored → a_division_point_is_declinable
- means: crossing edge not kept → the_means_keeps_its_line
- means: edge meeting no carrier not kept → the_means_keeps_its_line
- means: fold not required → the_means_keeps_its_line
- box reads the tightest column gap → the_means_keeps_its_line, a_rims_end_inside_another, the_cells_that_fold_under, the_worked_case_declines_the, a_run_faces_clearance_box
- walked faces as run members → a_face_is_in_a, a_point_the_lens_cut, a_body_that_meshes_records
- memo key without the division → the_key_holds_each_field
Details no row pins, each with its sentence on the page: renaming untouched faces (`tessellate::touched`: byte-neutral, kept for time) and the lens fixpoint's bound (`division::lay`: the cut's own budget, unreached).

**Ran.** Local: mesh ci (475/475), mesh full incl. slow (597/597), my 31 rows at ε 1e-6 (thin-tube rows stand down loudly), 1e-9, 1e-12; mesh clippy -D warnings; gates period-spelling, no-ambient-env, bare-rounding; work lint; `cargo clippy --workspace --all-targets --all-features -D warnings`, `cargo fmt --check`, `scripts/run-gates.sh`: all pass. Hosted: as above. Not run: demos/tour, wild (no public signature changed); other crates' suites beyond closure.

**README.** No sentence edited. Readings to confirm: (a) "the finest step anything in its run asks" includes the lattice of a walked face beside a rim (`asked`; D `a_walked_face_beside_a_rim_asks_the_rims_count`) — the rim-chord rule's own ask; (b) the run-count guard (repeat_columns' shape) is part of that ask; it skips spans within the merge and never raises for the zero point (no count moves it) — found when the slow set's cone-on-axis row hung; (c) the decline's bound is checked on every rim that takes the point, not only the serving one.

**Copied.** Nothing from PR 9308 or the probe; the probe was read, and the code written from the README.

**Traced vs inferred.** Every figure above is measured here. The causes given for the moved rowless and frustum counts, and for the cylinder churn, are inferred from the counts, not traced.

**Filed.** `work/tesslane/a-rim-a-spline-face-holds-is-divided-without-that-faces-ask.md`.

**Brief/entry vs tree.** Entry's "fails up to about 2.5 allowances" already corrected on the merge; the merge also brought main (the lens cut) into this branch. The probe skipped `repeat_columns`; composed here, it raises n on the latitude wedge (8 → 13).
