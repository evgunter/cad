(angular-cap implementer) PR BODY for 8686 (replaces all earlier ones).

## The angular cap is a width off the round fractions of a turn, applied once where a window is counted

The angular cap was π/4, an eighth of a turn, applied inside the step functions (`cap_angular`, and `sagitta_step`'s vacuous branch). Bodies are built in quarter, half and whole turns, so wherever δ was large against a radius a window was a whole number of capped steps, and its count was decided by the last bit of how the window was read or stored. On main the knife edge shows in stored spans: a boolean's ball seam and a cut donut's tube arcs store a quarter turn plus one ulp (span/(π/4) = 2.0000000000000004), so each chorded 3 where its face lays one row at π/4 (`a_rim_corner_is_the_lifts`). The filed case (`a-quarter-arcs-chord-count-sits-on-the-capped-steps-ceiling-edge`) is a fillet slit stored as π/2 + 5 ulp on PROFILE's unmerged tree (PR 7454).

**The value.** `MAX_ANGULAR_TURNS = (N + 1)/N²` of a turn with N = 8 pieces a turn, 9/64 (9π/32 radians), written as derived. Any width strictly between turn/8 and turn/7 keeps a whole turn at eight pieces; with x = (turn/N)/cap, a window of k Nths of a turn sits k(1 − x) pieces under its count's edge and 1 − k(1 − x) over the edge below, and balancing the tightest of each gives x = N/(N + 1): every margin at least 1/(N + 1) of a piece, for windows up to a whole turn. The fractions of a turn now on a count's edge are the multiples of 9/64 only: none with a denominator up to 12, 9/16 the first; no whole-degree angle, the nearest 152° and 253° at 0.0025 of a piece. Counts stay the ceiling with nothing added; no ε is read.

**Applied once.** Step functions return their theorem's step: `sagitta_step` is 2·acos(1 − δ/ρ) up to a whole turn at δ = 2ρ and +∞ past it; the ellipse, spiric, sphere, torus and spindle steps are uncapped. The cap lives in `sizing::turn_step`, the lesser of a step and `MAX_ANGULAR_TURNS` of the turn read from its home (`geom_core::period::Period::angle`); a step that is not a length passes as it is, so the count that reads it refuses with its own span (`f64::min` would answer the cap for a NaN). A chart row asks it on each axis the surface says is an angle (`Surface::angle_periods`): `AnalyticRow::width`, and `AnalyticRow::axis_count`, the ceiling over that width, for the chart lane's columns and its sphere, torus and spindle rows; a cone's rows are laid at ρ_max times the width; the chord schedule's pieces are counted at the same widths (`chords::FaceLattice`). A circle's, an ellipse's and a spiric's own chord count is `sizing::turn_count`, the ceiling over `turn_step`. NURBS counts and the ruled charts' slant counts keep the plain ceiling. `scripts/gates/angular-cap-one-home.sh` reds if production code names the cap anywhere but its definition and `turn_step` (it cannot see the value written without the name).

**Rows.**
- `sizing::tests::every_step_function_answers_its_theorem_past_the_cap`: each step function past the cap against its closed form and its bound. Red if any caps its own answer.
- `every_whole_eighth_sits_a_ninth_of_a_piece_off_its_counts_edges`: the margin for k = 1..8, red under a cap anywhere else in (turn/8, turn/7). `a_whole_eighth_of_a_turn_counts_alike_however_it_was_read`: 2, 4, 8 at exact, ±ulps, ±1e-9. `the_cap_is_nine_sixty_fourths_of_a_turn`: the value, bit for bit.
- `a_fraction_of_a_turn_counts_alike::a_revolve_by_a_whole_fraction_of_a_turn_meshes_alike_however_it_was_read`: a cylinder, a cone to its apex and a ball revolved ¼, ½, ¾ turn, the angle read exactly, ±3 ulp and ±1e-13, at δ 10³ (every step the cap's) and 0.05 (every step its theorem's), each mesh closed: one count each (slow set).
- `chart_table::tests::a_whole_turn_counts_eight_on_an_angles_axis_and_one_on_a_lengths`; `a_poisoned_step_refuses_through_the_angular_count`.

**What moves.**
- Measured: `a_rim_corner_is_the_lifts`: the boss's sphere face 26 → 24 triangles at δ 0.3 and 1; the cut donut's torus faces 46 → 44 (δ 0.3) and 34 → 32 (δ 1). Their meridians, stored a quarter turn and one ulp, chord to the face's one row: 2 pieces, where π/4 cut them in 3.
- Measured: `the_one_slit_band::a_revolved_bands_meridians_chord_to_its_rows` (was `…_meshes_with_its_meridian_points_between_rows`): every revolved band now lays 2 rows against 2 meridian chords; its witness of a meridian point between rows had only the knife edge as its source.
- Measured: `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice` [554, 420] → [554, 358]: the half below its cut has a vacuous azimuth step, its quarter turn read 1.3e-14 long counted 3 at π/4 and counts 2 (lifted to 3 by `repeat_columns`), its rows laid at the wider cap. The half above has a finite step under the cap and does not move.
- Measured: a step that was capped while its theorem was live. A polar sphere face (latitudes 1.0 to π/2, r = 1) at δ 0.08 goes from 24 to 8 triangles, worst sampled deviation 0.305 δ → 0.585 δ, because `sphere_grid_steps` takes its aspect branch on the uncapped `h_u` (base measured before unit 6 merged; head unchanged after).
- The D9 goldens do not move.
- Derived, not measured: a capped arc between 45° and 50.625° takes one piece fewer.

**What rests on the cap, checked.** No certificate in `cert.rs` holds to π/4 and fails at 9π/32 (exact distances; the cone's chord sag at any Δu; the torus's integral-remainder bound over the triangle's own window); `cone_scale`'s rounding allowance covers 18 turns where it covered 20. `join`'s foot read tests its own range; `repeat_columns` searches for its column count; a torus face's copies a v period apart need three or more pieces a turn. A first pass at fewer pieces a turn is in `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`.

**With the cap at π/4** (`tesslane/cap-pi4-mutant-mesh` @ 70ffd55ea7, probe 47917675851, mesh with the slow set): 600 run, 594 passed, 6 failed, every one a count: the eighths pin, the margin row, the revolve row, the needle funnel, `a_rim_corner_is_the_lifts` and the revolved bands' row. The sweep half is on its way.

**Sweep: a round fraction of a turn a window is counted against, or π/4 cited as the kernel's cap** (`FRAC_PI_*`, `PI`, `TAU`, `Period::half()`, `TAU/k`, "π/4", "pi/4", "eighth of a turn", "45°"; crates' src and tests, tools, demos, benches, docs, work):
- `trimmed::reach_graded` `span <= FRAC_PI_2`: not this unit (`a-cone-faces-row-grading-turns-on-a-quarter-turn-window-read-to-its-last-bit`, with the review's citation added).
- `geom_brep::pcurve::ellipse_pcurve_on_plane` `⌈span/FRAC_PI_2⌉` segments: the same class, no production caller; filed `an-ellipse-pcurves-segment-count-is-a-ceiling-over-a-quarter-turn` (P3).
- `rotational::told_turns`' eighth: a certification width; `region::fixture_spline_of_arc`, `swap_rows`' `net`, `ring_path` fuzz: test fixtures.
- mesh tests: `perf1_torus_sizing` (asserts its steps sit under the cap), `revolves`, `issue685_nu1_sizing` and `review_m2_pr6_checkmesh_audit` comments: fixed.
- `tools/tess-meter` (INSTR's): four probes copy the cone schedule at the reviewed tree's π/4; the comments that named the kernel's constant beside it are fixed here (comment-only edits), and the copies are filed as `work/instr/tess-meters-review-probes-restate-the-reviewed-trees-pi-over-4-cap.md`. `mesh5_probe`'s module doc is the register they are listed in.
- `docs/PERF-1-SPEC.md` names `cap_angular`: a dispatch spec, history, untouched. Dated `work/` measurements quoting π/4 counts: history, untouched.
- Other "45°" and "octagon" hits are geometry (chamfers, octagonal caps, the tour's 8-gon channel), not the cap.

**Sweep: a realized width (a span over a count) feeding a count or another axis's step** (`/ n as f64`, `(u1 - u0) /`, `lever *`, `* hu|hv` in `crates/mesh/src`):
- The cone's row step: laid inside `AnalyticRow::lattice_rows` from the width the columns are counted at, never a realized column.
- `lattice_rows`' other arms and `sphere_grid_steps`' aspect branch: no realized width.
- `trimmed::lattice_candidates` (a node's clearance box) and `chart_table::cell_metric` (the CDT metric): the lattice that exists, not a count.
- `nurbs_cert::BandCounts::aspect` into the residual split's `ceil_count`: spline lane, by design, not angular.
- The chord schedule: piece counts read the row's widths and the carrier count's share `(b−a)·n/Δt`, a count.
Blind spot: a width carried through a struct field under another name; `Node.step`, `Side.steps` and `BandCounts` were read by hand.

**Hosted runs.** Gate on this head: 47922081492. Probes (`probe.yml`): 47904696080 @ 1994a7a034 (mesh + sweep, slow set; reading to follow); 47826538129 and 47827636489 @ c7453f1bab (mesh 529/529; sweep, editor-core, viewer, pncad, stl, step-import, step-export, pncad-py 8,506/8,506); 47835670773 @ 7ab2b94411 (mesh slow set: 634/636, the two then-held D9 rows); earlier heads' runs are in the PR's history. The reviewer ran sweep, stl, editor-core, viewer and step-import at `--profile ci` on 77cb6e9dda: 8,213 passed.

**Not run on this head:** the 1e-6 and 1e-12 ε rows, the budget meter and certificate falsifier, the tour, the nightly tess-budget baseline. No `[render]`.

Rows filed or added to: `an-ellipse-pcurves-segment-count-is-a-ceiling-over-a-quarter-turn` and INSTR's `tess-meters-review-probes-restate-the-reviewed-trees-pi-over-4-cap` (new); evidence on `the-curved-lanes-triangles-beside-an-off-lattice-chord-point-have-no-containment-bound`, `chords-axis-count-and-sizings-ceil-count-are-two-spellings-of-one-count`, `how-few-pieces-a-turn-the-angular-cap-can-allow`, `a-cone-faces-row-grading-turns-on-a-quarter-turn-window-read-to-its-last-bit`, `a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays` and INSIDE's `main-slow-since-7801-…`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B5dfWLYc1zfEJckHGw
