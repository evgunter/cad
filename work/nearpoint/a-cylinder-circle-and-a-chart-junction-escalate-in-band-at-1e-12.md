---
id: a-cylinder-circle-and-a-chart-junction-escalate-in-band-at-1e-12
kind: issue
title: Main red at ε 1e-12: props_cylinder_circle_off_axis (since PR 6505) and props_chart_junction_closed (since PR 6466) read a few e-12 in band, so two far-origin rods and every boolean of the 3° slanted bores refuse VolumeUncomputable
status: closed
opened: 2026-11-14
priority: P1
cost: M
closed: 2026-12-24
---



Filed by GREEN (`green/eps-1e-12`) from nightly 43371638371 (main
`e36675c1`, 2026-11-13); reproduced on main through `2c843a2e7`
(2026-11-14). Each row passes at the default ε and at 1e-6.

## What refuses

The body's finish check escalates a `geom_brep::props` predicate whose
margin sits in the band `{ zero: 1e-12, escalate: 1e-11 }`, so the body
is `NotFinished { VolumeUncomputable }`. This is a refusal, not a wrong
volume.

- **`props_cylinder_circle_off_axis`**, check `Exact`
  (`props/curved.rs`), margin `[0, 1.0235e-12]`:
  - `editor-core`
    `union_fold_face_face_touch::a_carrier_whose_origin_stands_far_off_hands_on_the_pass_s_line`,
    the back 900 order (plate, rod, block);
  - `sweep`
    `parallel_cylinder_join::a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings`.
- **`props_chart_junction_closed`**, check `Inventory`
  (`props/closure.rs`), margin a value near `3.70e-12`: every one of the six booleans of
  `bisector_nodes::slanted_bores_build_every_operation_one_difference_pinched_to_itself`'s
  3° pose (∩, ∪ and ∖, in both operand orders). The 12° pose builds all
  six.

## The merges

- **The two far-origin rods:** PR 6505 (`onedoor/one-surface-record`,
  ONEDOOR's face-anchored measure, merge `9e1484043`). A first-parent
  bisect of main at 1e-12 names it, and its first parent `e996c0049`
  passes both rows. The PR re-anchors each curved face's surface at its
  loops' first point before its closed form (`topo::props`
  `face_anchored`, through `geom_brep::props::loops_anchor` and
  `geom_brep::surface_anchored_at`). How that reaches the off-axis
  circle term is not measured.
- **The 3° slanted bores:** PR 6466 (`sectarms/cylinder-node-listing`,
  merge `c053873aa`). At its first parent `6775be78c` the row builds ∩
  and stops at ∪'s tier-3′ census
  (`work/honejoin/main-red-slanted-bores-a-union-b-census-ray-exhausted-at-1e-12.md`).
  The row evaluates ∩ before ∪, so ∩ built there. From the merge on,
  ∩ refuses its volume here, and so does every other cell. This predates
  PR 6505.

Reproduce (each reports the pin; the row itself is `<name>_row`):

    CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --test all \
      -E 'test(a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings)'

## Who cites this row

- **The pins:** the two far-origin rows above, and the slanted bores.
- **The six-cell probe:**
  `bisector_nodes::at_1e_12_the_slanted_bores_refuse_every_cell_and_the_glued_rod_escalates_in_both_orders`
  asserts every 3° cell's refusal.

## Done when

Each body finishes at 1e-12, its margin decided rather than the band
loosened, and each pin comes out with its row green at every ε.

## Another row on the same predicate (2026-11-22)

`sweep::all a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta`
is red at ε = 1e-12 on main (`d3d6534c3`, reproduced locally) on
`props_chart_junction_closed`, check `Inventory`, margin
2.8154559647670245e-12, `VolumeUncomputable` on the union. It is not
named above. Its own row, with the payload, is
`work/tesslane/main-red-a-cylinder-wall-through-a-prism-corner-union-is-volume-uncomputable-at-1e-12.md`;
whether it is this row's junction reading or another cause is not
established. (ONEROUND's `oneround/anchored-conic` lane, PR 7203, whose
hosted run met it.)

**Since PR 7131 (GREEN U12, 2026-11-23).** `union_fold_face_face_touch::a_carrier_whose_origin_stands_far_off_hands_on_the_pass_s_line` now stops at back 300 (`props_cylinder_circle_off_axis`, hi 1.195e-12), before the back-900 stop this row pins, so the pin is red in nightly 44989234943. Cause: the polar read. 7131's mutant A alone restores the back-900 stop, and F1X or F1F alone does not. The refusal is counted in ONEHOME's `pr-7131s-frame-cost-at-1e-12-is-larger-than-it-counted` (PR 7402's branch until it merges), with probe runs 45083192761 (green at `e4d679d37e`), 45083200534 (red at `9bc9d6517b`) and 45083184695 (mutants). GREEN pins nothing until Ev rules on that count.

**Re-pinned as 7131's cost (GREEN U13, 2026-11-23, PR 7558).** Ev ruled on PR 7505 that PR 7131's frame cost stands. `a_carrier_whose_origin_stands_far_off_hands_on_the_pass_s_line`'s pin at 1e-12 now names the back-300 stop (`props_cylinder_circle_off_axis`, 1.195e-12), with the polar cause in its comment. Mutant A turns the pin red by restoring the back-900 stop this row was filed on.

**This row's 1e-12 witness is behind 7131's pin (GREEN U13, 2026-11-23, PR 7558 review).** Back 300 now refuses in every order (`FAR_OFF_FRAME_COST`, (1.15e-12, 1.25e-12]) ahead of back 900. The row's `pinned_red` still names the back-900 stop, but whether back 900 refuses for this row's reason or for 7131's polar width is not separable at 1e-12 (under mutant A it refuses at 1.024e-12, this row's). A fix to this row must bring a witness pose that 7131's cost does not stop and that still reaches its own stop; none was measured here.

## The junction half closes (TESSLIE, PR 8835, 2026-12-13)

PR 8835 rebuilds `geom-brep` `props::trig::trig_at`: whole quarter turns
plus an alternating series on the remainder, replacing the double-angle
rebuild. Its enclosure is now under 6e-15 over a period, where it was
1.7e-13 at `π`. The rotational lane's junction ends read through it, so
the slanted bores' `props_chart_junction_closed` refusals go. At ε 1e-12,
`bisector_nodes::slanted_bores_build_every_operation_one_difference_pinched_to_itself`
builds every pose's every cell and passes. Its pin is lifted. The base
margin was 3.707e-12, and the head's worst junction gap is 6.9e-14
(TESSLIE's reviewer R2). The six-cell probe loses its bores half and is
renamed
`bisector_nodes::at_1e_12_the_glued_rod_escalates_its_section_straddle_in_both_orders`.
**The circle half (`props_cylinder_circle_off_axis`) is untouched and
stays open.** The general class, a junction charging its ends' enclosure
width as gap, is filed as
`work/nearpoint/a-junction-closure-charges-a-harmonic-ends-width-times-its-amplitude.md`.

## The circle half: measured, and read across the axis (NEARPOINT, `nearpoint/circle-off-axis`)

Measured on main `fd1bee63` at ε 1e-12, at the interval lane, on
`parallel_cylinder_join::a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings`:
the refusing rim's `props_cylinder_circle_off_axis` enclosure was
`[0, 3.18e-12]`, and the same centre's distance read across the axis,
`|w × â| / |â|` (`geom::Line::distance`), was `[0, 6.3e-25]`.

The width is the face anchor's, along the axis. `cylinder_boundary` takes
the wall's origin re-anchored at the foot of the face's anchor
(`extent::anchored_at`), and with the stored origin 1 km down the axis the
foot's parameter carries about `1000·ulp` of width, which lands in the
anchored origin's coordinate along the axis. `Line::offset` forms
`w − â(w·â)` subtractively, so that width comes back as the offset's
along-axis component, at full size. The cylinder forgets where along
the axis its origin stands, so a reading of a centre against the axis
has no business charging that width. Read across the axis it cancels,
but only where the axis lies near a coordinate axis: an interval box
keeps a width along an oblique axis in every coordinate, and the cross
product does not cancel that.

The fix reads `props_cylinder_circle_off_axis` and
`require_rim_incidence`'s `props_rim_center_on_axis` (the same quantity,
next in line) as one reading across the axis, `|w × â| / |â|`
(`curved.rs` `across_axis`). The band is
unchanged. At ε 1e-12 the tipped rod builds every op, and
`union_fold_face_face_touch::a_carrier_whose_origin_stands_far_off_hands_on_the_pass_s_line`
builds back 300 and back 900 in every order, so both pins and
`FAR_OFF_FRAME_COST` come out. The polar width PR 7131 counted at back
300 is no longer read by this predicate. `torus_touch_off_faces`'s rod at
×250 (`ROD_FRAME_COST`, the same predicate) finishes at 1e-12 too, and its
pin comes out.

**The circle half stays open along an oblique axis** (NEARPOINT review
of PR 9506, 2026-12-18). The reviewer's run of the same rod tipped 30°
still refuses `props_cylinder_circle_off_axis` at 1e-12, enclosure
`[0, 1.004e-12]` against zero 1e-12 (main: 2.33e-12). A 30° or (1,2,3)
axis at ±1 km reads 1.35–1.84e-12 at the anchored origin and
4.5–6.4e-13 at the stored one, so the anchoring adds the width
(`surface_anchored_at`'s foot, about `1000·ulp` of box width in every
coordinate). The cure the ratified clause names is the centre's offset
read from the stored axis origin with error-free differences
(`Real::difference_dot` on each component of `(c − o) × â`). But
`cylinder_boundary` is handed only the slid origin, because topo slides
the surface before the closed form reads it (`topo/src/props.rs`
`closed_form_of`). Reading the stored origin there means changing what
the closed form is handed, past this unit's fence. The 30° rod is
pinned red at 1e-12 in `parallel_cylinder_join`
(`a_rod_tipped_off_the_coordinate_axes_whose_origin_is_stored_far_measures`).


- 2026-12-18 — PR 9506 merged (`a3a8b5b9`): the near-axial poses are cured
  and their pins lifted. The row reopens for the oblique axis (the 30° pin
  above) and for the chart-junction half. The oblique cure needs the closed
  form handed the stored axis origin (`topo/src/props.rs` `closed_form_of`
  slides it first).

## The oblique axis closes (NEARPOINT, `nearpoint/cylinder-axis`, 2026-12-24)

A cylinder face is read against its axis origin **as stored**. Topo no
longer slides it, and carries only the face's loops, not the record, to
the point that a shell is read about. Every point of the boundary is
read by its own foot on the axis (`CylinderRecord::foot`, over
`Real::axis_foot`), and every level as a difference of two points of the
face.

At the interval scalar `axis_foot` read its exact path only at stated
points, and a lifted frame's axis is never one. It now reads the exact
foot at the inputs' middles and adds each input's width once, so the
axis origin's distance is charged to the axis's direction alone. The
rim's centre off the axis, as an upper bound, for a rod of radius 0.2 m
tipped 30° or along `(1, 2, 3)`, at home, turned 1.3 rad, and turned and
moved 600 m:

| axis origin off | slid to the face (before) | stored (now) |
|---|---|---|
| 1 km | 1.2e-12 to 2.0e-12 | 1.0e-13 to 2.7e-13 |
| 2 km | 2.4e-12 to 3.9e-12 | 2.3e-13 to 5.4e-13 |
| 10 km | 1.4e-11 to 2.1e-11 | 1.1e-12 to 2.6e-12 |
| 200 km | 3.0e-10 to 4.1e-10 | 2.1e-11 to 6.4e-11 |

What is left is half an ulp of the axis's direction times the distance.
It passes 1e-12 at about 4 km, past the 1 km box. At `f64` nothing of
the distance is charged: 10 km and 200 km read the record's own miss.

`parallel_cylinder_join::a_rod_tipped_off_the_coordinate_axes_whose_origin_is_stored_far_measures`
passes at every ε, with the rod along `(1, 2, 3)` and both rods turned
and moved added, and its pin is out.
