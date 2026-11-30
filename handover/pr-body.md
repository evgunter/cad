Unit `work/embed/the-embedding-question-reads-tier-3s-class-and-the-pairs-extent-from-the-verdict.md` (Ev's ruling on PR 7456; the hand-over of PR 6893). Base `embed/wave3-land`, with its tip `5285a2d569` merged in. Reviewed at `273f765de5`; the review's fix pass is the last section. Head after it: `c2286e8e25`.

## What the code reads now

**Tier 3 keeps what it decided, per entity** (`topo::Tier3Facts`, `crates/topo/src/rest_facts.rs`):
- per edge, its class as check 4's fold read it: `EdgeClass::Crease` with its turn, `Seam`, or `End` with its end. A lamina, a mixed edge and an in-band reading refuse at tier 3, so the type cannot hold them;
- per face, its run from each of its edges (kept at check 2, which reads every certified edge) and from each vertex more than three edges meet at;
- per face, each pole or apex check 6 placed on a vertex, by key.

`AtRestBody` carries the facts beside its sign certificate and through an isometry. `topo::geometric(&Body, tol)` runs tier 2, the session box and tier 3's local battery (check 7 not made) and hands back the same bundle for a body that is not finished.

**The embedding question takes them and classes nothing** (`topo::clearance::embedded(&Geometric, faces, band, budgets)`). The facts are crossed into the lane's scalar once, where each face's window is built (`injective::Facts::of`).

| class | other face's carrier | plane through the edge, a conic's own plane | edge graph | second order |
|---|---|---|---|---|
| crease | runs; on a cell along the edge the side proved must be the verdict's turn, else `TurnContradicted` | runs | runs | never |
| seam | barred | runs | runs | never |
| end | barred | barred | barred | refused `SecondOrder` at once |
| none (an edge check 4 exempts by kind) | as before | as before | as before | the engine's own `cusp` reading, kept only here |

**The reading per cell.** Each face's own side of the separator is the sign of its sine's enclosure (`Margin::sign_of` under `Band::enclosure_sign`, site `self_intersection_departure_side`), with no band held against it. The banded quantity is the two faces' sines **summed**, times `inf|∇ψ| / sup|∇ψ|` (one for a plane or a carrier; the graph's slope range), levered at the **narrower face's run from what they share**, against K·ε at `self_intersection_departure`.

**Why it is sound.** The definition the orchestrator ruled: a face's run from what it shares is the supremum over the face of its distance from the shared locus (a shared edge's whole carrier line or conic; a shared vertex), and the pair's extent is the lesser run. Every reading built is a lower bound of that, argued at its site:
- stations are points of the face's own boundary (each edge's ends and middle, each lone vertex), so a station's distance from the locus is attained on the face (`geom_brep::BoundaryStations`);
- a line or circle is read whole, exactly, so a run along the edge is no distance from it; an ellipse or spiric oval over its whole turn in 64 covered pieces, from below;
- the spanned bound, next heading.

A separator with a definite sign of each face's sine and a summed rate past the band over the narrower face's extent parts the two faces at first order across the whole cell: at distance `d ≤ extent` from the locus the two faces are `(s₁ + s₂)·d` apart to first order along ψ, and a face cannot be nearer than the band to the other at the far side of the narrower one. The class bars each separator where it cannot part what tier 3 read: a seam's faces are tangent to each other's carriers, and an end has no first-order separator at all.

## The departure from ruling 8a's letter

**What 8a said.** A face whose stations all lie on one stored conic (a disc on its rim, a cap) reads no run from that edge by its stations; where the face's edges on that curve are "one stored conic" (`injective::one_conic`), the face spans the curve and runs its radius.

**What is built.** A face meets the centre line of the closed curve an edge lies on where its **whole boundary crosses a half-plane bounded by that line an odd number of times** (`wedge_reach::crossings`, `crosses_oddly`, `spanned`, called where the question reads the facts, `injective::Facts::of`); it then runs from the curve at least as far as the line stands from it (`geom_brep::centre_line`, `oval_clearance`).

**Why.** `one_conic` compares stored values, and at a box scalar no two arcs are one value: `revolve` cuts every rim in two, so ten of the suite's rows held at `f64` and refused at `Interval`, and the shell's cavity gate refused revolved bodies there. The crossing count compares no arc with another. The orchestrator ruled to keep it, with five conditions:

1. *The argument, at the site.* `edges` is the face's whole boundary: every edge of every loop, each use counted. The parity of a closed curve's crossings of a half-plane the line bounds is its linking with the line mod 2; a surface whose boundary links the line an odd number of times meets it. A seam is the boundary twice and cancels (an edge with an even number of uses is skipped). A crossing need not be transversal (a piece whose ends are decided on opposite sides crosses an odd number of times however it touches), but the boundary must be off the line: a piece near the line is decided on neither side and the count is refused.
2. *Degenerate crossings read "no bound"* (`a_crossing_no_enclosure_decides_is_no_count`): a rim starting or ending on the half-plane, a rim touching its plane, an edge lying in it, a ruling from an apex on the line, a chord through the line, a rim whose enclosure is as wide as its distance from the line. The count is over `Interval` enclosures at either body scalar (the facts are crossed first), so there is one scalar to pin at the unit level; the body rows below run at both.
3. *The half-plane's choice cannot matter*: turning one half-plane to another about the line sweeps it across a curve that stays off the line, so crossings appear and vanish in pairs. Pinned over three half-planes (`every_half_plane_on_the_line_counts_one_parity`): a disc odd across each; an annulus, an annulus whose outer rim is cut into three arcs, and a tube's two rims with its seam, even across each.
4. *Body-level negatives*: the stepped ring's annuli and the off-grid drum's step (annuli, no bound), a wall crossing its own seam (`Geometric::fixture` row), in poses. *What line, what distance, for an ellipse and a spiric oval*: the line through the middle of the curve's points at parameters `0` and `π`, along its tangent at `0` crossed with that chord — the curve's own points, since an anchored `Ellipse`'s `frame()` is derived; the distance is the least distance from that line of the covers of the whole turn, at most the semi-minor axis. Mutants M8, M9, M15, M16, M21, M22, M24 below. A notched-rod body row (reflex corners, turned) exists on the landing branch and is red there on its own build.
5. *`self_intersection_spans` is an enclosure sign, not an ε concession*, said at the site; an enclosure holding zero is no side and no crossing, and nothing reads `Zero` from it. It is in topo's recourse roster, the audit doc and the endpoint census.

## The sweep for callers, and its blind spot

Swept by name for every caller of the strict same-body question: `embedded(`, `Sweep::run`, `Side::windows`, the lane's `sweep` and `windows`. Hits beyond the spec's list: the document's clearance door (`crates/editor-core/src/clearance.rs`, now `reading_unfinished`), the shell's cavity gate (`crates/topo/src/shell.rs`, now runs `topo::geometric`), and test helpers in `sweep`, `topo`, `editor-core` and `demos/tour` (converted). **Blind spot:** the sweep is of names. A caller that builds `Windows` through a path spelled otherwise is not found by it; what holds that case is the type and the refusal, not the sweep: windows with no facts refuse a touching pair typed (`Unsupported`, "read with no tier-3 verdict"; `a_pair_lifted_with_no_verdict_refuses_naming_it`). Two such callers were found that way at the merge (the landing branch's `a_sphere_faces_poses_are_built_once_per_ask` and the lens row).

## Pins

Unit rows, `crates/topo/src/injective.rs` (`margin_rows`, `margin_reach_rows`, `presentation_rows`):
- new: `the_class_decides_which_separators_run`, `the_carrier_arm_is_barred_across_a_seam`, `a_crease_under_the_carrier_and_under_the_bisecting_plane_decides_alike`, `the_pairs_sines_are_summed_and_each_side_is_its_enclosures_sign`, `a_graphs_sum_is_scaled_by_its_gradients_range`, `a_pair_lifted_with_no_verdict_refuses_naming_it`, `a_flat_strip_inside_the_band_of_its_plate_refuses`, `a_curling_sliver_inside_the_band_of_its_plate_refuses`, `a_face_spans_its_rim_by_an_odd_crossing_of_its_axis_half_plane`, `every_half_plane_on_the_line_counts_one_parity`, `a_crossing_no_enclosure_decides_is_no_count`;
- **turned, as the row's note of PR 7329 asked**: `the_arm_counts_a_strips_run_along_its_edge` is now `the_extent_does_not_count_a_strips_run_along_its_edge` (the strip's extent is its width, 0.05, and the pair is undecided there); `the_reach_alone_signs_an_edge_check_4_classes_smooth` is retired (fix pass, K); `a_fold_certifies_by_its_sine_at_the_least_reach` is `…_at_the_narrower_faces_run`; `the_arm_is_the_faces_reach_the_least_over_what_the_pair_is_near` is `the_extent_is_the_narrower_faces_run_the_least_over_what_the_pair_is_near` (10, 1, 1, 10 where the reach read √400.25, √425, …);
- `a_spheres_pole_is_a_collapsed_side_of_its_chart` gains: a vertex the verdict placed no pole at is not read as one.

`crates/geom-brep/src/extent.rs`: `a_strips_run_from_its_long_edge_is_its_width`, `a_half_discs_run_from_its_arc_is_read_at_its_diameters_middle`, `a_closed_curve_stands_off_its_centre_line`. `crates/topo/src/rest_facts.rs`: `tier_3_keeps_a_bricks_classes_and_runs`.

Body rows, `crates/sweep/tests/self_intersection_proves_injectivity.rs`, each as built, turned 0.7 rad about `(1, 2, 3)`, mirrored across the plane through `(0.1, −0.2, 0.3)` with that normal, and a hundred units out, at `f64` and `Interval`:
- `a_stepped_ring_holds_in_every_pose_on_its_carried_facts`;
- `a_cone_cut_through_its_axis_holds_at_its_apex_in_every_pose` (it holds on the landing branch too: the "cone holds" pin is that branch's, and this row pins that reading the facts does not lose it);
- `bodies_built_off_the_dyadic_grid_hold_in_every_pose_but_one` (built at 0.7, 0.13 and thirds: a stepped ring and a stepped drum; the one is the drum mirrored at `Interval`, which refuses on the landing branch too — filed);
- `two_half_cones_through_one_another_cross`.

## Mutants

Each over the whole `injective::` unit set, `rest_facts::`, `extent::` and the whole suite file, one command:
`cargo nextest run -p topo -p sweep -p geom-brep --features sweep/test-support --no-fail-fast -E 'test(/^injective::/) | test(/rest_facts::/) | test(/extent::/) | test(/^self_intersection_proves_injectivity::/)'`.

The batch of 24 was stopped twice by a merge of the landing tip and is **running** on the frozen head as this is written; its table follows as a comment when it ends. What ran to the end before the second merge (head `54a440b86d`): the unmutated tree, 327 of 327; **M1, the extent is the farther face's run** — red: `margin_reach_rows::a_curling_sliver_inside_the_band_of_its_plate_refuses`, `margin_reach_rows::a_flat_strip_inside_the_band_of_its_plate_refuses`, `margin_rows::the_extent_is_the_narrower_faces_run_the_least_over_what_the_pair_is_near`.

The list: M1 the extent is the farther face's run; M2 each face banded alone under a plane; M3 a straddling sine is given a side; M4 an end is not refused; M5 the carrier arm runs across a seam; M6 the turn is not checked; M7 the spanned bound is dropped; M8 the crossing count is ignored; M9 both halves of the plane are counted; M10 stations are the ends alone; M11 a pole is read at any vertex; M12 the graph is banded as a distance; M13 a fact-less pair is not refused; M14 tier 3 keeps a crease as a seam; M15 the clearance reads the far distance (an ellipse's semi-major axis for its bound); M16 a circle is read at twice its radius; M17 tier 3 keeps the plus face's run for both; M18 the sum counts one sine twice; M19 the verdict door attaches no facts; M20 the document door reads no facts (with `editor-core`'s clearance rows); M21 a seam's two uses are counted as one; M22 an enclosure holding zero is read as a side; M23 the turn is read off a cell that meets the edge at a vertex alone; M24 an even crossing count spans.

## Measurements

The landing tip was merged twice (`8d34076a9e`, then `7f85375799`); each line says which merge it was measured on. No verdict moved on any population read.

| population | landing branch | this unit |
|---|---|---|
| the suite file, `f64` and `Interval` twins, at ε 1e-9, 1e-6, 1e-12 | its rows | first merge: 92 of 92 at each ε. Second merge: 94 of 95 at each ε; the one red is the notched rod, which does not build on that tip (`section_site_foot_bend`). No verdict of the landing branch's rows is re-pinned |
| 24 probes (the half cone, an off-grid stepped ring, an off-grid stepped drum × as built, turned, mirrored, a hundred units out × `f64`, `Interval`), first merge, the same code pasted onto `8d34076a9e` | 23 embedded, 1 refused | the same 23 and the same 1 (the drum mirrored at `Interval`, cylinder × cylinder across a wall's seam, receipt identical: 17013 discharged). Receipts identical but the drum's as built: 52 and 47 cells against 57 and 57 |
| the tour's walk, 85 bodies at `f64`, first merge | not taken (its build was stopped for memory beside the other runs) | 82 hold, 3 cross (`bench`, `bench60`, `bench90`). Against `embed/remeter` before either merge, no line of the walk differed (78 of 85 on both) |
| the 43 `sweep::all` tests the census read `Uncertified/SecondOrder/Edge`, every finish asked through a log-and-pass hook, **before either merge**, against `embed/remeter` `18d52c6e9` | 234 second-order, 72 + 14 departure, 26 out of depth, 2 crossings | the same, class for class. Not taken again after the merges |
| `editor-core`'s clearance rows | — | 97 of 97 on the first two merges; 98 of 98 on the third, with the fix pass's row |
| cell pairs near a vertex alone that a face keeps no run from (tier 3 keeps a vertex run only where more than three edges meet), counted by an instrumented build over every cell pair of the suite's rows and the walk's 85 bodies, first merge | — | **0** |
| spline shared edges, read from the edge's own arc rather than the whole carrier | — | 19 suite rows and the walk read such loci (924 and 520 readings). Whether one changes a verdict against the whole carrier was **not measured** |

Counts that moved with no verdict: `a_rod_less_a_tilted_slab_holds_across_its_curved_corners` reads 16 corner certificates at both scalars (the landing branch: 14).

**`embed/strip`'s row does not go red.** `contact9_side_codes::the_sector_slivers_meet_is_certified_by_the_reach_lever_once_its_faces_are_read` was written to be flipped to a refusal by this unit, on the reading that the narrower face's run is the 20 mm over which the sliver's two faces stay within ε. By the definition this unit was given, both faces run the sliver's 10 m from the tip edge's line; the summed sine reads 500ε there; the pair is certified, `Embedded`, receipt `(15, 24, 0, 0, 0, 9, 13)` unchanged. The row's doc now says so. Which reading `[topology.tiers]` means is a design question this unit does not settle.

**A defect of this unit found at the first merge and fixed**: the carrier arm checked the side it proved against the verdict's turn on every cell near the edge, and refused a cone wedge past a half turn and the notched rod turned about a generic axis `TurnContradicted`, where the other face's cell meets the edge at a vertex alone or not at all. The check is now made only on a cell whose zero set lies along the edge (`injective::Zero::along`); mutant M23.

At `Interval`, unchanged from the landing branch and pinned by its rows: the filleted drum and the rounded plate (`a_support_face_c1_through_a_vertex_at_interval`) refuse `Uncertified Departure` across the tangent seam (or run out of depth on the same pair). A seam's faces are read by the plane through the edge, the conic's plane or the graph; where the faces are tangent along a curve the sine straddles zero at every depth and no side is read, so a smooth seam of that kind needs the second-order arm, which this unit does not build.

## Local runs

Build environment: `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_{DEV,TEST}_OPT_LEVEL=1`, `CARGO_PROFILE_{DEV,TEST}_DEBUG=0`. Hosted CI was not waited on.

The head is `273f765de5`. The runs below were made on the three commits before it, which differ from it by: the endpoint census's two numbers (`0926a9fe67`), the row file's text (`efc0365b46`), and `wedge_reach.rs` reading an edge's curve through its `EdgeView` (`273f765de5`, after the slow set showed `live::tests::production_reads_an_edges_curve_only_through_the_view` red). Each line names its commit.

| command | commit | result |
|---|---|---|
| `cargo fmt --all -- --check` | `3a97adb269` | exit 0 |
| `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings` | `3a97adb269` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` in `demos/tour` | `3a97adb269` | exit 0 |
| `cargo clippy -p topo --all-targets --all-features -- -D warnings` | `273f765de5` | exit 0 |
| `GATE_BASE=74feb4851c bash scripts/run-gates.sh` | `0926a9fe67` | exit 0, 67 gates OK |
| `GATE_BASE=74feb4851c bash scripts/gates/lever-sources.sh` | `1e4e3d9277` | OK, fixture levers at their pins (889; `crates/topo` 327) |
| `cargo nextest run -p geom-core --test all --no-fail-fast -E 'test(/^certified_endpoint_census::/)'` | `0926a9fe67` | 5 of 5 (`injective.rs`: 213 reads, 100 asking; the landing tip 211 and 98, this unit's two in `Psi::lipschitz`) |
| `cargo nextest run -p topo -p sweep -p geom-brep --features sweep/test-support --no-fail-fast -E 'test(/^injective::/) \| test(/rest_facts::/) \| test(/extent::/) \| test(/^self_intersection_proves_injectivity::/)'` | `3a97adb269` | 343 run, 342 passed; red: `a_notched_rod_holds_across_its_reflex_corners_in_every_pose` ("the op builds: Err(Escalated … `section_site_foot_bend`)", the tip's own) |
| `CAD_TOLERANCE_EPS=1e-6` and `1e-12`, `cargo nextest run -p sweep --features test-support --no-fail-fast -E 'test(/^self_intersection_proves_injectivity::/)'` | `0926a9fe67` | 95 run, 94 passed at each; the same one red |
| `cargo nextest run -p editor-core --no-fail-fast -E 'test(/clearance/) \| test(/m10_5/) \| test(/vessel_cavity/) \| test(/self_intersect/)'` | `0926a9fe67` | 97 of 97 |
| `cargo nextest run --profile ci --ignore-default-filter -p topo -p sweep -E "(package(topo) \| package(sweep)) & not default()" --no-fail-fast` | `0926a9fe67` | 1212 run, 1203 passed, 9 failed (below) |
| `cargo nextest run -p topo --no-fail-fast -E 'test(/production_reads_an_edges_curve_only_through_the_view/) \| test(/rest_facts::/) \| test(/^injective::margin/) \| test(/no_source_file_folds_the_bit_by_hand/)'` | `273f765de5` | 24 run, 23 passed; red: `no_source_file_folds_the_bit_by_hand` (main's) |

The slow set's nine reds: `live::tests::production_reads_an_edges_curve_only_through_the_view` — **this unit's**, fixed at the head and re-run green; `self_intersection_proves_injectivity::a_notched_rod_holds_across_its_reflex_corners_in_every_pose` and `verbs_germarms_interval::the_ring_lane_builds_at_the_certified_scalar` (`section_site_foot_bend`, the tip's); `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` (`junction_bound_rides_rim`, the tip's); and main's own (`work/green/log.md`, 23 Nov): `bisector_nodes::the_near_node_poses_at_the_witness_band`, `section_end_poses::a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_boolean_and_its_lever_builds`, `germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs`, `boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`, `face_normal::tests::no_source_file_folds_the_bit_by_hand`.

**Not run on the second merge**: the whole default profile of `topo` and `sweep` (on the first merge: 8333 run, 8328 passed; four of main's reds, and a door census reading two of this unit's parameter names as field writes, fixed), the tour's tests (first merge: 108 run, 107 passed; red `wall_jets::the_klein_loops_walls_hold_against_themselves`, main's), the tour's walk, and the whole slow set at the head itself.

## Seams

`python3 scripts/work.py territory --base origin/embed/wave3-land`: branch program `embed`, 16 paths in another program's territory —
`.config/nextest.toml` (green), `crates/editor-core/src/clearance.rs` (clear, shell), `crates/editor-core/tests/vessel_cavity_interval.rs` (ciw, green), `crates/geom-brep/src/extent.rs` (oneround), `crates/geom-core/src/predicate.rs` (oneround, scalar), `crates/geom-core/tests/certified_endpoint_census.rs` (ciw, green), `crates/sweep/tests/self_intersection_proves_injectivity.rs` (ciw, green), `crates/sweep/tests/shell_cavity_embedded.rs` (ciw, green), `crates/topo/src/clearance.rs` (embedwalk), `crates/topo/src/shell.rs` (shell), `crates/topo/src/validate.rs` (boxfinish, measuredoor, onedoor, restfront), `crates/topo/tests/a_seamless_pipe_cut_by_an_oblique_plane_measures.rs` (ciw, green), `crates/topo/tests/contact9_side_codes.rs` (ciw, green), `crates/topo/tests/recourse_roster.rs` (ciw, green), `scripts/gates/bounds-allowlist.sh` (ciw), `scripts/gates/lever-fixtures.counts` (ciw).

What each seam is: `validate.rs` gains the facts' keeping in checks 2, 4 and 6, the door `geometric` (beside the door roster's table, with its reason) and `AtRestBody`'s carried facts; `shell.rs`'s cavity gate runs the battery to ask, a refusal there being `ShellError::NotValid` (retires with EMBEDGATE's lane C); `editor-core`'s clearance door asks the lane for the facts of the body it holds; `extent.rs` gains the stations door and the centre line; `predicate.rs` gains `Lever::crossed`; the gate files move one pin each (`bounds-allowlist`: `validate.rs` 22 → 23, argued in the file; `lever-fixtures.counts`: topo at 326).

## Filed, and deviations

- `work/embed/a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run.md` (P2): the one known shape with no bound available.
- `work/embed/a-stepped-drum-mirrored-across-a-generic-plane-refuses-departure-at-interval.md`: the landing branch's own refusal, found by this unit's off-grid row.
- Notes on `work/honeone/the-wedge-reach-counts-a-faces-run-along-its-edge.md` (a spline shared edge is read from its own arc), `work/embed/a-cone-cell-presented-by-its-apex-side-is-signed-by-no-separator.md` (the half cone holds on the landing branch), `work/embed/the-departure-is-levered-at-the-reach-alone-where-check-4-folds-the-faces-curvature-arms.md`.
- The spec's item 1 says "the pair's extent" per edge; each face's run is kept and the lesser taken where the two are read, since the spanned bound raises one face's run alone and is read on the question's side.
- The "cone holds" pin is struck from this unit's acceptance (orchestrator): the holding is the landing branch's.
- `docs/DESIGN.md`, `docs/model-compare-log/`, the row's header and `log.md` are not touched.

## The review's fix pass (letters as the adjudication's)

| | what was owed | what was done |
|---|---|---|
| A | no silent fixture fallback; a body tier 3 refuses never pinned holding; one fixture builder with tier 3's rules | Swept for `geometric(..).unwrap_or_else(|_| …fixture…)` and `.ok()` twins. **Hit list**: the pipe file's `injectivity` helper (four rows behind it) and the suite's uneven-plate mirror; no `.ok()` twin. The helper now fails loudly; the four sheet rows name `Geometric::fixture` through a helper that asserts tier 3 refuses and with which first finding (the mitre and its fold: `MixedDihedral`; the folded rim: `LaminaWedge`; the disk and its annulus: `LoopRoleInverted`; the suite's seam-crossing wall: `UncertifiableSurface`). These are hand-built open sheets, not bodies; fixture facts are all they can be asked on. The uneven plate mirrored across `x = 0` and across a generic plane is pinned at tier 3's refusal (`EdgeCertification … FidelityU`), sighting on PCERT's row. `Geometric::fixture` is test-support only and keeps vertex runs by tier 3's own rule (`Tier3Facts::keep_fan_runs`, shared with the battery); `Boundary::with_runs` keeps edge runs only, and a unit fixture states a vertex run or a pole by key (`with_vertex_runs`, `with_singular`) |
| B | two different selections of one body, strict | `two_selections_of_one_body_are_asked_on_its_one_verdict` (editor-core). Both sides' windows read the one verdict. Red-before is the mutant "the second selection is read bare" below |
| C | body rows that feel the lever, the sum, the ratio, the seam bar, the turn check | (1) `parts` takes the separator whole and reads its own worth, so no call site can hand it another's; `a_graphs_sum_is_scaled_by_its_gradients_range` now goes through it. (2) Measured over the suite file and the shell's cavity rows (103 rows, each row's verdict and receipt, per mutant): the farther face's run, a constant run of a metre, a seam read as a crease and the turn check off move **no verdict and no receipt**; one sine where two are owed moves no verdict and the receipts of 21 rows. Why no verdict can move for the lever: `a_bevel_inside_the_band_is_not_built_and_one_past_it_holds` builds the body that would feel it (a bevel whose sine times its own width is half the band) and the profile door refuses it (`PathJunctionTurn`, in band); three times the band builds and holds, receipt pinned. Receipt pins: that bevel, and `a_revolved_cone_holds` (136/47 at `f64`, 152/54 at `Interval`; 152/52 and 160/56 under one sine). (3) the fold row's sentence corrected |
| D | the question still places poles itself | Disclosed, not changed: `reaching_its_singular_points` widens a face's chart extent to a singular point by check 6's incidence when the face is lifted, before the facts are read; nothing is presented from it. A cell is read at a collapsed side only at a vertex the verdict placed (`a_spheres_pole_is_a_collapsed_side_of_its_chart`, with the unplaced case). `singular_ends` then says which of the chart's two ends that vertex is at. Said at both sites |
| E | turn agreement unchecked in three cases | Checked against every crease the cell lies along; a turn that does not read refuses (`Uncertified`, `Departure`); a curve read on past the shared cell counts as along its edge. Pinned: the two-crease case (`the_class_decides_which_separators_run`). **Not pinned**: the unreadable turn and the past curve — no fixture made within this pass |
| F | a station read from above | `range_about(..).0` is read. Measured: a one-point cover's range is one enclosure at both ends, so nothing was read past the true distance; `a_wide_stations_run_holds_its_near_side` pins that the enclosure holds the near side. Not red before |
| G | a disc's run has two homes | **Not taken** (orchestrator's ruling). It was built: the raise moved into tier 3's run. There the crossing count runs `decide` at the body's scalar, and at the symbolic scalar its reads freeze: `mass_props_are_thread_count_invariant::the_walk_matches_the_serial_walk_at_one_and_four_threads` went red ("1432 of 2217 contradiction checks saw a whole form, under the floor of 4/5"; green at `0926a9fe67` before the move, red at `5703bbb90f` and `d8d0e71836` after). The raise is the question's again, as at the reviewed head; `Tier3Facts::edge_run` and `WedgeReach::run_from_edge` say they are the stations' run and name the one place the raise is made; the two homes are filed: `work/embed/a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3.md` (P2, M). The row is green again by name |
| H | the spline over-read | Filed `work/embed/a-spline-shared-edge-is-read-from-its-own-arc-so-a-run-along-it-counts.md` (P1, M). The span-against-domain probe was not run |
| I | the sum at wide wedges | `parts`' doc says what the sum is at every angle and the argument used (an ε move over the run cannot turn the faces through one another). The arms can disagree by up to `2·sin(θ/2) / sin θ`: `a_wide_wedge_reads_its_chord_under_the_plane_arm` pins a strip 0.8 of the band wide at a right angle undecided under the carrier arm alone and certified under the plane arm, and one 0.6 wide at 2.6 rad certified |
| J | the battery's findings dropped | The lane returns them; the document door refuses `ClearanceRefusal::NotValid { findings }` (new variant, name `not_valid`). Cost of the battery per strict same-body ask: **not measured**. The document holds the leaf as a bare body at that door, not a finished one |
| K | style | `Windows::reading` says what ties facts to their body (private, two callers, each reading both from one body); `Lever::crossed(closure)` is replaced by `Lever::certified()`, the crossing fixed by type; `embedded` says why its band and the verdict's tolerance cannot conflict; the fixed vector's pose dependence said at `crosses_oddly`; `wedge_reach.rs`'s module doc and `margin_reach_rows`' header restated; `the_reach_alone_signs_an_edge_check_4_classes_smooth` **retired** (noted on its row); the "more than three" rule argued at `keep_fan_runs`, whose miss refuses. **Not done**: `fold_read`'s orientation — each consistent orientation tried left the fixture's rows disagreeing with one another, and it is as it was |
| L | filings and claims | The drum's row retitled (a wall's seam), banded P2/M; the spline-rim filing's unmeasured claims marked; the claims this body made that were wrong are corrected in this section and below |

Corrections to the text above: the reach-alone row does not "pin the class deciding": it is retired. "Receipts identical" was said of the 24 probes only; on the tour's walk a reviewer measured 85 verdicts identical to the base and cell counts lower on 38 bodies (288,273 → 240,166 in all; `heatsink5` 15,617 → 2,272). `an_eared_strip_in_band_reads_its_ears_run` pins, as it reads, a reading under question (what `[topology.tiers]` means by a face's run), which goes to designers; the code keeps the ruled definition.

### Local runs after the fix pass (landing tip `5285a2d569` merged)

Run at the head `c2286e8e25` unless a line names another commit.

| command | result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `GATE_BASE=17e78d9c90 bash scripts/run-gates.sh` | exit 0 |
| `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings` | exit 0 (`demos/tour`'s clippy: exit 0 at `b5010d1d1b`) |
| `bash scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` | exit 0 |
| `cargo nextest run -p geom-core --test all --no-fail-fast -E 'test(/^certified_endpoint_census::/)'` | 5 of 5 |
| `cargo nextest run --profile ci --ignore-default-filter -p topo -p sweep -p geom-brep --features sweep/test-support --no-fail-fast -E 'test(/^injective::/) \| test(/rest_facts::/) \| test(/extent::/) \| test(/^self_intersection_proves_injectivity::/) \| test(/shell_cavity_embedded/) \| test(/the_walk_matches_the_serial_walk_at_one_and_four_threads/)'` | 378 run, 376 passed; red: the notched rod and `the_ring_and_the_interval_block_refuse_mirrored_across_a_generic_plane` (both the landing tip's); the coverage-floor row passes (81 s) |
| `editor-core`'s clearance rows (`test(/clearance/) \| test(/m10_5/) \| test(/vessel_cavity/) \| test(/self_intersect/)`) | 98 of 98 |
| the suite at 1e-6 and 1e-12, at `b5010d1d1b` (before G was taken back) | 106 run: 104 passed at 1e-6 (the same two); at 1e-12 those two, `a_folded_oblique_cut_reads_violated_off_its_corners` (the tip's) and this unit's bevel receipt, since pinned per ε |
| the slow sets of `topo` and `sweep`, at `b5010d1d1b` (before G was taken back) | 1231 run, 1221 passed. Red and not this unit's: the ring lane, `near_node_poses`, `band_edge`, `other_spins`, the roster, `square_search`, `face_normal`, the notched rod, the ring and block. Red and this unit's then: the coverage-floor row, green at the head |

**Not run at the head**: the suite at 1e-6 and 1e-12, the whole slow sets, the tour's tests and walk (the walk is the merge lane's, on the head it merges). **Running**: the mutant batch (26: this unit's, the reviewers' by name, and B's), each over `injective::`, `rest_facts::`, `extent::`, the suite and the shell's cavity rows, recording for each that the mutated tree built and which rows failed; its table follows as a comment.

Unpinned, said plainly: E's unreadable turn and past curve (no fixture reaches either within this pass: a carrier's gradient is parallel to its face's normal, so the turn's sign reads wherever the jet does, and a curve read on past the shared cell needs a two-arc chart fixture); the fold fixture's orientation (K).

Mutants that ran to the end at `273f765de5` before the review reopened the branch, each over the unit sets and the suite: M1 the farther face's run (3 unit rows red), M2 each face banded alone (2: one unit, one body row's count), M3 a straddling sine given a side (2: one unit, the off-grid body row), M4 an end not refused (2), M5 the carrier arm across a seam (1 unit), M6 the turn not checked (1 unit).
