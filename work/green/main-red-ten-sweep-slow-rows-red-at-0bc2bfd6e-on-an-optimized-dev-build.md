---
id: main-red-ten-sweep-slow-rows-red-at-0bc2bfd6e-on-an-optimized-dev-build
kind: issue
title: Main red at 0bc2bfd6e, default eps, slow set: ten sweep rows (spiric far-off pads, off-grid knot pad ceilings, ellipse-torus, standoff split, walked-and-lifted) fail on an opt-level 2 dev build, with no tracker row
status: open
opened: 2026-12-02
priority: P2
cost: M
---


## What

Found by GERM `[sizes]` stage S4's lane (PR 8014) while sorting its slow-set
run against main. Each row below fails on clean main at `0bc2bfd6e` and on
the branch with a byte-identical panic message, at `CAD_TOLERANCE_EPS`
unset. No file under `work/` named any of them.

**The build they were read on is not the nightly's.** Both sides ran
`sweep::all` built with the dev profile at `opt-level = 2`
(`CARGO_PROFILE_DEV_OPT_LEVEL=2`, `CARGO_PROFILE_TEST_OPT_LEVEL=2`, debug
assertions on, debug info off), because the unoptimized slow set does not
finish on a four-core box. These rows read volumes, quadrature pads and
bit-for-bit agreement, so whether they are also red on the nightly's
unoptimized build is not established here. The nightly's own report for
`sweep::all` at default eps settles it.

| row (`sweep::all`) | panic, first line |
|---|---|
| `a_spiric_cut_far_off_and_turned_reads_as_at_home::a_region_near_its_shells_point_is_read_about_it_bit_for_bit` | `crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs`: assertion `left == right` failed |
| `a_spiric_cut_far_off_and_turned_reads_as_at_home::a_shell_joined_along_a_long_face_reads_alike_whichever_face_it_stores_first` | `crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs`: R2: pads [8.200864534905927e-6, 8.200866959290693e-6, 8.200864534905927e-6, 8.200866959457226e-6, 8.200907869279052e-6, 8.200893317363823e-6, 8.20091271991746e-6, 8.20089574268303e-6, 8.200885914663985e-6, 8.200885914663985e-6, 8.200861663462539e-6, 8.200878896306884e-6, 8.200866055688413e-6, 8.2008 |
| `a_spiric_cut_far_off_and_turned_reads_as_at_home::a_shell_whose_regions_all_lie_near_its_point_reads_as_about_one_point_bit_for_bit` | `crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs`: assertion `left == right` failed: P ∪ T |
| `a_spiric_cut_far_off_and_turned_reads_as_at_home::a_shells_pad_reads_alike_whichever_quadrature_face_it_stores_first` | `crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs`: the cut far off and turned: pads 3.426842514199646 apart across rotations, widest 3.023704967830554e-5, past 2.9 or 1.5e-5 |
| `a_spiric_cut_far_off_and_turned_reads_as_at_home::one_solid_in_two_face_orders_carries_nearly_one_pad` | `crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs`: the cut far off and turned: T ∪ P pad 8.962710195940343e-6, P ∪ T pad 3.006094212902137e-5, 3.3540013535902866 apart, past 1.8 or 1.5e-5 |
| `cert5_offgrid_knot_rational::a_cubic_skin_with_six_offgrid_knots_certifies` | `crates/sweep/tests/cert5_offgrid_knot_rational.rs`: PAD CEILING blade-10 (deg 3): volume pad 0.000004426449727201744 vs 0.000004096 |
| `cert5_offgrid_knot_rational::six_stations_with_offgrid_knots_certify` | `crates/sweep/tests/cert5_offgrid_knot_rational.rs`: PAD CEILING blade-6 (deg 2): volume pad 0.000009738189284661896 vs 0.000004096 |
| `ellipse_torus::a_torus_crossing_the_rim_builds_every_op` | `crates/sweep/tests/ellipse_torus.rs`: ring about the axis: ∪ + ∩ 0.48152553233555045 against 0.4815255213085284 |
| `split_cylindrical_feature_box::a_box_with_a_round_standoff_along_z_splits_on_the_cutaway_plane` | `crates/sweep/tests/split_cylindrical_feature_box.rs`: standoff box: the quadrature's pads sum to 4.9054283924853306e-6, past 4.0000000000000003e-7 |
| `volume_premises_door_bodies::walked_and_lifted_agree_bitwise_on_door_built_bodies_and_moved_copies` | `crates/sweep/tests/volume_premises_door_bodies.rs`: assertion `left == right` failed: walked and lifted differ where both read |

- 2026-12-02: main has since filed the last row, `walked_and_lifted_agree_bitwise_on_door_built_bodies_and_moved_copies`, as `work/green/main-red-walked-and-lifted-differ-on-three-moved-sym-interval-faces.md`, which is its home; the other nine stand here.

## Owed

Read each against the nightly's unoptimized build. One that is red there
is a main red owed a fix or a re-pin with its reason; one that is red only
at `opt-level = 2` is a row whose expectation depends on the build's
optimization, which is its own finding.
