(angular-cap implementer) FROZEN: 2b9c0a0fd7 (code unchanged since 77cb6e9dda, hosted mesh probe 47801185393 526/526 on that; the last commit is a work/ evidence line). (a)–(e) were done before your 10:22Z message reached me (see my 10:3xZ report: gate `scripts/gates/angular-cap-one-home.sh`, evidence line, README sentence, width sweep, funnel re-pinned [554, 358] with the halves named). (g): the row is named in work/inside/main-slow-since-7801-...; timings appended there (602.4 s base alone run 47786714640, 705.7 s branch alone 47782739859, 632.7 s in the full slow probe 47779134523; two main attempts cancelled, 47782700889 and 47786656882). No run in flight. (f): corrected PR body follows in full; it replaces the earlier one.

## The angular cap is a width off the round fractions of a turn, applied once where a window is counted

The angular cap was π/4, an eighth of a turn, applied inside the step functions (`cap_angular`, and `sagitta_step`'s vacuous branch). Bodies are built in quarter, half and whole turns, so wherever δ was large against a radius a window was a whole number of capped steps and its count was decided by the last bit of how the window was read or stored. The filed case (`a-quarter-arcs-chord-count-sits-on-the-capped-steps-ceiling-edge`) is a fillet slit stored as π/2 + 5 ulp, measured on PROFILE's unmerged tree (PR 7454, a circle lowered to one segment); every door on main stores that span as π/2 exactly (six builds probed: revolved bands, the fillet door at 2 to 5 arcs). On this tree the knife edge shows where a window is read, not stored: the curved lane reads a fillet band's quarter turn a few ulps long and lays 3 rows against the slit's 2 chords, and a needle cone's quarter-turn window reads 1.3e-14 long and takes 3 columns at π/4. Unit 6 (PR 8613) retires `curved.rs`; the curved-lane figures here are this tree's, and the rows are re-measured after main is merged in.

**The value.** `MAX_ANGULAR_STEP = turn·(N + 1)/N²` with `PIECES_PER_TURN` N = 8, 9π/32, written as derived. Any width strictly between turn/8 and turn/7 keeps a whole turn at eight pieces; with x = (turn/N)/cap, a window of k Nths of a turn sits k(1 − x) pieces under its count's edge and 1 − k(1 − x) over the edge below, and balancing the tightest of each gives x = N/(N + 1), every margin at least 1/(N + 1) of a piece. Counts stay the ceiling with nothing added; no ε is read.

**Applied once.** Step functions return their theorem's step: `sagitta_step` is 2·acos(1 − δ/ρ) up to a whole turn at δ = 2ρ and +∞ past it; the ellipse, spiric, sphere, torus and spindle steps are uncapped. The cap lives in `sizing::turn_step`, the lesser of a step and the cap after `ceil_count`'s refusal of a step that is not a length (`f64::min` would answer the cap for a NaN). A face's lattice counts every angular window through `turn_count`, the ceiling over that width (the curved lane's columns and rows, the trimmed lane's columns, the sphere/torus/spindle rows, the circle/ellipse/spiric chord counts); the chord schedule's sides read the same width through `chords::FaceLattice::widths` on each axis the chart row says is an angle; a cone's rows are laid at ρ_max times that width. NURBS counts and the ruled charts' slant counts keep the plain ceiling. `scripts/gates/angular-cap-one-home.sh` reds if production code names the cap anywhere but its definition and `turn_step` (it cannot see the value written without the name).

**What the π/4 mutant reds** (cap restored to π/4, this tree): `sizing::tests::a_whole_eighth_of_a_turn_counts_alike_however_it_was_read` (a quarter turn read 1e-9 long counts 3), and `the_one_slit_band::a_revolved_bands_meridians_chord_to_its_rows` and `a_filleted_holes_one_slit_band_chords_its_slit_to_its_rows` (3 rows against 2 meridian chords).

**What moves**, measured on this tree:
- `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice` [554, 420] → [554, 358]. The half above the cut has a finite step under the cap and does not move. The half below has a vacuous azimuth step; its quarter-turn window, read 1.3e-14 long, counted 3 at π/4 and counts 2 (lifted to 3 by `repeat_columns`), and its rows are laid at the wider cap.
- D9 goldens, the filleted holes (three arcs at δ 1e-3 and 3e-4, five arcs at 3e-3 and 1e-3): the band's rows 3 → 2, equal to its slit's chords. Re-baselined after unit 6.
- `the_one_slit_band.rs` now pins that a band's quarter-arc meridians take as many chords as it lays rows; its old witness of a meridian point between rows had only this knife edge as its source on main's doors.
- A capped arc between 45° and 50.625° takes one piece fewer.

**What rests on the cap, checked.** No certificate in `cert.rs` holds to π/4 and fails at 9π/32 (exact distances; the cone's chord sag at any Δu; the torus's integral-remainder bound over the triangle's own window); `cone_scale`'s rounding allowance covers 18 turns where it covered 20. The boundary walk's unwrapping needs consecutive points under half a turn; `join`'s foot read tests its own range; `repeat_columns` searches for its count; a full revolve's seam and a torus's v-period copies need three or more pieces a turn.

**Sweep: a round fraction of a turn a window is counted against** (`FRAC_PI_*`, `PI`, `TAU`, `Period::half()`, `TAU/k`, decimals; mesh, geom-brep, topo, sweep, viewer, tools, demos):
- `trimmed::reach_graded` `span <= FRAC_PI_2`: not this unit (`a-cone-faces-row-grading-turns-on-a-quarter-turn-window-read-to-its-last-bit`).
- `walk::unwrap_tie` and `band_columns` quarter-turn zones: rounding zones on meridians and columns, not counts.
- `geom_brep::pcurve::ellipse_pcurve_on_plane` `⌈span/FRAC_PI_2⌉` segments: same class, no production caller; filed `an-ellipse-pcurves-segment-count-is-a-ceiling-over-a-quarter-turn` (P3).
- `rotational::told_turns` eighth: a certification width, not a count; `region::fixture_spline_of_arc`, `swap_rows`' `net`, `ring_path` fuzz: test fixtures.
- `tools/tess-meter` r1_mesh5_reach, r1_mesh5_premise, mesh5_probe: copies of the reviewed tree's π/4 schedule, registered as a stale copy class; no assertion reads the kernel's cap.

**Sweep: a realized width (a span over a count) feeding a count or another axis's step** (`/ n as f64`, `(u1 - u0) /`, `lever *`, `* hu|hv` in `crates/mesh/src`):
- `chart_table::lattice_steps`, the cone's row step: read the realized column before this change's review; now the asked width, `turn_step(u1 − u0, hu)`.
- `chart_table::lattice_rows` (sphere/torus/spindle `turn_count`; cone rows from the row step): no realized width.
- `sphere_grid_steps`' aspect branch: compares theorem steps; no realized width.
- `trimmed::lattice_candidates`, a node's clearance box from the realized column: the lattice that exists, not a count.
- `chart_table::cell_metric`, `curved::grid_counts`' aspect: the realized cell's aspect into the CDT metric, not a count.
- `nurbs_cert::BandCounts::aspect` into the residual split's `ceil_count`: spline lane, by design, not angular.
- The chord schedule: piece counts read `FaceLattice::widths` (the asked width) and the carrier count's share `(b−a)·n/Δt`, a count, not a width.
- `rows_at_steps`: not on this tree.
Blind spot: a width carried through a struct field under another name; `Node.step`, `Side.steps` and `BandCounts` were read by hand.

Rows filed or added to: `an-ellipse-pcurves-segment-count-is-a-ceiling-over-a-quarter-turn` (new); evidence on `the-curved-lanes-triangles-beside-an-off-lattice-chord-point-have-no-containment-bound`, `chords-axis-count-and-sizings-ceil-count-are-two-spellings-of-one-count`, `how-few-pieces-a-turn-the-angular-cap-can-allow` (a first pass at N = 6 and 4) and INSIDE's `main-slow-since-7801-…` (the quadric row's hosted timings).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B5dfWLYc1zfEJckHGw
