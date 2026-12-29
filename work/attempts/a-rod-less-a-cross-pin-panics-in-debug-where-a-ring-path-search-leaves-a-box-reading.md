---
id: a-rod-less-a-cross-pin-panics-in-debug-where-a-ring-path-search-leaves-a-box-reading
kind: issue
title: A rod less a round pin across it panics in a debug build: an agreeing ladder's debug assertion meets a ring path that searches over boxes of its own
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: E
---

Found by BOXFINISH's lane on an edge's end at a parting rim, on main at
6c9c520db83 (`f64`, a build with debug assertions). The same four poses
built at 9604c3f0a56, before PR 11053.

**The pose**: a rod of radius 1 less a round pin of radius 0.3 across it,
the pin's lowest line `h` under the rod's end, for `h` in 1e-6, 1e-4, 1e-3
and 0.1:

```rust
let pin = mv(&rod(0.3, 6., Revolution::Full), Vec3::unit_z(), PI / 2., (-3., -0.3 - h, 0.));
less(&rod(1., 2., Revolution::Full), &pin)
```

`rod(r, l)` is a full turn of the rectangle `0..r` by `-l..0` about y, `mv`
turns about an axis through the origin and then translates, and `less` is
`topo::subtract`. They run as `six_ops` with `CASE=drill` in
`probes/review-half-ball/half_ball_probe.rs` on the branch `review/half-ball`
(f32cb91c781c8116590f57337b0cc3730644c474).

**A row shows it already**: in `sweep`'s slow set,
`a_body_on_a_rods_cap_glues_as_its_rim_reads::a_rod_cut_by_a_cylinder_across_it_glues_a_junction_on_its_cap`
panics with the same words (its way there was not traced).
So does, in the same set,
`the_door_reads_seam_regions_as_tier_3_does::the_door_names_the_flipped_face_tier_3_names_the_unit_ball_against_the_turned_rod`
(a unit ball united with a rod turned across it), by the way below.

**Four more slow rows of `sweep` panic so** (2026-12-26, their ways there not
traced). They meet a cone's apex with a ball, a rod or a cone, and a ball with a turned rod:

- `a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order`
- `a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_moved_cones_apex_builds_in_every_order`
- `a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order`
- `the_door_reads_seam_regions_as_tier_3_does::the_door_names_the_flipped_face_tier_3_names_the_unit_ball_against_the_turned_rod`

**What happens**: `Held::agreed` (`crates/geom-core/src/ladder.rs`) panics
with "a point ladder's rung left a reading over a box (climb_agreeing says
what T owes)". The way there is `boolean_op` → `through_the_join` →
`bool_connect` → `RoleLane::resolve` → `ring_run_turn` →
`path_island_winding_closed_by` → `IslandReading::read_paths_from` →
`climb_agreeing::<f64>`.

**The false premise**: `climb_agreeing`'s doc says that a reader that
decides over boxes of its own in a point run would meet the assertion, and
that no agreeing ladder reads one today. A ring's paths across a round wall
do. By reading, the ladder's rule for a point is still right there: a point
has no other members, so a reading that a search left open over a box of its
own is no member's, and `Run::passed` answers past it. Then the assertion is
what is wrong, and not the body.

**The reading** is `geom_brep::MeetRead::Stretch`, and no other (96 records
over the four poses). `curve_pair` mints it by `k_stats::straddle`: two decided
bounds of one stretch lie on two sides of the band, so its margin is an
enclosure ([3.4e-11, 4.5e-7] at `f64`). It brackets ONE number and is no box of
members, and the assertion's `margin.over_a_box()` cannot tell the two apart.
Each of those ladders had answered, with the rung kept in band.

**A build without debug assertions is right.** On main at 9e4c0fc6a0e the four
bodies build, and 18 of 18 operations at 1e-6, 1e-3 and 0.1 have the volume of
the closed form and pass tier 3 and 3′. At 1e-4 six refuse in band, by another
cause (an edge's end near a rim, which BOXFINISH cures). So only a build with
debug assertions is hurt, a test run among them: P1.

**Sweep with it**: the other callers of `climb_agreeing` whose rungs may
search over boxes in a point run.

**Done** when the four poses build at `f64` with debug assertions on, a row in
the fast set holds one of them, and the doc names what reads so.

## Cured, 2026-12-26

**The assertion was wrong and not the bodies.** `k_stats::straddle` joins two
bounds of one number, and at a point scalar its margin reads as an enclosure over
a box. It cannot be told apart there, since the door knows no scalar, and some
callers hand it the two ends of a true box. So the assertion looks only at
readings in band throughout a box now, which `straddle` never leaves, and still
refuses a point ladder over enclosures that has one.

**Without the assertion the bodies were right**, on main at 816dc7d28a3, against
the orchestrator's quadrature within 2e-7: a pipe less a pin of 0.05, 0.2 and
0.3, 4.375449144, 4.268363199 and 4.122445004; a cup 4.553462732; a cone
4.551244730; a rod 6.033120895, each at every seam. BOXFINISH had 18 of 18
operations on a rod at the closed form.

The row is `ladder::agreeing_rows::a_rung_open_between_two_bounds_of_a_number_is_passed_at_a_point`
in `geom-core`'s fast set, and the scenes are `sweep`'s
`a_wall_drilled_through_its_seam` and eleven more of its slow set.

**The same caller over a box of parameters**, read since by hand and not kept as
a row (about a second a pose): `IslandReading::read_paths_from` at the rod's own
loop, a radius of 1 through a wall of 1.5, a path ending at the loop's extreme,
the loop slid along the wall and turned about it. At a point the ladder keeps a
reference in 282 of 500 poses, which is the reading that panicked. Of 500 boxes
106 answered, 32 of them past a kept reference, and none could certify: each
leaves an escalation of the pair walk's (`PairWalkRead::FootClear`,
`PairWalkRead::FootPiece`). In 52 of them the members were read too: 50 answered
as the box did, and 2 said "no path says" where every member has a side.
