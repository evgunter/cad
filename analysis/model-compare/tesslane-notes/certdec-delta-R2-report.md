PR 7615 delta: FINAL. Head 0c8419b36d, base 080fefddfe (the main it holds).

**Verdict: APPROVE-WITH-FIXES**, the three fold rows aside. No MAJOR. The fixes are two rows and one pin move; none of them changes a mesh.

## What I had to rebuild
The container kept my scratch scripts. Main moved by thousands of commits, so both trees were rebuilt from scratch.
- Release builds, with my per-face log in `tessellate.rs` on both trees and a rounds log in `correction.rs` on head. All of it was local and is removed; nothing committed.
- Head and base worktrees, each with `mesh` and `sweep`.

## Claims
1. **The MAJOR's reading: held.**
   - Contract: `tessellate.rs:137` ("closed solid at rest (tier 2 …); does not re-validate") and the census doc (`tessellate.rs` ~1103–1142, which names a tier-1 strut as a broken precondition) say what the PR says. I did not re-run `validate_closed` on the spur bodies.
   - The argument holds for a valid box polygon: every hull side is a constraint, so a free side is interior and its middle leaves each boundary segment used once.
   - **Attack, built:** a probe (`curved::tests`, `#[ignore]`) forced first guesses ×1.5 to ×8 at δ 0.3 to 3e-3 through `correction::tests::forced` on ten valid bodies: ball, sphere bands at 1 and 3 rad, cone, washer, donut, wedges at 1 and 5 rad, and two seamed caps.
     - The seamed caps are `ball_poled_y(1)` ∩ `brick(y ≥ y0)`. They pass `validate_closed`, their sphere face goes to the rectangle lane, and they mesh naturally at y0 = 0.9, 0.5, 0 and −0.6 over 6 δ.
     - Outcome: 283 meshes Ok and `check_mesh` Ok, including every corrected one (rounds 1 to 6, 42 on the caps alone); 11 refused `CertificateExceeded`; 6 census panics.
     - All 6 panics are at **rounds = 0**, so the correction is not involved: see N1.
   - At natural δ 0.3 to 10, ball, cone, donut, washer and sphere wedge all mesh.
   - `chord segment` panics: 0 in `mesh` at all three ε and 0 in `sweep`.
2. **No body lost beyond the three fold rows: held.**
   - `mesh` with its slow set: head 573/574 at ε 1e-9 and 1e-6 (red only the ringed fold row); base 569/569.
   - `mesh` at ε 1e-12 (`quadric_pair_sections` left out): base red on `d9_mesh_goldens` (both rows), `the_one_slit_band…` and `perf1_torus_sizing…`; head red on those four plus the fold row.
   - `sweep`, 137 modules (`tessellate|mesh::|differential`, the same on both trees), 1,036 tests, ε 1e-9, a local 4-minute cap per test:
     - base: 1018 pass, 13 fail (exactly the PR's 13 main rows), 5 capped;
     - head: the same 13 fail and the same 5 capped, plus `tilted_sphere_pair::a_circle_near_the_pole…` and `spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds`;
     - the 5 capped on both: `a_closed_conic…tube_through_a_ball…`, `cylinder_sphere_frame` centre and wider, `verbs_cylcyl…every_reachable…`, `verbs_germarms2::the_fenced_poses…`.
   - Per-face differential at all three ε (`mesh`) and in `sweep`:
     - walked faces, spline faces and rectangle-lane torus are unchanged;
     - no rectangle-lane or planar face moved without its boundary moving;
     - triangles over the sums, chart lane head/base: `mesh` cone 0.50, cylinder 0.75, sphere 0.46, torus 0.51; `sweep` 0.49, 0.70, 0.51, 0.57.
     - The other differences in `sweep` (`a_cone_apex…`, the football rows) are a double log written by a first run I killed, not mesh changes.
3. **The merge classing: held where I could check it.**
   - (a) `mesh`'s four ε-1e-12 rows and `sweep`'s 13 rows are red on base alone. CI `test (kernel)` is red only on `topo ruled_region…a_cones_circle_legs…`, and the unit's diff touches no `topo` file.
   - (b) `d9_mesh_goldens`, `route_rows` and `winding_rows` pass on base at main's values and on head at the new values.
   - Not checked: the funnel's "582 with the exemption out".
   - `review_pick_r2` gone with main's deletion: acceptable as said. Nothing is owed by this unit; `display_budget` still holds `cut_cylinder`.
4. **One home: held.** The rule, the budget, `Pass` and the loop-tail condition are each spelled once, in `correction.rs`. `curved` no longer reads `trimmed::tests`.
5. **Insertion refuses on both lanes: held.**
   - At a vertex: reached only by the strutted cap.
   - On a constraint: reached by no body, and I agree none can. In a box polygon a free side's middle is interior; the remaining case is rounding, which `a_sides_middle_is_off…` bounds down to 8 ulps.
6. **The rows hold the rule now: mostly.** 12 mutants over `mesh` (body-building rows out), with the failing rows each one turns red:
   - correction off: 18 rows;
   - shared budget: 1;
   - centroid: 7;
   - longest side: 8;
   - `free` filter dropped: 1 (the new unit row);
   - constraint preferred: 11;
   - my own, dedupe dropped: 17;
   - my own, budget off by one: 1;
   - my own, sphere arm at δ/2: 5 (including the forced row's new `far > δ/2`, so fix item 3 is done);
   - my own, tie-break reversed: 3 (goldens and the two-hole row);
   - **my own, the rectangle lane skips a point it cannot insert (the old behaviour): only the strutted cap's pins** (M2);
   - **my own, a point also on `Unresolved`: no row** (M1).
   - The property row is one cell, and its doc says so; it is a fit to a cell where the rule wins (S2).
7. **`Exceeded` alone, no ε: held in the mesh, not in the rows.**
   - On corrected tests, 89 (test, lane, chart) groups are identical across ε. The 4 differences are cells that do not build at that ε on base either.
   - `wide_tilted_above` and `wide_barred_wall` pass at 1e-9 and 1e-6.
   - Firing on `Exceeded` alone is held by no row (M1).
8. **Numbers.**
   - Natural faces take at most 3 rounds in `mesh` (`wide_tilted_above`'s wall) and at most 2 in `sweep` (`snowman`).
   - The rectangle lane and the spline rows take 0 rounds in both suites.
   - `mesh` by lane call, forced rows out: 74 of 1,138 analytic chart-lane calls take a round (cone 7.7%, cylinder 6.8%, sphere 1.5%, torus 7.7%). `sweep`: 66 of 3,164 (cone 3/31, cylinder 50/2,004, sphere 13/1,128). This is consistent with the PR's "by lane call" counting.
   - The 4 untraced cone faces: on this head the cone faces with more triangles are 2 faces of `reach_probes::a_ringless_cone_face_near_its_apex_meshes_sound`, +2 triangles over boundary −2 and interior +2. My reading, not traced: coarser rims let the clearance lay nodes it kept out at δ/2.
   - The work table is marked as an earlier tree's and is not misleading.
9. **The order of the three cures is argued where it is built: held** (`trimmed.rs` module docs; the ceiling of 13 is stated beside the constants).
10. **The rectangle lane's correction stays: acceptable.** The reason is at its site, the cost is near zero (0 natural calls), and on valid seamed caps forced coarse it does its job.
11. **CI and runs.** CI 47390742826 matches the PR body. I did not re-check the PR's own run listings.

## Findings
- **M1, MINOR, DEMONSTRATED.** "Fires on `Exceeded` alone" (ruled, with a reason at both sites) is held by no row. The mutant `verdict != Certified` at `trimmed.rs` `emit` (~1741) passes all of `mesh` at ε 1e-9.
- **M2, MINOR, DEMONSTRATED.** The rectangle lane's typed refusal of a point it cannot insert (`curved.rs` ~495–503) is held only by `four_cells_of_two_strutted_caps_outside_the_contract…`, a body outside the contract. When the door refuses the strut, nothing will hold it.
- **M3, MINOR, DEMONSTRATED.** "No builder of that cap exists in mesh's tests" (PR body; `loops_the_meridian_guard_admits.rs` module doc, ~37) is false. `sweep::test_support::ball_poled_y` with `brick` and `topo::boolean::intersect` builds it: the same builders as `a_remnant_keeps_its_seam.rs`; it passes `validate_closed`, goes to the rectangle lane, and meshes. Ruling 2, point 3 asked for the "meshes watertight" pins to move to it.
- **N1, NOTE, DEMONSTRATED, test seam only.**
  - `correction::first_guess`'s doc says "one seam coarsens either" lane.
  - On the rectangle lane it scales the grid (`curved.rs:1219`) but not the rims: `chords.rs:544` reads `AnalyticRow::steps(delta)` directly, while the chart lane's rims go through `arm_steps`.
  - At ×4 to ×8 on a coarse δ, the ball and the seamed cap then hit the census panic at rounds 0.
  - Natural δ never reaches this; the forced rows stay at ×2 to ×4 on bodies where it does not happen.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6. I read `correction.rs` whole, `curved`'s loop, and `trimmed`'s retry loop and cure-order docs.
- **S1, Q1, likely.** `correction::chart_centroid`'s doc hands its own premise ("how far down f64") to a consumer, `trimmed::TrimmedFace::inside_point`. The core now lives in its own module, but the dependency still points back at one consumer.
- **S2, Q3, likely.** `a_first_guess_four_times_coarse_meshes_under_the_rule` is one cell chosen where the rule wins; its doc admits a cell where it loses. It pins present arithmetic as an outcome.
- **S3, Q3, sure.** M1 and M2 are this class: the ruled behaviour is written at its sites and held by no valid-body row.
- **S4, Q5, sure.** N1: the seam's doc promises more than it does.
- **S5, Q4, unsure.** The strutted-cap row doc explains its `Triangulation` answer by a sliver on a free hull side. That is true of this body only, and the row is the sole holder of `curved`'s insertion refusal.

The fix list's items 2, 3, 4, 6, 7, 17 to 23 and 27 are done as claimed, by my reading and runs.

## Rubric
- **Idiom/structure 4.** One home, one seam, the loop tail written once.
- **Test quality 3.** The rule is now held (unit row, goldens, property row), but the `Exceeded`-only firing and the insertion refusal rest on no valid body, and the property row is one cell.
- **Doc/comment honesty 4.** The prose sweep is real and the order is argued. The "no builder" sentence is wrong, and `first_guess` overclaims.

## Not run
- `sweep` at ε 1e-6 and 1e-12.
- `step-import`, the tour, `viewer` and `editor-core`.
- The PR's own run listings.
- `quadric_pair_sections` at ε 1e-12.
- Clippy, fmt and the gates locally (CI's lint job is green).
