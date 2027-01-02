---
id: main-red-ten-sweep-slow-rows-red-at-0bc2bfd6e-on-an-optimized-dev-build
kind: issue
title: Two sweep slow rows are red at the default ε: a torus crossing the rim, and the round standoff's quadrature pads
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
| `cert5_offgrid_knot_rational::a_cubic_skin_with_six_offgrid_knots_certifies` | `crates/sweep/tests/cert5_offgrid_knot_rational.rs`: PAD CEILING blade-10 (deg 3): volume pad 0.000004426449727201744 vs 0.000004096 |
| `cert5_offgrid_knot_rational::six_stations_with_offgrid_knots_certify` | `crates/sweep/tests/cert5_offgrid_knot_rational.rs`: PAD CEILING blade-6 (deg 2): volume pad 0.000009738189284661896 vs 0.000004096 |
| `ellipse_torus::a_torus_crossing_the_rim_builds_every_op` | `crates/sweep/tests/ellipse_torus.rs`: ring about the axis: ∪ + ∩ 0.48152553233555045 against 0.4815255213085284 |
| `split_cylindrical_feature_box::a_box_with_a_round_standoff_along_z_splits_on_the_cutaway_plane` | `crates/sweep/tests/split_cylindrical_feature_box.rs`: standoff box: the quadrature's pads sum to 4.9054283924853306e-6, past 4.0000000000000003e-7 |
| `volume_premises_door_bodies::walked_and_lifted_agree_bitwise_on_door_built_bodies_and_moved_copies` | `crates/sweep/tests/volume_premises_door_bodies.rs`: assertion `left == right` failed: walked and lifted differ where both read |

- 2026-12-02: main has since filed the last row, `walked_and_lifted_agree_bitwise_on_door_built_bodies_and_moved_copies`, as `work/green/main-red-walked-and-lifted-differ-on-three-moved-sym-interval-faces.md`, which is its home; the other nine stand here.
- 2026-12-18 (GREEN, lane B, PR 9576): the five `a_spiric_cut_far_off_and_turned_reads_as_at_home` rows are off this row. They are red on the nightly's own build too, from 2026-12-03, and turn at PR 7884's merge (93f574113e; every row of the file passes at its first parent, aca4416afc). Three are re-blessed at PR 7884's whole-surface readings, and the two bit-for-bit rows are pinned red on `work/measuredoor/the-one-point-reading-runs-each-face-to-its-resolution-where-mass-properties-reads-the-whole-surface-since-pr-7884.md`. The four below stand here.
- 2026-12-23 (EMBEDGATE, PR 10147): the standoff row's pads now sum to 6.117650168356582e-6, on main `49b271874d` and on that PR's head alike.

## Owed

Read each against the nightly's unoptimized build. One that is red there
is a main red owed a fix or a re-pin with its reason; one that is red only
at `opt-level = 2` is a row whose expectation depends on the build's
optimization, which is its own finding.

2026-12-24 (tracker clean-up): two rows are left, `ellipse_torus::a_torus_crossing_the_rim_builds_every_op` and the standoff split. The two `cert5` rows were re-stated by `work/quad/two-volume-pads-pass-their-ceilings-at-the-default-eps.md` (closed 2026-12-15), and `walked_and_lifted…` was fixed on 2026-12-04.

## 2027-01-02, at the least ε (IMPORTGATE)

On main `00023a7daf5` and alike on `f4e1aa9ab2c`, the main before PR 12424, the standoff split is red here too: its pads sum to 1.66e-8,
past 5.48e-10.
