---
id: main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa
kind: issue
title: Main red: seventeen rows of the 12-27 nightly that no open row holds
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-28
---


The nightly of 2026-12-27 (run 52062352842, main `654cfd53fa`) fails 194
tests, 76 of them not failing on 12-26 (run 51902506956). These seventeen
are held by no open row (searched by test name over `work/`, closed rows
left out). The ε labels are the nightly's shards: default (1e-9), 1E-06,
and least (1.37e-12).

- `editor-core::all a_gather_carries_its_finished_members::at_the_pair_the_census_between_carried_members_finds_the_overlap_in_one_place_and_none_apart` (default, 1e-6, least)
- `editor-core::all a_hole_that_moves_or_grows_certifies_once_the_plate_is_cut::a_plate_whose_hole_moves_or_grows_certifies_whole_once_cut` (1e-6)
- `editor-core::all review_11210_a_written_coordinates_place::a_heading_near_half_a_turn_places_its_leg` (1e-6)
- `geom-brep::all cone_pair_section::a_crossings_lobes_are_carried_to_it` (least)
- `sweep::all a_ball_cut_from_a_cone_beside_its_apex::a_cone_less_a_ball_a_millimetre_from_its_apex` (default, 1e-6)
- `sweep::all a_body_on_a_rods_cap_glues_as_its_rim_reads::a_sector_with_its_corner_off_the_rim_refuses_a_half_ball_off_it_the_other_way` (default, 1e-6, least)
- `sweep::all a_bored_prism_meets_a_round_body_in_every_order::a_bored_triangle_through_a_ball_is_one_solid_in_every_order` (1e-6)
- `sweep::all a_brick_through_what_a_cut_took_from_a_loft::an_upright_edge_through_the_corner_meets_it_where_it_is_still_there` (default, 1e-6)
- `sweep::all a_lofts_wall_clipped_or_cut_twice_has_a_volume::a_clipped_belly_thins_to_nothing` (least)
- `sweep::all a_spheroid_face_refuses_by_its_kind_at_rest::a_spheroids_body_is_crossed_and_compared_by_no_door_yet` (1e-6)
- `sweep::all a_spheroids_body_measures_its_closed_form::a_spheroids_body_is_enclosed_with_its_closed_form` (1e-6, least)
- `sweep::all a_spheroids_body_measures_its_closed_form::a_spheroids_body_measures_its_closed_form` (1e-6)
- `sweep::all a_torus_wall_corner_against_its_cutting_plane::the_lens_holds_in_every_pose` (default, 1e-6, least)
- `sweep::all parallel_cylinder_join::a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew` (1e-6)
- `sweep::all review_4831_probes::p3_a_nested_touch_just_off_tangent` (least)
- `sweep::all what_a_band_adds_is_read_whole::a_leaning_piece_beside_a_fill_is_said_as_its_points_say` (1e-6)
- `sweep::all what_a_band_adds_is_read_whole::a_wall_a_hair_off_a_strip_overlaps_nothing` (1e-6)

Done when: each is green on main, re-blessed with the merge that moved it,
pinned at main's reading with a P2 on its owner, or held on its owner's row
(a timeout or memory blow-up).

## On main `8f146354bcb` (GREEN, lane A, round 13, 2026-12-27)

Each run alone at the ε the nightly failed it, locally.

**Settled on main (five):**

- `a_cone_less_a_ball_a_millimetre_from_its_apex` passes at the default ε and
  1e-6: ONEROUND's PR 11853 ("a cone less a ball ten microns from its tip is
  pinned as the body it builds", `ec1711d722a`) re-pinned the row, its ray
  refusal now also explained by the ray's discriminant.
- `a_spheroids_body_is_crossed_and_compared_by_no_door_yet` is gone, and both
  `a_spheroids_body_measures_its_closed_form` rows pass at 1e-6 and 1.37e-12:
  OVOID's PR 11690 ("a body with a spheroid face is at rest", `d3c2320bac5`)
  retired the file that pinned the door shut and re-wrote the measure rows.
- `at_the_pair_the_census_between_carried_members_finds_the_overlap_in_one_place_and_none_apart`
  passes at every ε: BOXFINISH's PR 11829 ("two slow rows re-pinned: a stored
  direction is a unit vector", `aaf184d809f`).

**Still red on main (twelve), the same stop as the nightly's unless said:**

| Test | ε | Main's stop |
|---|---|---|
| `a_sector_with_its_corner_off_the_rim_refuses_a_half_ball_off_it_the_other_way` | all three | `Escalated` on `Coincidence(VertexOnCoveredFace, Spent(Junction))`, margin twice the corner's offset |
| `a_bored_triangle_through_a_ball_is_one_solid_in_every_order` | 1e-6 | `CurvedSectorSideUnsupported`, margin 2.11e-7 in `[1e-6, 1e-5]` |
| `an_upright_edge_through_the_corner_meets_it_where_it_is_still_there` | default, 1e-6 | `RingIslandUnread` on a NURBS face, at `Kept { x: 9, z: 9 }`. Builds with PR 11975, its pin out in PR 11582 |
| `a_clipped_belly_thins_to_nothing` | least | `DescriptionUncertified`, `ResidualExceeded` at `EndpointStart`, 1.37e-8 wide |
| `the_lens_holds_in_every_pose` | all three | `Escalated` on `SelfCheck(RingWinding)`, margin `Invalid` |
| `a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew` | 1e-6 | the union builds a body, where a refusal is wanted (tipped 2e-6, half-length 50) |
| `p3_a_nested_touch_just_off_tangent` | least | `Escalated` on `Coincidence(Section, Moot)`, margin 2.08e-12 |
| `a_leaning_piece_beside_a_fill_is_said_as_its_points_say` | 1e-6 | `Escalated` on `PierceCurvature`, margin 1.72e-6 |
| `a_wall_a_hair_off_a_strip_overlaps_nothing` | 1e-6 | `Clear` where `Overlap` is pinned (round false, −1 × 1e-6) |
| `cone_pair_section::a_crossings_lobes_are_carried_to_it` | least | the carry refused, `Desync` on a marched arc's end |
| `a_plate_whose_hole_moves_or_grows_certifies_whole_once_cut` | 1e-6 | the round hole certifies in 4 leaves with 3 splits, where the row asks one |
| `a_heading_near_half_a_turn_places_its_leg` | 1e-6 | the leg at 179.99999992 deg runs to y 1.3e-9 m "and starts there already" |

None of these is bisected yet. The 12-26 nightly (`8ac85a28f17`) passed each,
so the move is among the merges between the two nightlies.

**Bracketing (round 13, partial).** On `44d334ab7a0` (#11753, the merge
before ONEROUND's PR 11713, index 375 of the 441 merges between the
nightlies), run alone at the ε above:

- passes, so the move is at or after it: the rod-cap sector, the bored
  triangle, the loft-cut brick, the torus lens, `p3`, the plate's moving hole;
- fails already, so the move is between the 12-26 nightly and it: the clipped
  belly, the tipped rod, the leaning piece, the hair-off wall, the cone pair's
  lobes, the near-half-turn heading.

The first six are next tried on PR 11713 itself (`57c015e2e1b`).

On ONEROUND's PR 11713 (`57c015e2e1b`, "a stored direction is a unit vector,
and a rigid motion changes no parameter"), at the same ε:

- **turned red by PR 11713**, at main's own stop: the torus lens
  (`SelfCheck(RingWinding)`, margin `Invalid`, where the op should build) and
  the plate's moving hole (certifies in 4 leaves with 3 splits). Neither move
  is what the PR set out to do (its body names refusals at the least ε after
  many moves, not these), so each is to be pinned with a P2 on ONEROUND;
- **still passing**, so the move is after PR 11713: the rod-cap sector, the
  bored triangle, the loft-cut brick, `p3`.

The two that PR 11713 turned red are pinned at main's stop (the torus lens at
every ε, the plate's moving hole at 1e-6), each citing a P2 row on ONEROUND:
`oneround/a-torus-lens-refuses-its-ring-winding-after-a-direction-became-unit`
and `oneround/a-plate-whose-round-hole-moves-and-grows-splits-into-four-leaves-at-1e-6`.
The other ten are being bisected together on main's first parents.

**Four of the ten were not in the 12-26 nightly**: they came after it, so
"not failing on 12-26" means only that they did not exist. Each came with:
the leaning piece and the hair-off wall, BYPIECE's PR 11151 (`9143c6a0ed1`);
the near-half-turn heading, LEVER's PR 11210 (`45947713a43`); the loft-cut
brick, SECTARMS' PR 10867 (`6a3334e939f`); the bored triangle, BOXFINISH's
PR 11263 (`9ed4fcc26fc`). So the bored triangle's pass on `44d334ab7a0`
above was its absence, and it is bisected from its own merge. The others'
brackets stand: the leaning piece, the hair-off wall and the heading are red
at index 187 (`6f26857f97b`); the clipped belly and the tipped rod are red at
281 (`cc5614bd7e9`) and pass at 187; the cone pair's lobes pass at 281.

**Bisected (round 13, 2026-12-28).** By the merge list between the nightlies
(index from the 12-26 nightly), each test alone at its ε:

- red on the merge that added it, so never green on main: the leaning piece
  and the hair-off wall (BYPIECE's PR 11151, `9143c6a0ed1`, index 99) and the
  bored triangle (BOXFINISH's PR 11263, `9ed4fcc26fc`, index 428);
- the rod-cap sector and the loft-cut brick: red on BOXFINISH's PR 11156
  (`bd104e0bf97`, index 426), green on index 424;
- `p3`: red on index 393, green on 391;
- the clipped belly and the tipped rod: red on index 272, green on 270;
- the cone pair's lobes: red on index 328 (`33a3f5633c1`, ONEROUND's PR
  11605), green on 326;
- the heading: red on index 184, absent on 182 (it came with LEVER's PR
  11210 at 183).

The last step of each is running.

## Closed (2026-12-28): five settled on main, one re-blessed, eleven pinned on their owners

Every one of the seventeen is green on main, gone, or pinned at main's stop
with a P2 row on the program that owns the fix (GREEN, lane A, round 13;
bisected locally on main's first parents, each test alone at its ε).

| Test | Settled by / turned red by | Pin (ε) | Owner's row |
|---|---|---|---|
| a cone less a ball | settled, ONEROUND's PR 11853 | — | — |
| three spheroid rows | settled, OVOID's PR 11690 | — | — |
| the gather census | settled, BOXFINISH's PR 11829 | — | — |
| the torus lens | ONEROUND's PR 11713 | all three | `oneround/a-torus-lens-refuses-its-ring-winding-after-a-direction-became-unit` |
| the plate's moving hole | ONEROUND's PR 11713 | 1e-6 | `oneround/a-plate-whose-round-hole-moves-and-grows-splits-into-four-leaves-at-1e-6` |
| `p3` nested touch | ONEROUND's PR 11711 | least | `oneround/a-nested-touch-just-off-tangent-escalates-its-section-at-the-least-eps` |
| the cone pair's lobes | ONEROUND's PR 11605 | least | `oneround/a-crossings-lobes-desync-at-the-least-eps-after-a-settle-reads-its-place` |
| the rod-cap sector | BOXFINISH's PR 11156 | all three | `boxfinish/two-rows-a-join-of-pairs-that-move-nothing-turned-red` |
| the loft-cut brick | BOXFINISH's PR 11156 | 1e-9, 1e-6 | the same |
| the bored triangle | red since it came, BOXFINISH's PR 11263 | 1e-6 | `boxfinish/a-bored-triangle-through-a-ball-refuses-its-sector-side-at-1e-6` |
| the leaning piece | red since it came, BYPIECE's PR 11151 | 1e-6 | `bypiece/two-band-rows-came-red-with-the-made-cells-blend` |
| the hair-off wall | red since it came, BYPIECE's PR 11151 | 1e-6 | the same |
| the clipped belly | SECTARMS' PR 10478 | least | `sectarms/two-rows-moved-when-a-corner-is-cut-clear` |
| the tipped rod | SECTARMS' PR 10478, a sound build: re-blessed | — | — |
| the near-half-turn heading | red since it came, LEVER's PR 11210 | 1e-6 | `lever/a-heading-near-half-a-turn-came-red-at-1e-6` |

Of the twelve, eleven are pinned: each new stop is one its PR does not name.
The tipped rod was pinned first and then judged: PR 10478 made its larger tip
build where it refused, and all 12 runs are sound and hold the closed form
inside a 1e-6 enclosure, so the row is re-blessed to admit them. Not from nearpoint: no nearpoint PR is
among these merges.
