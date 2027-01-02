---
id: the-f64-cavity-gate-refuses-thirty-two-valid-shells
kind: issue
title: The shell's cavity gate asks the verdict door at f64, Probe and Sym<f64> — the switch waits on the engine rows, since asked today it refuses 32 valid shell rows (22 out of pairs, 8 uncertified on the departure arm, 2 on a refused carrier)
status: open
opened: 2026-11-12
priority: P0
cost: H
refs: [the-verdict-door-probes-a-crossing-only-at-a-candidates-root-and-the-depth-floor, a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget, the-certificate-runs-out-of-pairs-on-eight-finished-tour-bodies, the-certificate-refuses-a-plane-cap-on-a-torus-or-cone-wall-at-their-circle, departure-reads-no-curved-corner-off-its-shared-edge, the-at-rest-gate-certifies-embedding, the-shells-cavity-ask-costs-seconds-on-a-few-curved-faces-at-under-two-hundred-cells]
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

**What asks already.** Where `wall_clearance` passes two flat walls nearer
than two walls, with air between them (a narrow slot), every solid of that body
with a curved face is asked at every scalar. The wall gate refused every such
body whole, falsely, so asking loses none. `narrow_air` goes with `CavityGate`.
What is left, on a rod of radius 1 with a flat round void of radius 0.9, by a
wall of 0.15:
- the void 0.1 or 0.29 high refuses, and at 0.35 it still shells silently wrong;
- so does a void whose ends lean 0.06 to 0.1 apart, 0.06 to 0.24 high. Two
  walls that lean by more than one wall across the pair are not read by
  `wall_clearance`, and the pair reached no gate on main either.

A round void off its rod's axis that runs through the wall is refused only
after 16 to 27 s in a release build, some for the pair budget
(`the-verdict-door-probes-a-crossing-only-at-a-candidates-root-and-the-depth-floor`).
The switch will meet the same bodies.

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

**A closed cavity does too, now that its corners are solved** (2026-12-29,
`shell/axial-corner-pairs`). A turned outline whose corners join two arcs
refused at those corners, and shells since. Of some 750 bodies built from
random outlines about 1 m across with a wall of 0.12 m, three cross
themselves at f64, two walls that share no corner passing through each
other; main builds one of the three. One, at `t` = 0.12, sealed: from (0, 0)
a line to (0.7622670637585798, 0), an arc of radius 0.8208585486617439
turning by -1.219687424613743 to (1.4229693504648984, 0.669022734849853), of
0.8867931997786155 by -1.2505823512838248 to (2.3036672674723584,
1.2186630116721813), of 0.8691673004430244 by 0.4553714042984096 to
(2.367880582587864, 1.6057561900143773), and of 4.253711125578421 by
-0.5903626073294127 back to the axis at (0, 0.8857682972985685). Its second
arc's wall and its roof's cross at (2.1617, 1.3373).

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
| `shell_curved_mouth::opening_a_tangent_dome_refuses_a_touch_that_opens_to_both_sides` | the same | the same | the same | pole |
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

## Read 2026-12-26 (nothing run)

What does the switch still wait on? On main `CavityGate::at` (`crates/topo/src/shell.rs`) still answers
`WaitsOnTheEngineRows` wherever `clearance_lane` is `None`, and both f64 pins are still in place
(`shell5_r2_probes`, `a_move_through_a_neighbour_inverts_the_body`). But of the six rows in `refs`, five are
closed: the thin torus, the eight tour bodies, the plane cap, the departure corner and the cavity ask's
cost. Only `the-at-rest-gate-certifies-embedding` is open. The 32 in the title is the first count of
November; the section measured on 2026-12-06 above replaces it. What stands between is the 2026-12-06
residue, asked again now that the thin torus's row is closed, and the slow-set moves that section lists.
Both rows that the 2026-12-06 table traces its two refusals to are now closed: the sphere meeting a cylinder
at a shallow angle (2026-12-06) and the thin torus (2026-12-10). No run here says that the two bodies shell.

## Tried again with shown crossings alone (NEWVERBS, PR 11527, 2026-12-27)

At f64 a shell of a plate with 80 round holes (166 faces) took 3.0 s, and
85 to 92 s once its cavity's faces were asked by pairs and only a pair shown
to cross refused (`crates/topo/src/faces_moved_apart.rs`). Of 89 s timed, the
engine took 30 s, on 769 pairs, each a flat or round face and the round
face beside it. The other 58 s or so went to finding the pairs, which reads
every loop of both faces for each pair, and grows about as the cube of the
faces. So over half the cost is no engine's.

It refused no valid shell of the offset and shell rows of `sweep`, and caught
`shell5_r2_probes::r2_a_thin_curved_wall_shells_silently_into_crossing_walls`
as a crossing. The offset doors ask it so; a shell does not, on the cost.

## A drilled rod reaches it (SHELL `shell/one-reach`, 2026-12-29)

A blind hole's flat floor clears the rod's far wall, and runs through the inset
one. The two faces share no edge, so no offset door sees it: at `f64` `shell`
answers `Ok`, tier 3 passes, and the volume is wrong. The smallest body found: a
rod of radius 2 mm; a hole of radius 0.3127 square to it, its axis 0.8771 off the
rod's and its floor 0.4271 past it; `t` 0.4. The shell is 2e-4 too large.
`shell_pipe_tee::a_floor_through_the_cavitys_far_wall_shells_silently` pins the
wrong answer, and turns into `CavityCrosses` with the switch.

Of 100 random blind holes placed to come within twice the inset of the rod's side,
11 shell so, by 2e-6 to 1e-3 of the volume. Five did at 973ba545260, before that
branch and before a cut could come off for a refused move. The other six were
refused, most as if the mouth's corners had passed each other, which they had not.
`work/shell/a-loop-that-no-edge-is-on-crosses-a-cavity-silently.md` is a narrower
check that would catch the 11.

## Taken over by SHELL (2026-12-29)

Ev gave the row to SHELL while EMBEDGATE is paused. First the measurement that has been missing since
2026-12-10: every shell that the suites make, asked at f64 on today's main through a local switch, with
the bodies known to be wrong beside them. Then the switch, if no valid body is lost and the time is one
that a shell can bear. The question's own reading (`crates/topo/src/clearance.rs` and what is under it)
stays EMBEDGATE's and EMBEDWALK's: a valid body that it refuses is looked for in their open PRs first.

Shells that build wrong at f64 and that nothing refuses, found since the last section:
- a coin in a rod: a rod of radius 1 with a flat round void of radius 0.9, 0.35 high, by a wall of 0.15,
  and the same void between ends that lean 0.06 to 0.1 apart (PR 12256 and its review);
- blind holes whose floor comes through the far wall, in a rod and down a ball's axis: these have a
  common edge, and PR 12299 refuses them without this gate.
- two holes that a wall grows into each other: `clear` and `z8_1` of `shell/review-12183-r2` (REPORT.md F1),
  and a 20 mm rod with holes of 8.3 and 6.3 mm, one leaning 14 degrees, by a wall of 1.2288 mm
  (`r1_probe show lean 52` on `shell/review-12183-r1`): the axes pass 8.772 mm apart and the grown radii sum
  to 9.745, and tier 3 passes with a volume 1.567e-8 m3 too large, the overlap counted twice;
- two turned outlines opened at a flat that a moved wall crosses, by a wall of 0.12: the outline that builds
  wrong sealed, opened at its floor, and `FloF`, `(0, 0)`, `(1.1803806658405378, 0)`,
  `(1.7394963778126398, 0.44291810582076296)`, an arc turning left by 0.9649552674077061 to
  `(2.28389392109046, 0.5724507703102374)`, and back to the axis, opened at its top. With the gate at f64
  both refuse `CavityCrosses` in under 0.1 s, and shell by a wall of 0.02.

**A valid body that the gate refused for a fault of the shell's**: the gate was asked over the faces of the
part, and where the inset lays a round wall's seam again (`crates/topo/src/cuts.rs`) some of those are gone
from the cavity and some of the cavity's are not among them. It refused such a drilled rod as "an unreadable
face", 44 of the 64 refusals of a valid body in the measurement of 2026-12-29. The gate now walks the
cavity's own faces (`a_slots_air_is_no_wall::a_drilled_rod_whose_seam_moves_into_its_hole_shells_beside_a_slot`).

With that fixed, the shell suites refuse two shapes of valid body, 20 asks of 4,005 at `f64` and ε 1e-9: the drafted cup of
`work/shell/a-drafted-cups-corner-ball-is-not-parted-from-the-drafted-wall-it-touches-at-one-vertex.md` (12), and a rim's round that
the wall all but uses up, against the flat it runs into
(`work/embedgate/a-micron-fillet-along-a-bosss-foot-spends-the-pair-budget-against-the-flat-face.md`, 8).

The cost may be the harder half: some crossing coins take three to five minutes to refuse at opt level 0
(`shell/review-12256`, MINOR 2).
