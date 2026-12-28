---
id: what-an-after-merge-run-of-sweeps-slow-set-and-the-demos-found
kind: issue
title: What a run of sweep's slow set and the demos after four merges found, by cause
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## Finding

`sweep`'s whole slow set (2225 rows, 44 red), the demos, the fast set of
`editor-core` and those of `pncad` and `pncad-py` were run at ε 1e-9 for four
SCALAR merges (PRs 11129, 11161, 11230, 11219): `editor-core` on
`534930f8b2b`, the rest on main `1659bda4d4d`. **Not run: `topo`'s slow
set and `viewer`.** Most of the 44 are on the nightly's list for `977a256b551` or have
rows. The rest are here with their causes. Some are also on
`main-red-seven-sweep-slow-rows-no-row-holds-at-9139cf098c`, which names no cause.

| row | what it wants, and what it reads | the merge | read or run |
|---|---|---|---|
| `cross_solid_apart::a_block_over_a_plates_top_still_refuses` (`:940`) | its old findings; the first three cases read one `ConformalPatch` of class `Rest` between top and base. To be re-pinned: no overlapping wall lost its name. The fourth case, sunk, holds, and the row stops before it | not identified; PRs 11042, 11088, 11067 and 11045 changed that part | the findings run, the merge read |
| `a_pins_gate_decides_over_a_box::a_pin_that_meets_a_cubes_edge_inside_the_box_is_left_undecided` | an undecided `SeparatingRead::Gap`; it is still undecided, recorded as `SeparatingRead::Apart` | `eab2be65dad` (BOXFINISH) | red run, merge read |
| `an_aimed_ray_over_boxed_door_bodies::the_circle_verbs_disc_of_boxed_radius_is_admitted_and_read` (`:961`) | two aims at `± 1e-2` set aside; they read `Out`, which is the true side, and none reads `In` | not identified | run |
| `rays_near_the_bands_edges_read_what_their_members_read::a_skew_prism_is_read_as_its_members_are`, `CAD_FUZZ_SEED=0x49bed514b31c687d` | passes at `8804d406127`, fails at `f42d0199553` | PR 10525 (ATTEMPTS) | bisected by SCALAR |
| `a_closed_rider_lying_in_a_face::a_rim_whose_vertex_lies_on_a_wrap_edge_divides_its_face` | a sound body, refused `SeamRegionCoverUnresolved` | PR 11092 (SCALAR) | bisected; PR 11325 is open and is not to be merged as it is |
| `a_tube_over_a_box_leaves_no_reading_undecided::a_bend_decides_at_sym_at_a_micron` | a sound body, refused `VolumeUncomputable` | PR 11092 (SCALAR) | bisected; the row and the mend are SCALAR's `a-bend-over-a-box-is-refused-by-the-cover-census-though-its-closed-form-reads` |
| `join_pierce_runs_sweep::a_six_crossing_pair_at_the_notchs_shared_corner_builds_in_both_orders` and `::a_four_and_a_two_crossing_pair_at_the_notchs_corner_build_every_op` | right unions, refused `JoinedRestUnread` | PR 11129 (SCALAR) | the refusal run, the merge read; PR 11305 has since merged, and they were not run again |

**Five more rows of the debug panic at `crates/geom-core/src/ladder.rs:957`** that ATTEMPTS'
`a-round-pin-through-a-pipe-panics-in-a-debug-build-an-agreeing-ladder-meets-a-box-in-a-point-run`
did not name: in `a_rod_through_a_lofted_wall`, `a_rod_through_a_barrel_builds`,
`an_edge_on_a_drilled_rim_splits_twice`,
`a_drilled_barrel_is_cut_again_across_its_hole`, `a_rod_into_a_barrel_builds` and
`two_rods_through_one_wall_build`.

**The demos**: `demos/tour` 116 of 123, its seven reds on open GREEN rows.
`demos/wild` has no tests. The fast sets pass (3835 and 221).

**One wide reading, not red.** A notched donut's torus face, asked alone over the
notch, gives a part distance of [0.057, 0.575] for 0.454. It holds the truth.

**Done when** each row in the table is green or re-pinned by its owner.
