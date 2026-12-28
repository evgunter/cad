---
id: the-f64-cavity-gate-refuses-thirty-two-valid-shells
kind: issue
title: The shell's cavity gate asks the verdict door at f64, Probe and Sym<f64> — the switch waits on the engine rows, since asked today it refuses 32 valid shell rows (22 out of pairs, 8 uncertified on the departure arm, 2 on a refused carrier)
status: closed
opened: 2026-11-12
priority: P0
cost: E
pr: 9553
closed: 2026-12-17
refs: [a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget, the-certificate-runs-out-of-pairs-on-eight-finished-tour-bodies, the-certificate-refuses-a-plane-cap-on-a-torus-or-cone-wall-at-their-circle, departure-reads-no-curved-corner-off-its-shared-edge, the-at-rest-gate-certifies-embedding, the-shells-cavity-ask-costs-seconds-on-a-few-curved-faces-at-under-two-hundred-cells]
---

Split out of lane A of `the-at-rest-gate-certifies-embedding` (PR
6885), on the CLEAR orchestrator's ruling that the spec's ordering
covers this switch too: no gate that refuses valid bodies lands ahead
of the engine rows.

**The switch.** `topo::shell` `cavity_embedded` asks the verdict door
(`topo::clearance::embedded`) only where `CavityGate::at` answers
`Asks`, which is where the clearance measure answers: `Interval` and
`Sym<Interval>`. At `f64`, `Probe` and `Sym<f64>` it answers
`WaitsOnTheEngineRows`, and there a curved crossing still shells
silently wrong. The door itself answers at every certifying scalar; the
switch is this unit. When it lands:
- `CavityGate` goes, and `cavity_embedded` asks at every scalar that
  shells;
- `shell_cavity_embedded`'s coaxial row gains its f64 half: the vessel
  with a coaxial void refuses `CavityCrosses` at f64, on the Interval
  row's operand faces;
- its curved dumbbell (the arc-necked fixture, bulge −0.2, `t = 0.15`)
  gains its f64 half: it refuses `CavityCrosses`, the witness on the
  two neck walls. Measured on PR 6885's branch;
- the mutant "the shell's gate skipped at f64" reds both of those
  rows. The door's own f64 mutant already dies on
  `clearance::wiring_rows::the_verdict_door_answers_at_every_certifying_scalar`.

**What it will catch.** Two rows that pin main's behaviour turn into
refusals, and their pins move with the switch:
- `shell5_r2_probes::r2_a_thin_curved_wall_shells_silently_into_crossing_walls`
  pins the silent wrong shell, and will refuse `CavityCrosses`;
- `a_move_through_a_neighbour_inverts_the_body::the_shell_verb_refuses_the_crossing_at_its_closing_gate`
  will be refused `CavityCrosses` before its closing gate.

Three opened bodies that build at f64 and cross themselves, tier 3 `Ok`
(review of PR 10439, and measured again on its head):
- a ring of meridian (10, 0) (30, 0) (23, 6) (17, 6) mm opened at its top,
  from `t` = 1.96 mm on, where its two moved cones meet below the mouth.
  At `Interval` it refuses, since the inner edges of the rim have passed
  each other (`an_opened_face_is_no_wall`);
- a 30 × 30 × 25 mm block with a ball void of radius 5 mm, 3 mm under its
  opened top, at `t` = 3.1 and 4 mm: the void's skin stands out through the
  mouth. A box void in its place refuses;
- a cone of radius 30 mm under a flat opened top, its apex at 8 of 11 mm,
  at `t` = 2.9 to 4 mm. `Interval` refuses it at 2.9 and 3.

**What it waits on.** Asked at f64 on PR 6885's branch (local
`--profile ci` and hosted CI agree), the gate refused 32 valid bodies
that run at f64 only. They are the engine limits of the at-rest gate
row's table 1:

- **22 `Budget(Pairs { max_cell_pairs: 65536 })`:**
  - `cross_solid_apart::a_hollow_shelled_again_passes_the_census`;
  - `shell10_r2_probes`' two e2e rows;
  - `shell7_r2_probes::e2e_a_consumer_shells_classifies_measures_and_tessellates_tori`;
  - `shell7_seam_corner::a_two_arc_sphere_shells_to_its_closed_form`;
  - `shell8_r1_probes::r1_e2e_two_parts_one_body`, and `shell8_r2_probes`'
    consumer seat and three-solids rows;
  - `shell9_probe::sphere_grafted_body_is_tier_3_valid_before_and_after_the_closing_mint_which_shell_runs`;
  - `shell9_r2_probes::r2_e2e_two_arc_sphere_hollows_and_tessellates`;
  - six `shell_curved_mouth` rows: the bulging cap, the dome short of
    tangent, the spherical cap, the tangent dome, the void's cap, and
    opening a tangent dome;
  - `torax_axial::torax_the_torus_corners_survive_a_rigid_re_pose`;
  - `sf2b_axial::a_torus_belly_and_a_tangent_bullet_hollow_through_the_axial_door`;
  - `verbs_shell`'s full-period torus and its two record rows;
  - `editor-core`'s `lib_g17_shell_node::the_capped_vessel_opens_its_cap_into_a_seamed_band`.
- **8 `Uncertified`, arm `Departure`:**
  - `shell9_r1_probes::r1_drum_reverted_cavity_alone`;
  - `shell_curved_mouth::a_sphere_window_opens_to_a_ring_and_passes_tier_3`;
  - `spiric_rim::the_sectioned_vessel_hollows_to_its_measured_volume`;
  - the three `torax_axial` sphere-lune rows;
  - `shell7_seam_corner::a_collinear_cap_vertex_drum_shells_to_its_closed_form`;
  - `verbs_shell::a_dome_sectors_arc_bounded_end_walls_clear`.
- **2 refused at a window** ("a wall is a face whose carrier…"):
  `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges`
  and `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows`.

**Done when** every row above shells at f64 with the gate asking, and
the switch, the two f64 pins and the mutant land, with the two
crossings re-pinned to their refusals.

## Measured on main `2b68e8551c` (CLEAR, lane clear-corner2, 2026-11-13)

After PRs 6886, 6892, 6894 and 6902, the 32 rows asked at f64 through
the verdict door, with a local, uncommitted switch in `CavityGate::at`
(the rows' whole test modules, local `nextest`, opt 1). **15 now shell;
17 still refuse:**

- **9 `Budget(Pairs { max_cell_pairs: 65536 })`:**
  - `cross_solid_apart::a_hollow_shelled_again_passes_the_census`;
  - `shell7_r2_probes::e2e_a_consumer_shells_classifies_measures_and_tessellates_tori`;
  - `shell7_seam_corner::a_two_arc_sphere_shells_to_its_closed_form`;
  - `shell9_probe::sphere_grafted_body_is_tier_3_valid_before_and_after_the_closing_mint_which_shell_runs`;
  - `shell9_r2_probes::r2_e2e_two_arc_sphere_hollows_and_tessellates`;
  - three `shell_curved_mouth` rows: the dome short of tangent, the
    tangent dome, and opening a tangent dome;
  - `verbs_shell::the_full_period_torus_shells_solid_and_hollow_alike`.
- **6 `Uncertified`, arm `Departure`:**
  - the two drum rows, `shell9_r1_probes::r1_drum_reverted_cavity_alone`
    and `shell7_seam_corner::a_collinear_cap_vertex_drum_shells_to_its_closed_form`;
  - the three `torax_axial` sphere-lune rows;
  - `torax_axial::torax_the_torus_corners_survive_a_rigid_re_pose`,
    counted out of pairs above; it now refuses on the departure arm
    instead.
- **2 refused at a window:** the conical wedge and the three-quarter
  cone frustum, as above.

The 15 that shell: `shell10_r2_probes`' two e2e rows,
`shell8_r1_probes::r1_e2e_two_parts_one_body`, `shell8_r2_probes`'
consumer seat and three-solids rows, `shell_curved_mouth`'s bulging
cap, spherical cap, void's cap and sphere window,
`sf2b_axial::a_torus_belly_and_a_tangent_bullet_hollow_through_the_axial_door`,
`verbs_shell`'s two record rows and its dome sectors, `spiric_rim`'s
sectioned vessel, and `editor-core`'s capped vessel.

`departure-reads-no-curved-corner-off-its-shared-edge` traces the six
departure rows. Its lens reading makes two of the three lune rows shell
(`torax_the_sphere_lune_hollows_to_its_closed_form` and
`torax_the_sphere_lune_lifts_its_rims_onto_the_caps`), so on that
change 15 rows still refuse: 9 out of pairs, 4 on the departure arm
(the two drums, the two-arc lune, the torus belly re-posed), 2 at a
window.

## Measured on main `da49c63f` (EMBED, lane cavity-trace, 2026-11-18)

**Setup.**
- Main `da49c63f` (after PRs 7086, 7089, 7093 and 7105), f64.
- The sweep crate's cavity rows asked at f64 through a local,
  uncommitted `CavityGate` switch, which prints the verdict door's
  report, over the rows' whole test modules (230 tests).
- 14 fail. Two are the crossing pins, which move with the switch:
  `shell5_r2_probes::r2_a_thin_curved_wall_shells_silently_into_crossing_walls`
  and `a_move_through_a_neighbour_inverts_the_body::the_shell_verb_refuses_the_crossing_at_its_closing_gate`.
- **12 valid rows refuse**, in four classes. `editor-core`'s capped
  vessel was not re-run here; it shelled on 2026-11-13.

"Receipt" is discharged / refused / splits / outside / certified.

| row | refusal (faces, shared cell) | carriers | receipt | class |
|---|---|---|---|---|
| `shell7_seam_corner::a_two_arc_sphere_shells_to_its_closed_form` | `Budget(Pairs)`; spent on `1v1 × 2v1` across `Edge(1v1)` | sphere × sphere | 45,928 / 19,608 / 65,526 / 56 / 154 | pole |
| `shell9_probe::sphere_grafted_body_is_tier_3_valid_…` | the same | the same | the same | pole |
| `shell9_r2_probes::r2_e2e_two_arc_sphere_hollows_and_tessellates` | the same | the same | the same | pole |
| `shell_curved_mouth::a_tangent_dome_shells_at_its_tangent_circle` | `Budget(Pairs)`; spent on `1v1 × 2v1` across `Edge(1v1)` | sphere × sphere (beside two cylinders and a plane) | 45,835 / 19,701 / 65,523 / 0 / 79 | pole |
| `shell_curved_mouth::opening_a_tangent_dome_refuses_two_equidistant_roots` | the same | the same | the same | pole |
| `shell_curved_mouth::a_dome_short_of_tangent_shells_at_its_upper_root` | the same | the same | 45,881 / 19,655 / 65,523 / 17 / 85 | pole |
| `verbs_shell::the_full_period_torus_shells_solid_and_hollow_alike` | `Budget(Pairs)`; spent on `1v5 × 4v1`, `2v3 × 3v1` (no shared cell) | torus × torus, nested | 52,548 / 12,988 / 65,526 / 11,642 / 352 | nested tori |
| `shell7_r2_probes::e2e_a_consumer_shells_classifies_measures_and_tessellates_tori` | the same | the same | the same | nested tori |
| `cross_solid_apart::a_hollow_shelled_again_passes_the_census` | the same | the same | the same | nested tori |
| `torax_axial::torax_a_two_arc_lune_re_authors_its_equator_seam_and_hollows` | `Uncertified { 3v1, 4v1, Edge(6v1), Departure }` | sphere × sphere; plane caps | 120 / 21 / 131 / 24 / 16 | lune |
| `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges` | `Unsupported { "a face whose carrier window is not a finite rectangle", 1v1 }` | plane cap, hyperbola edge | empty | rational window |
| `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows` | the same | the same | empty | rational window |

**What moved since 2026-11-13:**
- **Out of pairs:** 9 then, 9 now, the same rows.
- **Departure:** 6 then (two drums, three lunes, the torus belly), 1
  now, the two-arc lune:
  - the lens reading (lane clear-corner2) shelled two lunes;
  - PR 7089 (`Reading::Conic`) shelled the drums;
  - PR 7093 (the cylinder's quadrant at a vertex alone) shelled the
    torus belly re-posed.
- **Window:** 2 then, the same 2 now.

**The classes**, one row each (traced there):

| class | rows | row | what fails |
|---|---:|---|---|
| **pole** | 6 | `a-sphere-face-whose-extent-stops-ulps-short-of-its-pole-never-places-the-pole` | The two sphere faces sharing a great circle split about 85k times at the pole and never certify. The rectangle is clipped to a stored extent 3 ulps below `π/2`, so the pole's collapsed side is skipped, the pole vertex is left loose, and `zero_of` returns `Local` at every depth. |
| **nested tori** | 3 | `nested-tori-a-thin-gap-apart-spend-the-pair-budget-on-box-distance` | Inner against outer torus, 0.025 apart and sharing nothing, are separated by box distance alone: about 77k splits to depth 22, certifying slowly, never refused. |
| **lune** | 1 | the departure row, `departure-reads-no-curved-corner-off-its-shared-edge` (trace added there) | The sphere faces read `Structural` beside the caps' off-axis circles. |
| **rational window** | 2 | `a-rational-edges-whole-span-enclosure-is-unbounded-so-its-face-has-no-window` | The cap's hyperbola is a rational quadratic, and its one-interval whole-span enclosure is unbounded, so the face's box and window are infinite. |

## Measured after the depth gap (EMBED, lane nested-tori, 2026-11-18)

Main `ff2319654` with
`nested-tori-a-thin-gap-apart-spend-the-pair-budget-on-box-distance`'s
change, the same 222 tests through the same local switch: **9 valid
rows refuse** (12 before). The three nested-tori rows shell; the six
pole rows, the lune and the two window rows refuse as in the table
above, and the two crossing pins still read `Crosses`.

## Carried by the switch (review of PR 6885)

- At `Probe` the switch puts the cavity sweep's samples into the K
  population (audit row F41). Run the k-probe sweep with it.
  - Since PR 7115, `face_extent` reads every vertex of a sphere or cone
    face against its chart's singular points in each cell
    (`singular_ends`), so a K-probe run that asks injectivity of such a
    face gains `chart_singularity_at_vertex` samples, two per vertex
    per cell on a sphere and one on a cone. None does today: the walk
    runs inside `k_stats::unlogged("F41")` and the cavity gate does not
    ask at `Probe`.
- The valid-shell rows of `shell_cavity_embedded.rs` (`holds`, `shells`)
  lost their `gap > 0` assertions in PR 6885, so the pot, the frustum,
  the Klein elbow and the tube at `Sym<Interval>` no longer show the
  gate ran on them. A gate skipped everywhere still dies on the vessel
  crossing rows. Put "the gate ran" back on them with the switch.
- `min_separation`'s F41 scope has no pin (no production caller reads
  it).

## Measured on `embed/pole` over main `ff2319654` (EMBED, lane pole, 2026-11-18)

The same switch and the same modules (222 tests, 302 cavities asked on
main). With `face_extent` reading a sphere face's pole off its vertex
(`a-sphere-face-whose-extent-stops-ulps-short-of-its-pole-never-places-the-pole`),
the six **pole** rows shell: the two-arc sphere's cavity at 526
discharged and 516 splits, the domes at 182 / 169 and 228 / 215.

**6 valid rows still refuse**, with the receipts of the table above:
the three nested tori, the two-arc lune and the two rational windows.
The two crossing pins fail as before. No other cavity's verdict or
receipt moved.


## Seam note: the two drum rows no longer shell (STRUT U2, PR 7941, 2026-12-01)

Tier 3 now checks maximal faces (check 12), and the collinear-cap drum's cap is one plane in three faces, so the drum is construction state and `shell` cannot take it.
- `shell7_seam_corner::a_collinear_cap_vertex_drum_shells_to_its_closed_form` is now `a_collinear_cap_vertex_drum_cavity_is_at_its_closed_form`: it keeps the direct door's half and has no `shell` half.
- `shell9_r1_probes::r1_drum_reverted_cavity_alone` loses its `shell` step.

Neither drum is a shell-path departure witness any longer. The other rows counted here are untouched.

Seam note (STRUT U2, PR 7941, 2026-12-02): check 12 now refuses hand-split curved faces at rest, so rows cited above that shelled a hand-split operand are retired or read at construction state:
- `shell7_seam_corner::a_two_arc_sphere_shells_to_its_closed_form` is now `a_two_arc_sphere_cavity_is_at_its_closed_form`, the direct door alone;
- `shell9_r2_probes::r2_e2e_two_arc_sphere_hollows_and_tessellates` is retired;
- `torax_axial::torax_a_two_arc_lune_re_authors_its_equator_seam_and_hollows` is retired;
- editor-core's `names::emit_shell::tests` are retired.

The two-arc lune's hollow rows in `self_intersection_proves_injectivity` now read a hollow assembled at construction state (`common::latitude_seam::split_hollow`). The dispositions are in `check-12-on-curved-pairs-refuses-hand-split-curved-fixtures-and-a-torus-lens` (PR 7941; `docs/doc-ledger/strut-leaves-the-tracker.md`).

## Measured on main `136648b158` (EMBEDGATE, lane f64-cavity, 2026-12-06)

**Setup.** The switch applied locally and uncommitted (`cavity_embedded`
asks at every scalar that shells), the verdict and receipt of every ask
printed. The cavity rows' whole modules: the 18 sweep modules this row
names, `shell_cavity_embedded`, and editor-core's `lib_g17_shell_node`
(242 tests, 333 cavities asked). Dev profile, topo at opt 0.

**Two valid bodies refuse**, so the switch does not land:

| row | refusal | receipt (discharged / splits) | traced to |
|---|---|---|---|
| `shell_curved_mouth::a_dome_short_of_tangent_shells_at_its_upper_root`, all three gaps (1e-12, 5e-10, 2e-8) | `Uncertified { 2v1 sphere, 3v1 cylinder, Edge(4v1), Departure }` | 18,429 / 26,615 at 1e-12; about 19 s each | the depth floor at the circle's seam vertex, at a crossing angle under about 3e-4; gaps 1e-6 and up certify. `work/embedchart/a-sphere-meeting-a-cylinder-at-a-shallow-angle-splits-to-the-depth-floor-at-the-circles-seam-vertex.md` |
| `shell7_r2_probes::p2_the_torus_at_a_thickness_approaching_its_minor_radius`, `t = 0.499_999` | `Budget(Pairs { 65536 })` on `3v1 × 4v1` | 27,300 / 65,533; about 80 s | the cavity's two half tubes (minor radius 1e-6) are cut along the major circle until the budget runs out. The test only prints a refusal, so it stays green. `work/embedwalk/a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget.md` |

On 2026-11-18 the domes shelled with the gate asking (lane pole). Their
cavities then had two sphere faces (the table of that date refuses on
`1v1 × 2v1`, sphere × sphere); today the operand is three full-turn
faces, one per carrier, so the near-tangent circle runs through a seam
vertex. Which change moved them was not bisected.

Every row the earlier sections list as refusing now shells, or is
retired: the six pole rows, the three nested tori, the two-arc lune
(retired by STRUT), and both rational windows.

**The two crossing pins:**
- `shell5_r2_probes::r2_a_thin_curved_wall_shells_silently_into_crossing_walls`
  reds as predicted: `CavityCrosses { 1v3, 3v1 }`, distance 5e-16.
- `a_move_through_a_neighbour_inverts_the_body::the_shell_verb_refuses_the_crossing_at_its_closing_gate`
  stays green: its two crossing walls (the frustum at 0.15, the tube at
  0.25) never reach the verdict door. Three of the test's five shells
  are asked (all `Embedded`), and the crossing two refuse `NotValid`
  before it, as on main. Its pin does not move with the switch.

**Time.** The 242 tests sum to 84 s on main and 337 s with the switch
(run one at a time). Nearly all of it is the door's sweep, not the
cavity's tier 3 battery (4 to 22 ms) or its windows (under 60 ms):
`work/embedwalk/the-shells-cavity-ask-costs-seconds-on-a-few-curved-faces-at-under-two-hundred-cells.md`.
23 tests go from under 1 s to over it, so the switch must move them
to the slow set:

| main (s) | switch (s) | test |
|---:|---:|---|
| 0.25 | 83.9 | `shell7_r2_probes::p2_the_torus_at_a_thickness_approaching_its_minor_radius` |
| 0.30 | 18.9 | `shell_curved_mouth::a_dome_short_of_tangent_shells_at_its_upper_root` (refuses) |
| 0.88 | 17.5 | `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges` |
| 0.45 | 17.2 | `verbs_shell::the_klein_wall_pair_seals_to_its_measured_volume_and_opens_to_the_hand_built_tube` |
| 0.57 | 16.5 | `spiric_rim::the_elbow_hollows_to_its_measured_volume` |
| 0.64 | 14.7 | `verbs_shell::the_hand_built_klein_wall_hollows_past_ring_nesting_to_its_measured_volume` |
| 0.95 | 9.5 | `shell7_r2_probes::p6_an_independent_corpus_differential` |
| 0.38 | 8.7 | `torax_axial::torax_the_klein_elbow_hollows_to_its_measured_volume` |
| 0.22 | 8.4 | `verbs_shell::the_klein_elbow_opens_at_one_cap_to_its_measured_volume` |
| 0.33 | 6.3 | `shell7_seam_corner::a_partial_two_arc_torus_hollows_to_its_measured_volume` |
| 0.28 | 6.2 | `shell7_r2_probes::e2e_a_consumer_shells_classifies_measures_and_tessellates_tori` |
| 0.63 | 5.7 | `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows` |
| 0.26 | 4.0 | `shell7_r2_probes::p3_the_seam_decide_at_small_major_radii` |
| 0.26 | 3.2 | `shell7_seam_corner::the_seam_vertex_at_each_minor_angle_shells_to_the_closed_form` |
| 0.24 | 2.6 | `shell9_r1_probes::r1_hunt_the_pcurve_arm` |
| 0.08 | 2.6 | `torax_axial::torax_the_sphere_lune_lifts_its_rims_onto_the_caps` |
| 0.23 | 2.6 | `verbs_shell::the_full_period_torus_shells_solid_and_hollow_alike` |
| 0.30 | 1.9 | `cross_solid_apart::a_hollow_shelled_again_passes_the_census` |
| 0.35 | 1.8 | `verbs_shell::a_bowl_sectors_spiric_bounded_end_walls_clear` |
| 0.91 | 1.5 | `verbs_shell::the_record_reads_against_the_body_on_every_arm` |
| 0.09 | 1.3 | `torax_axial::torax_the_sphere_lune_hollows_to_its_closed_form` |
| 0.56 | 1.0 | `spiric_rim::the_sectioned_vessel_hollows_to_its_measured_volume` |
| 0.84 | 1.0 | `shell8_r2_probes::r2_e2e_consumer_seat` |

Main's column is a parallel run on the same box; the switch's column
is the run with `--no-capture`, one test at a time.

**Blind spot.** A test that accepts a refusal (as `p2` does) reds on
no refusal, so the refusals here are read from the printed verdicts of
all 333 asks, not from test failures. Only the cavity modules this row
names were run; a shell reached from another module (the tour, the
wild corpus, other suites) was not asked.

## Measured on main (2026-12-09, the budget re-measure)

This is evidence from `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`'s `## Measured (2026-12-09)`. The harness is main `47fbdfc848` with a log-and-pass gate ask: each finished solid that holds no record asks `clearance::embedded` at depth 40 and 65,536 pairs. It lives on `embedwalk/budget-remeasure-instrument`, which is not for merge. Each test below has at least one body refusing on the budget. Each is routed here by its family and by the refusing pair's shape (shared edges, shared vertices, nearest vertex distance); none is traced pair by pair.

The hollowed cone bodies (a cavity cap against its cone, and the three-quarter frustum and conical wedge hollows) refuse `Budget(Depth)` Plane/Cone at the at-rest gate's ask, as they do at the cavity ask.

- `sweep` `a_cone_cavitys_cap_holds_across_its_hyperbola::the_hollows_refuse_whole_at_the_depth_budget_by_an_outer_plane_and_the_cavitys_cone`: Depth Plane/Cone
- `sweep` `a_cone_cavitys_cap_holds_across_its_hyperbola::the_three_quarter_frustums_cavity_cap_and_cone_hold_across_their_hyperbola`: Depth Plane/Cone
- `sweep` `a_cone_cavitys_cap_holds_across_its_hyperbola::the_wedges_cavity_cap_and_cone_hold_across_their_hyperbola`: Depth Plane/Cone
- `sweep` `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges`: Depth Plane/Cone
- `sweep` `shell7_r1_diff::shell7_r1_diff_corpus`: Depth Plane/Cone
- `sweep` `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows`: Depth Plane/Cone

## Trigger fired (2026-12-10, EMBEDWALK, PR 8769)

This row was parked on
`a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget`,
which PR 8769 closes: the thin torus and rod a thousand ε round are
`Embedded` turned off their stored pose at the default ε and `1e-6`.
With its only blocker closed the row is open, not parked. Whether the
switch still waits on other engine rows is this program's to
re-measure; EMBEDWALK has not asked the shell's cavity gate.


## The switch parts the two lanes' records (BOXFINISH lane-partings, 2026-12-13)

Run on main `6de718b296`. The corpus documents `vessel` and `cup`
(a `Shell` each) record differently at their `f64` witness and at its
replay on the zero-width box at the nominal, and the cause is this
switch.

- **The trace.** A backtrace at `session_box_reach`'s decision shows
  one extra call at the box lane, from `topo::shell::cavity_embedded`
  through `topo::validate::geometric`. `f64` never reaches it, because
  `CavityGate::at::<f64>()` answers `WaitsOnTheEngineRows`. So the box
  lane's `Shell` row carries the cavity's tier-3 battery and the
  embedding question that `f64` never asks: 3,127 entries inserted at
  `vessel`'s first difference, and 823 at `cup`'s.
- **The demonstration.** With `CavityGate::at` answering
  `WaitsOnTheEngineRows` at both lanes, both documents' records are
  equal.

So until the switch lands, a shelled document's witness cannot
certify at its own nominal. The parity test
(`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`)
pins `vessel` and `cup` to this row; the switch removes both pins.

## Measured on the gate's landing census (2026-12-15): the two window rows

This census covers PR 9341's closure reds that the closure run (run
49464544852) never reached. On `embedgate/gate` `9c2e89f274`, in CI's
closure config, the two rows refused at a window above now refuse on
the pair budget at the shell's cavity finish:
- `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges`
  is refused `ShellError::NotValid { EmbeddingUncertified { Budget {
  Pairs { 65,536 } }, 2v1, 9v1 } }`
  (`crates/sweep/tests/sf2b_r2_probes.rs:234`, "conical wedge a quarter
  turn");
- `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows` is
  refused the same, at `2v1`/`9v1`
  (`crates/sweep/tests/shell7_seam_corner.rs:838`).

Each takes about a minute at opt-level 1. Both shell on main
`adb627477f`. The window refusal of 2026-11-13 no longer stands, so
"Window: 2" above is now 0, and these two join the out-of-pairs rows.
Their pair has not been traced.

## Measured on the gate with PR 9532 and PR 9539 (EMBEDGATE, 2026-12-17)

**Setup.** This ran in scratch, never pushed: `origin/embedgate/gate` (with PR 9532, per-piece walks) merged with PR 9539 (the work bound in decisions). The switch was applied: `CavityGate::at` answers `Asks` at every scalar, and every ask's verdict and receipt was printed. The run covered every shell-family `sweep::all` module, plus `a_cone_cavitys_cap_holds_across_its_hyperbola`, `a_move_through_a_neighbour_inverts_the_body` and editor-core's `lib_g17_shell_node`: 331 tests, slow set included, at `--profile ci`.

**No valid shell refuses at the cavity ask.** Of 609 asks, 601 are `Embedded` and 8 are `Crosses`. None refuses: no `Budget`, no `Decisions`, no `Uncertified`, no refused window.
- The 8 crossings are the crossing rows: `shell_cavity_embedded`'s two crossing fixtures (7 asks), and `shell5_r2_probes::r2_a_thin_curved_wall_shells_silently_into_crossing_walls`. That one goes red as this row predicts: `CavityCrosses { 1v3, 3v1 }`, distance 5e-16. Its pin moves with the switch.
- This row names 16 of its 32 rows in full. The 11 of those that still exist and ask a cavity are all `Embedded`, and `r1_drum_reverted_cavity_alone` passes asking none.
- The rest it names by module: `shell10_r2_probes`' two e2e rows, `shell8_r2_probes`' two, six `shell_curved_mouth` rows, the three `torax_axial` sphere-lune rows, and `verbs_shell`'s three. All of those modules were run, and no ask in them refuses.
- Four no longer exist on the gate: `a_two_arc_sphere_shells_to_its_closed_form`, `sphere_grafted_body_is_tier_3_valid_…`, `r2_e2e_two_arc_sphere_hollows_and_tessellates` and `a_collinear_cap_vertex_drum_shells_to_its_closed_form`.
- The two cone rows (`sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges`, `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows`) also ask `Embedded`. They fail later, at the at-rest gate on the assembled thin solid, `Budget { Pairs }`.

**Six rows fail with the switch, and each fails the same way on the gate without it** (run there by name):
- the three `a_cone_cavitys_cap_holds_across_its_hyperbola` hollows, the conical wedge and the three-quarter frustum, each at the at-rest gate's finish, `the question examined 65536 cell pairs, its budget`;
- `shell_cavity_embedded::a_cavity_the_engine_cannot_certify_refuses_uncertified`: its cut is refused `Uncertified { Departure }` at the finish, before any cavity is asked.

None of these is the cavity gate's, so the switch now waits only on its own pins: the f64 halves, the mutant, and the crossing pin re-pinned.

## Closed (2026-12-17, PR 9553)

The switch landed as the unit this row describes, on the gate measured
above:
- `CavityGate` is gone, and `topo::shell`'s `cavity_embedded` asks the
  verdict door at every scalar that shells (`crates/topo/src/shell.rs`).
- `shell_cavity_embedded::a_void_dilated_through_the_curved_wall_refuses_with_a_witness`
  gains its f64 half: the f64 build refuses `CavityCrosses`, its witness
  on the Interval rebuild's faces.
- `shell_cavity_embedded::the_curved_dumbbell_refuses_its_neck_at_f64` is
  the dumbbell's f64 half: `CavityCrosses` at a coincidence on two
  cylinder neck walls. It takes about 41 s at opt-level 1, almost all of
  it the build (42 s with the cavity unasked), so it is in the slow set.
- `shell5_r2_probes::r2_a_thin_curved_wall_shells_silently_into_crossing_walls`
  is now `r2_a_thin_curved_wall_refuses_its_crossing_walls_at_the_cavity`:
  `CavityCrosses`, the witness a cylinder wall and a planar cap.
- **The mutant.** With the gate's `shell.rs` restored (the f64 skip), the
  coaxial f64 half, the f64 dumbbell and the shell5 row go red, and every
  other `shell_cavity_embedded` and `shell5_r2_probes` row keeps its
  verdict.
- `a_move_through_a_neighbour_inverts_the_body::the_shell_verb_refuses_the_crossing_at_its_closing_gate`
  did not move: it passes unchanged with the switch. It pins a
  `NotValid` refusal (rings outside), and that pin cannot tell a
  `NotValid` raised at the finish (`finish::fed`) from one raised
  through the cavity's question, so it does not say where the crossing
  refused.

The coaxial f64 half and the f64 dumbbell are slow-set rows, so per PR
the mutant dies only on the shell5 row; the other two kill it at
night and on a PR that edits their file.

Asking at f64 costs the curved shell rows 10–60 % more time, run alone
at `--test-threads 1` (for example `shell9_r1_probes::r1_hunt_the_pcurve_arm`
1.8 s to 2.8 s, `verbs_shell::the_klein_wall_pair_…` 3.1 s to 4.1 s).
The three rows red with and without the switch are red on the gate
itself: the conical wedge, the three-quarter frustum, and
`a_cavity_the_engine_cannot_certify_refuses_uncertified`.
