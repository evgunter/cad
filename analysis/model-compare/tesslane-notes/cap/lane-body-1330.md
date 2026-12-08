(angular-cap implementer) PR BODY for 8686, in full (replaces the previous).

## The angular cap is a width off the round fractions of a turn, applied once where a window is counted

The angular cap was π/4, an eighth of a turn, applied inside the step functions (`cap_angular`, and `sagitta_step`'s vacuous branch). Bodies are built in quarter, half and whole turns, so wherever δ was large against a radius a window was a whole number of capped steps, and its count was decided by the last bit of how the window was read or stored. The filed case (`a-quarter-arcs-chord-count-sits-on-the-capped-steps-ceiling-edge`) is a fillet slit stored as π/2 + 5 ulp, measured on PROFILE's unmerged tree (PR 7454, a circle lowered to one segment); every door on main stores that span as π/2 exactly (six builds probed: revolved bands, the fillet door at 2 to 5 arcs), and this PR fixes no stored span. On this tree the knife edge shows where a window is read: the curved lane reads a fillet band's quarter turn a few ulps long and laid 3 rows against the slit's 2 chords, and a needle cone's quarter-turn window reads 1.3e-14 long and took 3 columns at π/4. Unit 6 (PR 8613) retires `curved.rs`; the curved-lane figures are this tree's, and the moved rows are re-measured once main is merged in.

**The value.** `MAX_ANGULAR_STEP = turn·(N + 1)/N²` with N = 8 pieces a turn, 9π/32, written as derived. Any width strictly between turn/8 and turn/7 keeps a whole turn at eight pieces; with x = (turn/N)/cap, a window of k Nths of a turn sits k(1 − x) pieces under its count's edge and 1 − k(1 − x) over the edge below, and balancing the tightest of each gives x = N/(N + 1): every margin at least 1/(N + 1) of a piece, for windows up to a whole turn. The fractions of a turn now on a count's edge are the multiples of 9/64 only: none with a denominator up to 12, 9/16 the first; no whole-degree angle, the nearest 152° and 253° at 0.0025 of a piece. Counts stay the ceiling with nothing added; no ε is read.

**Applied once.** Step functions return their theorem's step: `sagitta_step` is 2·acos(1 − δ/ρ) up to a whole turn at δ = 2ρ and +∞ past it; the ellipse, spiric, sphere, torus and spindle steps are uncapped. The cap lives in `sizing::turn_step`, the lesser of a step and the cap; a step that is not a length passes as it is, so the count that reads it refuses with its own span (`f64::min` would answer the cap for a NaN). Three readers take it: a face's lattice counts through `turn_count` (the ceiling over that width) on each axis `Surface::angle_periods` says is an angle (`AnalyticRow::counts`: the curved lane's columns and rows, the trimmed lane's columns, the sphere/torus/spindle rows, and the circle/ellipse/spiric chord counts); the chord schedule's pieces take their width on an angle's axis (`chords::FaceLattice::widths`); a cone's rows are laid at ρ_max times it. NURBS counts and the ruled charts' slant counts keep the plain ceiling. `scripts/gates/angular-cap-one-home.sh` reds if production code names the cap anywhere but its definition and `turn_step` (it cannot see the value written without the name).

**Rows.**
- `sizing::tests::every_step_function_answers_its_theorem_past_the_cap`: each step function past the cap against its closed form and its bound (the sagitta to a whole turn and vacuous; ellipse, spiric, cone, sphere both branches, torus). Red if any caps its own answer.
- `every_whole_eighth_sits_a_ninth_of_a_piece_off_its_counts_edges`: the margin for k = 1..8, red under a cap anywhere else in (turn/8, turn/7). `a_whole_eighth_of_a_turn_counts_alike_however_it_was_read`: 2, 4, 8 at exact, ±ulps, ±1e-9.
- `a_fraction_of_a_turn_counts_alike::a_revolve_by_a_whole_fraction_of_a_turn_meshes_alike_however_it_was_read`: a cylinder, a cone to its apex and a ball revolved ¼, ½, ¾ turn, the angle read exactly, ±3 ulp and ±1e-13, at δ 10³ and 0.5: one count each (slow set).
- `chart_table::tests::a_whole_turn_counts_eight_on_an_angles_axis_and_one_on_a_lengths`.
- `a_poisoned_step_refuses_through_the_angular_count`.
With the cap at π/4 the margin row, the eighths pin, the revolve row, the needle funnel and both `the_one_slit_band` rows (3 rows against 2 chords) go red.

**What moves.**
- Measured: `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice` [554, 420] → [554, 358]. The half above has a finite step under the cap and does not move; the half below has a vacuous azimuth step, its quarter turn read 1.3e-14 long counted 3 at π/4 and counts 2 (lifted to 3 by `repeat_columns`), and its rows are laid at the wider cap.
- Measured: D9 goldens, the filleted holes (three arcs at δ 1e-3 and 3e-4, five arcs at 3e-3 and 1e-3): the band's rows 3 → 2, equal to its slit's chords. Re-baselined after unit 6.
- Measured: a step that was capped while its theorem was live. A polar sphere face (latitudes 1.0 to π/2, r = 1) at δ 0.08 goes from 24 to 8 triangles, worst sampled deviation 0.305 δ → 0.585 δ: `sphere_grid_steps` takes its aspect branch on the uncapped `h_u`. At δ 0.04, 0.02 and 0.2 it is unchanged.
- `the_one_slit_band.rs` now pins that a band's quarter-arc meridians take as many chords as it lays rows; its old witness of a meridian point between rows had only this knife edge as its source on main's doors, and its reach assertion, which a regular lattice cannot fail, is gone.
- Derived, not measured: a capped arc between 45° and 50.625° takes one piece fewer.

**What rests on the cap, checked.** No certificate in `cert.rs` holds to π/4 and fails at 9π/32 (exact distances; the cone's chord sag at any Δu; the torus's integral-remainder bound over the triangle's own window); `cone_scale`'s rounding allowance covers 18 turns where it covered 20. The boundary walk's unwrapping needs consecutive points under half a turn; `join`'s foot read tests its own range; `repeat_columns` searches for its count; a full revolve's seam and a torus's v-period copies need three or more pieces a turn. A first pass at fewer pieces a turn is in `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`.

**Sweep: a round fraction of a turn a window is counted against, or π/4 cited as the kernel's cap** (`FRAC_PI_*`, `PI`, `TAU`, `Period::half()`, `TAU/k`, "π/4", "pi/4", "eighth of a turn", "45°"; crates' src and tests, tools, demos, benches, docs, work):
- `trimmed::reach_graded` `span <= FRAC_PI_2`: not this unit (`a-cone-faces-row-grading-turns-on-a-quarter-turn-window-read-to-its-last-bit`, with this review's citation added).
- `walk::unwrap_tie` and `band_columns` quarter-turn zones: rounding zones on meridians and columns, not counts.
- `geom_brep::pcurve::ellipse_pcurve_on_plane` `⌈span/FRAC_PI_2⌉` segments: the same class, no production caller; filed `an-ellipse-pcurves-segment-count-is-a-ceiling-over-a-quarter-turn` (P3).
- `rotational::told_turns`' eighth: a certification width; `region::fixture_spline_of_arc`, `swap_rows`' `net`, `ring_path` fuzz: test fixtures.
- mesh tests: `perf1_torus_sizing` (now asserts its steps sit under the cap), `revolves` (32/27 and 16/9 of the cap), `issue685_nu1_sizing` and `review_m2_pr6_checkmesh_audit` comments: fixed.
- `tools/tess-meter` (INSTR's): `r1_mesh5_reach`, `r1_mesh5_premise`, `mesh5_probe`, `mesh5_r2probe` copy the cone schedule at the reviewed tree's π/4; the comments that named the kernel's constant beside it are fixed here (comment-only edits in their files), and the copies are filed as `work/instr/tess-meters-review-probes-restate-the-reviewed-trees-pi-over-4-cap.md`. `mesh5_probe`'s module doc is the register those copies are listed in.
- `docs/PERF-1-SPEC.md` names `cap_angular` and the deleted torus row: a dispatch spec, history, untouched. Dated `work/` measurements quoting π/4 counts: history, untouched.
- Other "45°", "octagon" hits are geometry (chamfers, octagonal caps, the tour's 8-gon channel), not the cap.

**Sweep: a realized width (a span over a count) feeding a count or another axis's step** (`/ n as f64`, `(u1 - u0) /`, `lever *`, `* hu|hv` in `crates/mesh/src`):
- `chart_table::lattice_steps`, the cone's row step: now the asked width, `turn_step(hu)`.
- `chart_table::lattice_rows` and `sphere_grid_steps`' aspect branch: no realized width.
- `trimmed::lattice_candidates` (a node's clearance box), `chart_table::cell_metric` and `curved::grid_counts`' aspect (the CDT metric): the lattice that exists, not a count.
- `nurbs_cert::BandCounts::aspect` into the residual split's `ceil_count`: spline lane, by design, not angular.
- The chord schedule: piece counts read `FaceLattice::widths` (the asked width) and the carrier count's share `(b−a)·n/Δt`, a count.
- `rows_at_steps`: not on this tree.
Blind spot: a width carried through a struct field under another name; `Node.step`, `Side.steps` and `BandCounts` were read by hand.

**Hosted runs** (`probe.yml`; the PR is a draft, so no gate has run on any head):
- 47775883683 @ fa0a428426: sweep, editor-core, viewer, pncad, stl, step-import, step-export, pncad-py, default set: green.
- 47779134523 @ fa0a428426: mesh with the slow set: 605/608, the funnel (then the realized-column row step, since ruled out) and the two D9 rows red.
- 47801185393 @ 77cb6e9dda: mesh, default set: 526/526.
- 47826538129 @ c7453f1bab (this head): mesh, default set: 529/529.
- 47827636489 @ c7453f1bab (this head): sweep, editor-core, viewer, pncad, stl, step-import, step-export, pncad-py, default set: 8,506/8,506.
- 47782739859 @ fa0a428426 and 47786714640 @ the base: one slow row timed alone (evidence on INSIDE's slow-row item).
The reviewer ran sweep, stl, editor-core, viewer and step-import at `--profile ci`, default ε, on 77cb6e9dda: 8,213 passed, 0 failed.

**Not run on this head:** the 1e-6 and 1e-12 ε rows, mesh's slow set, the budget meter and certificate falsifier, the tour, and the nightly tess-budget baseline, whose `nu`/`nv`/`triangles` columns move where a band's rows went 3 → 2. No `[render]`.

Rows filed or added to: `an-ellipse-pcurves-segment-count-is-a-ceiling-over-a-quarter-turn` and INSTR's `tess-meters-review-probes-restate-the-reviewed-trees-pi-over-4-cap` (new); evidence on `the-curved-lanes-triangles-beside-an-off-lattice-chord-point-have-no-containment-bound`, `chords-axis-count-and-sizings-ceil-count-are-two-spellings-of-one-count`, `how-few-pieces-a-turn-the-angular-cap-can-allow`, `a-cone-faces-row-grading-turns-on-a-quarter-turn-window-read-to-its-last-bit`, `a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays` and INSIDE's `main-slow-since-7801-…`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B5dfWLYc1zfEJckHGw
