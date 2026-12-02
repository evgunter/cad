DELTA REVIEW: PR 7526 at a79bf304d5.

**Verdict: NOT-MERGEABLE-AS-IS**, on one MAJOR: the unit's own clippy red, a one-attribute fix (sent earlier). With that fixed I would APPROVE-WITH-FIXES. The kernel change itself held under everything I ran.

**What I executed:**
- My per-patch digest hook on this head, on merged main dd8e70198d, and on the head with the correction switched off.
- `mesh` whole: 562/562 at ε 1e-9, 1e-6 and 1e-12. Merged main: 559/559 at 1e-9.
- `sweep`'s 63 modules that call `mesh::`, on the head and on main: 595/596 each (`bisector_nodes::the_near_node_poses_at_the_witness_band`, main's).
- The viewer's `display_budget` and `review_pick_r2` on both trees: 13/13 each.
- A two-hole class probe: about 3,300 head cells, about 860 main cells.
- Five mutants, using env switches I added and then removed.
- Local clippy.
- Hosted run 45175373840, job by job.

## Claims
1. **Held; one corrected.**
   - Every head cell meshes, passes `check_mesh` and `geometry`, and satisfies the identity. That covers three holes, holes at staggered heights, a hole beside a notch, phases 9.0/9.25/9.5, gap 1.0–3.0 (steps 0.25, and 0.05 near 1.5), h/r 0.1–8.0 in steps of 0.1 plus 20, r 1, 10 and 1e3, δ/r 1e-2 to 1e-4, ε 1e-9 and 1e-12. No head refusal anywhere.
   - The correction fires on 51 of 2,113 cells in the height sweep, always one round, p = 2 or 4.
   - Correction off: 12 of my 432 base cells refuse `CertificateExceeded`.
   - Main refuses 10 of my 108 r = 10 cells (gap 1.5–1.6, two and three holes); the head meshes all of them. So the class is main's, and wider than the PR's 2 cells. Main meshes all of my r = 1 cells.
   - The correction is minimal: `refine_lane` plus the cylinder; same centroid, same `MAX_GRID_RETRIES`. Past the budget it falls to `verdict.refusal` (`trimmed.rs` ~1139), which refuses typed. BY-INSPECTION.
   - **Corrected:** at ε 1e-6 **5** cells are SKIPPED, not 4: (r 1, h 1.33, gap 1.5 and 1.6) and (r 1e-3, h 1e-3, gap 1.5 and 1.6; h 1.9e-3, gap 1.5). That is 5 of the 8 correction cells, so at 1e-6 the row exercises 3. At 1e-12 nothing is skipped.
   - The skip is a boolean `Escalated`, and `topo` is untouched by the unit, so main would refuse the same (BY-INSPECTION). My own r = 1e-3 bodies also escalate at the default ε.
   - **The skip is not narrow** (MINOR, BY-INSPECTION). `common::rowless::two_holes` maps a `mesh::tessellate` refusal of its one-hole probe pipe to `Err`, so off the default ε a mesher refusal prints SKIPPED instead of going red. That probe does refuse under a metric mutant: CertificateExceeded 0.0166 against δ 1e-3.
2. **Held.**
   - Correction off against on: 59,575 `mesh` patches paired, 0 moved. Only the two-hole row goes red.
   - Against merged main, `mesh`: only Cylinder moves, 390 records, 1,013,168 → 31,686 triangles. Every other kind is bit-identical.
   - `sweep`: 1,361 cylinder faces move, 2,189,525 → 172,795, the same as at the frozen head. The 416 unpaired records are the random-azimuth annulus and the skewed-wedge chamfer rows.
3. **Held, with one gap.**
   - My derivation is the same: V − E + F = 2 with V = n + p, F = T + 1 + h, 2E = 3T + n, so T = n − 2 + 2h + 2p.
   - I logged it from inside `tessellate` on every cylinder patch: 9,084 in `mesh` and 4,478 in `sweep`, **0 off**, across every lane, seams included.
   - So the equality alone is Euler and holds with rows too. It is `p = 0` that says "no rows", and that is what reddens under the rows mutant.
   - **Held by nothing now** (NOTE): the crossing rods' cost. Its 3.25n cap became the identity, which bounds nothing about p. The 2.2× is prose only.
4. **Partly reproduced.**
   - The old rows' metric (my mutant: `nv` from r·hu rows) does lose. The single-hole probe wall itself refuses at δ 1e-3, and 6 rows red (rowless 1–3, `d9_mesh_goldens` ×2, `route_rows`).
   - But at δ 1e-2 the two-hole cells **mesh**, with 60–139 points, instead of refusing. So "180 of 180 refuse" is not what I see on my cells; the ruling's conclusion stands.
   - Height sweep h/r 0.1–8.0: no height flips any cell into a refusal with the correction on. I could not break it.
   - After PR 7498 the arm reads `trimmed_metric` → `cell_metric`.
   - **Stale:** `trimmed.rs:676` still cites `[AnalyticRow::metric]`, which no longer exists. It is a `//` comment, so rustdoc does not catch it. MINOR, sure.
5. **My first-review findings:** all fixed or fixed differently.
   - Fixed: the emit comment, the inverted metric sentence, the pick-tally "AIMED", `TARGET_SHARE`, the module cycle, row 3's loose bound, the golden row (now in the D9 corpus), the "14 faces" (now 20, which matches my 14 + 6), the `UNPROVED_HEADROOM` doc, the fold doc, the cone/spline file.
   - Fixed differently: rows 1 and 2 (my comb measured 1.30 at δ 1e-2, which the prose now states), and the 3.25n cap (see claim 3).
   - Not taken, and I accept that: keying "no rows" to the ruled property.
6. **Held.**
   - `d9_mesh_goldens` (with the notched and holed walls) and `route_rows` are green at all three ε.
   - Viewer on merged main: (451,512, 147,844, 16,596, 8,142), green at PR 7498's pin. On the head: (424,728, 138,712, 11,004, 5,130), green. `display_budget` is green on both trees.
   - Every re-pin is attributed to the right change.
7. **Held, apart from `trimmed.rs:676`.** My grep of `crates/mesh/src` for cylinder + lattice/row/lever finds nothing else stale.
8. **Two filed rows true; one incorrect.**
   - Rods (DEMONSTRATED): the refusing face 1v1 is a **Plane**, so it is the planar lane, not `trimmed.rs`'s `insert_points`/`constrain_boundary` as the file points. And the class is θ 0.5–0.9, not "0.6 or 0.8": every δ through 0.8, and δ 0.5 and 0.1 at 0.9, with 1.0 meshing.
   - Cone/spline: true by inspection.
   - powi: read only.
9. **Mostly true.**
   - The clippy claim is false of this head.
   - "4 cells skipped" should be 5.
   - "A fact of the chart (`lattice_rows`)" is false; see the next item.
10. **Mutants:**
    - Rows laid again **in `trimmed.rs`**: red on rowless 1–3, `d9_mesh_goldens` ×2 and `route_rows`.
    - Rows laid again **in `lattice_rows`' cylinder arm**: only `chart_table::tests::the_cone_arms_rows_stand_a_certified_chord_apart` goes red; no lane row does (DEMONSTRATED, MINOR). `tessellate_trimmed` now bypasses `lattice_rows` on a cylinder by kind, so the arm is reached only by its unit test. The cylinder's "no row" fact now lives in three places: that arm, the kind branch in `trimmed.rs` ~662, and `chorded_to_lattice`.
    - Correction off: two-hole row red.
    - Old metric: as in claim 4.
    - Rebuild on the last attempt: the unreachable panic, as the doc now says.
11. **Hosted run 45175373840, on this head:**
    - **mesh budget: the unit's red**, `rowless.rs:42` (the MAJOR).
    - lint: main's `payload-rung-sweep` (`NodeErrorClass`); it never reached clippy.
    - `test (kernel)`: the known ε 1e-12 `a_cylinder_wall_through_a_prism_corner…`, plus two fuzz reds outside the brief's list, both in crates this unit does not touch: `geom` `r2_turn_probes::turn_defect_speeds_bound…` (seed 0x433de89a50f3cc4d) and `profile` `review_s2::fuzz_offset_carrier…` at ε 1e-6 (seed 0x5d9f2a5f4cb17d2f).
    - `test (app)`: tests green; the "slow set names only tests that exist" step is red on two dead entries of main's, `editor-core::all e6_drive_over_a_loft_at_interval::an_arc_loft_bisects…` and `viewer app::properties_pane_tests::refused_slot_entry::the_range_buttons_grey…`. Not this unit's; worth one line on main.
    - Green: demos, tools, python, corrupt input, step import, viewer app, interval.
12. **Broke:** only the clippy red. Everything else in the diff reads as described.

## Findings
- MAJOR, `tests/common/rowless.rs:42` `less`: clippy red, hosted and local. DEMONSTRATED.
- MINOR: "a fact of the chart" is now false; the `lattice_rows` mutant reddens no lane row. DEMONSTRATED.
- MINOR: the two-hole skip turns a probe-mesh refusal into SKIPPED, and the count is 5, not 4. DEMONSTRATED for the count, BY-INSPECTION for the narrowness.
- MINOR: the rods row names the wrong lane, and its θ class is understated. DEMONSTRATED.
- MINOR: the metric table's "180/180 refuse" is not reproduced at δ 1e-2 (cells mesh with 60–139 points); the conclusion holds. DEMONSTRATED.
- MINOR: stale `[AnalyticRow::metric]` at `trimmed.rs:676`. BY-INSPECTION.
- NOTE: the crossing rods' cost is no longer held by any row.

Read only: `step-import`, the tour, rustdoc, `pncad-py`, the tools roots, the powi issue's claim. My tree is back at a79bf304d5, clean.
