---
id: main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours
kind: issue
title: Main slow since PR 7801 (the face door's spline arm): slow-set sweep rows run several times longer and the PR gate's mesh-budget job runs for hours, holding every PR's gate ok
status: closed
opened: 2026-11-26
priority: P0
cost: M
refs: [7801]
pr: 8921
branch: inside/refine-plan-cost
closed: 2026-12-10
---


Filed by HELDRECORDS's orchestrator, which bisected the first-parent merges on main. The slowdown was found by HELDRECORDS's `heldrecords/minted-door` lane on PR 7808, whose own copy of this finding, raised to P0, is on its branch.

## Bisect

The witness is `sweep::all cylinder_sphere_frame::a_ball_across_a_cylinder_wall_wider_than_the_wall`. Each commit was run on its own in the default `cargo nextest` dev profile, from one target directory, on a 4-core box, with a 900 s cut-off:

| first-parent commit | merge | time |
|---|---|---|
| `ffc8c37d4c` | | 378 s |
| `cf9aa2d062d` | PR 7807 (after 7806) | 383 s |
| `2fc64636e46` | PR 7811 (after 7810) | 374 s |
| `1bb20a9fce1` | **PR 7801** `inside/face-door-spline-arm` | **> 900 s, killed** |
| `7ce370250a8` | PR 7816 | > 2100 s, killed |

So PR 7801 is the merge that slowed it. Its head message: "The face door reads spline arcs: curve_face::cross answers the ring-composite arm at T: Decide". That merge was not bisected further into its own commits.

## What it holds

- **Slow-set sweep rows run 10–20× longer on the minted-door lane's release runs.** Examples:
  - the row above;
  - `germ_plane_torus_frame::a_general_pose_builds_to_its_volume`;
  - `germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs`;
  - `a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op`.

  These rows read their material through `point_in_solid` at hundreds of probes.
- **The PR gate's `mesh budget meter + certificate falsifier` job** (`ci.yml`, the step `mesh --features budget`) took about 8 min before this merge. Since, it runs for hours: PR 7808's runs went over 40 min, one was cancelled at 2 h, and PR 7658 stalls in the same step. The job sets no `timeout-minutes`, so it waits out GitHub's 6 h default. **No PR's `gate ok` can conclude until this is fixed.**

## Done when

The face door's spline arm costs what it did before on these rows and in the mesh-budget job, or the cost is measured, bounded and accepted. The mesh-budget job also gets a `timeout-minutes`, so that a hang fails fast rather than holding every PR for 6 h.

## 2026-11-27: PR 7801 also gives a wrong material answer (more serious than the slowdown)

HELDRECORDS's orchestrator bisected one more row, in the same way: `sweep::all germ_coplanar_conic::every_op_refuses_or_answers_its_closed_form`.

| first-parent commit | result |
|---|---|
| `9a25655c18` (PR 7799) | PASS |
| `2fc64636e46` (PR 7811, PR 7801's first parent) | PASS |
| `1bb20a9fce1` (**PR 7801**) | **FAIL** |
| `0bd424091e2` (PR 7813) | FAIL |
| `7ce370250a8`, `d23272dea5` | FAIL |

The failure on main, as PR 7808's evidence lane reported it, reads `outer equator arc in the box top: A ∪ B: point_in_solid Point3 { x: 0.0, y: 0.2, z: 2.5 } = Ok(Out)`. That is a **wrong material answer**, not a refusal: containment says Out where the row's closed form says otherwise. This is the worse half of this row. Fix it first, or revert PR 7801 until it can be fixed.

## 2026-11-28: the mesh-budget job now hangs to GitHub's 6 h cut-off

HELDRECORDS's `heldrecords/interior-minted` lane (PR 7832) saw the PR gate's `mesh budget meter + certificate falsifier` job cancelled at 6 h on two heads, a258c91 and f9a6cc7. The test that sticks is `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` (`quadric_pair_sections.rs:288`).

The lane ran that test locally, in release with the budget feature and a 1500 s cap. It **timed out on main `91f1ee7873` as well as on its head**, so the hang is main's. Evidence is on https://github.com/evgunter/cad/pull/7832#issuecomment-7240767550. It has not been bisected to PR 7801. If it turns out not to be PR 7801's, split it into its own row.

## 2026-11-29: a second witness, the unit ball ∪ rod (QUAD ball-cylinder lane)

The unit ball ∪ the rod of
`crates/sweep/tests/the_door_reads_seam_regions_as_tier_3_does.rs` is
`ball_poled(1.0, 0, +z)` ∪ `cyl(0.1, 0, r 0.3, z −2..2)`. It cost 2.43 s
at `afa8184d` (SECT's P1 row, 2026-11-21). It was measured on main
`20dc54cd`, on an idle 4-core box, at opt-level 2 with debug assertions
and overflow checks off, timed alone by a throwaway example with
temporary in-process timers in `validate.rs` (not committed). Three runs
of each build:

| stage | incremental build (cargo's default) | `CARGO_INCREMENTAL=0` |
|---|---|---|
| the whole `union` | 36.7–43.2 s | 19.8–22.3 s |
| check 7's side reader (`plus_v_errors` → `side_reader::side_at_infinity` → `cast_aims`) | 24.5–29.7 s | 12.8–15.2 s |
| the structural pass before check 7 (`structural_via(…, BeforeCertifiedCheck7)`) | 8.8–10.6 s | 4.9–5.0 s |
| the volume's round 0 (`SignCertificate::at_round_zero`) | 0.66–0.78 s | 0.61–0.69 s |

gdb samples of the main thread put both readers in ray walks:
- **side reader**: `cast_aims` → `solid_contain.rs` → `ruled_region.rs`/`sphere_region.rs` → `ray_walk.rs` → `geom_core::ladder`, its leaves in `pcurve_cache/spline_incidence.rs` and `geom_core::spline::locate`;
- **structural pass**: `validate.rs` → `one_region.rs` → `contain.rs` → `sphere_region.rs` → `ray_walk.rs`.

These are the point-in-solid and ray paths PR 7801 reaches. The commits
between `afa8184d` and `20dc54cd` were not bisected for this witness.

**Compare like builds.** An incremental build at the same opt level
reads this op twice as slow as a fresh non-incremental one. Two
incremental binaries that differed only in code the side reader never
runs read its stage 5 s apart.


## The mesh budget job, on a branch base (2026-11-30, `splice/seam-on-edge`)

PR 7876's run 46300487751 held `mesh budget meter` (`cargo test -p mesh
--features budget`) for more than five hours. Locally, a debug build
(`cargo nextest run -p mesh --features budget`) of that PR's base
`071f6ccd6` (main, 2026-11-29) runs
`mesh::all lift_probes::the_spline_section_bodies_read_lifts_that_close`
past 600 s without finishing, and the PR's head past 1200 s; the slow
set's note beside that test (`.config/nextest.toml`) puts it at 15.62 s
on a 4-vCPU local run. Not bisected, and not timed to completion.

## 2026-11-30: the hot loop named, and a sweep row a PR gate selects (ONEROUND, PR 7543's lane)

Evidence from the `oneround/conic-pair-readers` implementer, on main
`812374b83` and on that PR's head, debug profile, a 4-core box.

- **The hot spot** by gdb, on every stuck test and every sample:
  `pcurve_cache/spline_incidence.rs`, `refined`, its `held` closure (about
  line 1047). It runs `runs.iter().find(...)` once per knot value, inside
  `plan.knots().knots().iter().map(held)`, for every refine plan: quadratic
  in the knots. Reached under `curve_face::composite::walk::pieces` →
  `curve_face::cross` → `OnSurface::meet` / `co_surface` →
  `topo::region::landings` (`torus_region` and `ruled_region`), with
  `spline::locate` below it. Last touched on main by `00a590365`,
  `83118f42d` and `59d7f3754` (2026-11-20 to 2026-11-26).
- **A sweep slow-set row that a PR gate selects:** `sweep::all`
  `section_end_poses::a_torus_section_read_square_refuses_as_the_inputs_and_its_lever_builds`
  at ε = 1e-9 did not finish in 50 minutes on main `812374b83` (nextest
  cut off at 2999 s), nor in 24 minutes on PR 7543's head. The same stack.
  Any PR whose diff edits `crates/sweep/tests/section_end_poses.rs` selects
  it per PR.
- **mesh, `cargo test -p mesh --features budget`, `tests/all`:** did not
  finish in 50 minutes on PR 7543's head. The rows: six of
  `quadric_pair_sections`
  (`a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders`,
  `a_ball_and_a_rod_against_a_donut_build_on_periodic_loops`,
  `a_loops_edges_read_simple_knots_at_every_scale`,
  `two_rods_crossing_build_and_mesh`,
  `a_ball_across_a_cylinder_wall_builds_on_one_loop_and_its_arcs_rejoin`,
  `a_loop_with_no_site_takes_one_from_a_cut_in`),
  `lift_probes::the_spline_section_bodies_read_lifts_that_close` and
  `reach_probes::a_sphere_face_bounded_by_a_spline_section_refuses_in_the_chord_pass`.
  On main `812374b83`, `two_rods_crossing_build_and_mesh` did not finish in
  15 minutes either.

- 2026-12-01 (EMBED's merge lane, verifying the landing branch `embed/wave3-land`): four of sweep's slow-set rows do not finish in 180 s on bare main `2f92f7ad7b` (one test per invocation, its own target, `timeout -k 5 180`), and behave the same on the landing tip: `a_cone_with_a_tilted_seam::a_cone_with_a_tilted_seam_builds_its_true_body_or_refuses_typed` (0.883 s on 24 November at `087aa09ff6`, same profile), `a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op` (234 s on 24 November), `a_cone_with_a_ball_or_a_cone_in_every_order::a_cone_and_a_ball_off_its_axis_build_in_every_order`, `a_crossings_path_cut_in_is_made_only_where_its_closing_is_total::a_loops_cut_beside_a_first_pass_section_builds`. Not traced to this row's cause; filed here as sightings because the dates and the kind (a ball or a cone against a curved partner) fit. The tilted-seam cone going from under a second to a kill is the one a cylinder × sphere slowdown would not obviously explain. (EMBED orchestrator)

## 2026-12-02: three more `mesh` witnesses, and a lane on the hot loop (TESSLANE)

- Sightings from TESSLANE's lanes on main `985009a7b7`, each a build of bare main: `mesh` `lift_probes::the_spline_section_bodies_read_lifts_that_close` 1,096.6 s (15.9 s on the main of 2026-11-23; 1,177 s and 1,181 s on a branch holding that main); `quadric_pair_sections`' rows 20 to 37 minutes each, four still running at 37; a `sweep` torus × rod body at ε 1e-12 not built after 21 minutes. The same stack as the 2026-11-30 section above.
- The hot loop read in the tree: `refined`'s `held` scans every run, once per knot of every insertion plan. If there is a plan per inserted knot (not yet counted), that is about N·p × N × N for a net of N breakpoints, on section loops of 160 to 2,937 controls.
- **TESSLANE has dispatched a lane on that loop alone**, and on the mesh-budget job's missing `timeout-minutes`: unit `work/tesslane/the-spline-incidence-refine-scans-every-run-for-every-knot-of-every-plan.md`, branch `tesslane/spline-incidence-refine-cost`. It changes no answer. The wrong `point_in_solid` answer above, and whatever cost remains once the loop is cheap, stay on this row.

## 2026-12-02: another row, on main (GERM S4, PR 8014's fix pass)

`sweep::all reach_cone_root_lane::every_op_on_a_cone_wall_answers_its_truth_or_refuses_typed`
reached no verdict in 30 minutes on clean `origin/main` `8322ecca16`, run alone
(`cargo test -p sweep --test all -- --exact …`, one test thread) on the dev
profile at `opt-level = 2` (`CARGO_PROFILE_{DEV,TEST}_OPT_LEVEL=2`), on a
4-core box sharing it with one other 2-thread nextest run. A gdb sample at
6 minutes: `spline_incidence::refined` ← `curve_face::composite::walk::method`
← `curve_face::cross` ← `OnSurface::meet` ← `topo::region::landings` ←
`RuledFaceRegion::contains` ← `solid_contain::point_in_solid`, the hot loop
TESSLANE's unit `the-spline-incidence-refine-scans-every-run-for-every-knot-of-every-plan`
takes. PR 8014's head ran the same row 58 minutes without a verdict, with the
same stack, so the cost is main's and not that PR's. A tracker note prices
this row at about 20 s (`work/embedchart/departure-reads-no-curved-corner-off-its-shared-edge.md`).

## 2026-12-02: the refine lookup made cheap (TESSLANE's unit, PR 8040), and what is left

Timed on one 4-core box at the mesh budget job's profile env (opt-level 1, line tables), with an incremental build, on the branch after it merged main `2e4f3fdb`:

- `mesh` `lift_probes::the_spline_section_bodies_read_lifts_that_close` alone under nextest: **31.0 s**. That compares with 1,096.6 s on main `985009a7b7` (TESSLANE's sighting above, another box) and 15.62 s before PR 7801 (the slow-set note in `.config/nextest.toml`).
- `cargo test -p mesh --features budget --no-fail-fast`, the job's old spelling: **`tests/all` 322 passed in 705.2 s**, against 20,575 s on 2026-11-26 (GREEN's row) and 137 s on 2026-11-21. Nine rows still ran past 60 s, among them five of `quadric_pair_sections`, `reach_probes::crossing_rods_keep_no_side_a_neighbour_can_make` and `winding_rows::the_whole_frustum_refuses_in_its_window_and_meshes_outside_it`.

**What is left, sampled by gdb** during that run's last single-threaded minutes (one `quadric_pair_sections` row, RSS about 6 GB): the stack is the same (`refined` ← `curve_face::composite::walk::pieces` ← `curve_face::cross` ← `OnSurface::meet` ← `topo::region::landings`). Its leaves are now `geom_core::spline::algebra::insert_knot_plan` (cloning the knot vector, `KnotVector::multiplicity_of`) and `CurvePlan::apply_homogeneous`, not the lookup. `algebra::refine_plan` composes single insertions: one `CurvePlan` per inserted knot, each holding a whole knot vector, weight vector and step list, all materialised before the first is applied. So one refine still costs about (N·p)² in time and in memory for N breakpoints. Folding those plans into one (the Book's A5.4), or applying them as they are made, changes the arithmetic, so it is not a bit-for-bit change and was not made here. Whether one net is refined again and again (and so wants keeping) was not measured.

## 2026-12-06: what it costs the nightly (GREEN, lane `green-nightly-shards`)

From the nightly's own job logs at the default ε, per-test times from the PASS lines:

| `sweep::all` row | 11-26 (main `cb4ff30253`) | 11-28 (`91f1ee7873`) | 12-05 (`98189aee34`) |
|---|---|---|---|
| `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_wider_than_the_wall` | 114 s | 4,726 s | 600 s |
| `germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs` | 297 s | 3,275 s | 747 s |
| `reach_cone_root_lane::every_op_on_a_cone_wall_answers_its_truth_or_refuses_typed` | 1,096 s | not reached | over 1,620 s at the kill |

`sweep::all` summed 9,607 s at the default ε on 11-26 and at least 15,531 s on 12-05, while the 1e-6 row's moved only from 4,846 s to 5,931 s. The default-ε leg was killed at its budget with no report on every night from 11-28 to 12-05.

On the dispatched nightly 47580649805 (branch `green/nightly-default-shards` at `2f4cb3e17c`, main `f9bb595d97` plus a workflow change), `reach_cone_root_lane::every_op_…` was still running at 5,932 s at the default ε when its leg's budget stopped it. At 1e-12, the slow rows the nextest priority list starts first were all still running past 5,800 s when their legs stopped: `verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_…`, `verbs_germarms2::the_fenced_poses_…`, both `cylinder_sphere_frame::…_in_two_loops` rows, `germ_tilted_rod::other_spins_…` and the cone row. On 11-15 the whole 1e-12 row ran in three shards of 42, 31 and 29 minutes. The nightly now ends any test at 30 minutes (`.config/nextest.toml`, `[profile.ci]`), so these rows report TIMEOUT there until this is fixed.

## 2026-12-07: the row alone on a hosted runner (TESSLANE, angular-cap lane)

`quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` run alone through `probe.yml` (`package=mesh slow=true`, default ε): **602.4 s** on `tesslane/ev-angular-cap`, whose `crates/` is main's (run 47786714640), and 705.7 s on `tesslane/angular-cap` (run 47782739859); in the full `mesh` slow-set probe on that branch, 632.7 s (run 47779134523). `.config/nextest.toml`'s timing comment still records 85 s for it. Two attempts to time it on `main` itself were cancelled by other probes on that ref (runs 47782700889, 47786656882).

## 2026-12-10: the "wrong material answer" was the row's (INSIDE, PR 8915)

The 2026-11-27 section's wrong `Out` is not a kernel defect. Both witnesses `(0, ±0.2, 2.5)` lie outside the donut (`(ρ − 2)² + y² = 0.29 > 0.25`). The row's hand-typed table pinned them inside and was never exercised while `point_in_solid` refused `PartialTorusFace` there. PR 8915 derives each witness's membership from the operands' closed forms and checks it against the bare operands in the fast set. This row now holds the cost alone (lane `inside/refine-plan-cost`).

## 2026-12-10: the plans folded into one in-place cut (INSIDE, `inside/refine-plan-cost`)

Measured on one idle 4-core box at the mesh budget job's profile env (opt-level 1, line tables, LTO off), `CARGO_INCREMENTAL=0` on both sides, each witness alone under nextest:

| witness | main `fb1154b5` | this branch | before PR 7801 (cited) |
|---|---|---|---|
| `mesh` `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` | 537.4 s, RSS 6.4 GB | 19.7 s | 85 s (`.config/nextest.toml`'s old note) |
| `mesh` `lift_probes::the_spline_section_bodies_read_lifts_that_close` | 25.8 s | 4.4 s | 15.62 s (same) |
| `sweep` `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_wider_than_the_wall` | 416.7 s | 70.4 s | 114 s on the nightly of 11-26 |
| `cargo test -p mesh --features budget --test all`, 352 tests | 679.8 s | 257.6 s | 137 s on 11-21, fewer tests |

- **The cause, sampled by gdb on main:** every sample of the `quadric_pair_sections` row was in `algebra::refine_plan`'s plan construction (`insert_once`, `KnotVector::multiplicity_of`, `check_weights`, `from_algebra`'s clamp check), all at `f64`, under `refined` ← `curve_face::composite::walk::pieces`.
- **The counts** (temporary counters, not committed): every `refined` call on the three witnesses came from `walk::pieces`, and every one was on point knots. Nets of up to 2,463 controls with 2,461 breakpoints, so about 4,900 insertions per refine, each a whole plan. The same net is refined again: 64 refines of 27 distinct nets (`lift_probes`), 256 of 121 (`quadric_pair_sections`), and 256 of 41, one net up to 18 times (`cylinder_sphere_frame`).
- **The change:** on point knots, the plans' own schedule runs in place: Boehm's single insertion, one copy at a time, ascending, with the same ratio and blend at `T`, on a gap buffer at the run being raised. Each insertion costs `O(p)` rather than a whole vector, and the row is the plans' bit for bit. The applier is `geom_core::spline::plan_inputs::refine_in_place`. Both `spline_incidence::refined` (`geom-brep`) and `topo::spline_trim::refined` use it. The second fed `bezier_cells` (inside `point_in_solid`) and `bezier_pieces` through the same plan chain, plus a per-knot run scan. Rows hold the applier to the plan chain at `f64`, `Interval`, `Dual<f64>` and `Dual<Interval>`, with fresh values and refusals, and hold both consumers to their old spellings. Knots wider than a point still take the plans.
- **The 2026-12-02 claim was wrong.** That section said that applying the plans as they are made changes the arithmetic. It does not: every control is the same operation on the same operands.

**Closed by PR 8921 (INSIDE orchestrator's ruling):** the refine cost this row was opened for is gone. The mesh budget job is back to 6.5 min. The wrong answer was the test's (PR 8915). What is left of the cost is not the refine, and it is filed as `mesh-tests-all-runs-twice-its-pre-7801-time-and-the-lead-is-ssi`: `tests/all` takes 258 s against 137 s on 11-21. A reviewer's gdb samples on this branch put that time in SSI, not in `refined`.
