# The per-decision probe, delta pass (head 7d20b2eca, before the push)

Every both-bounds decision on this unit's ground (the arm's, the wedge's, the census middle's) decided three times by an instrumented copy (never merged; one write per line, each line carrying its test's name from its process's argv): at the head's lever with the head's gap rule (the distance between the pair's rays' origins); with the prior head's rule (`200d80338`: each placed side's own offset, summed); and at the merge base's lever (`5e2916dfd`) with no gap. The base's lever: at a sector rung the star's old lever; at the cut's corner the pair's reaches unplaced; at a wedge side its own reach, and at the census's cone at an edge the whole edge from `p0` (line) or `q` (curve). Five crates (`topo`, `geom-brep`, `sweep`, `editor-core`, `step-import`), `ci` profile, `CAD_FUZZ_SEED=7942`, `--test-threads 2`. No malformed line.

## ε = 1e-9

decisions 1666912 ({'wedge': 1195430, 'rung': 316169, 'cut': 52722, 'middle': 102591}); malformed 0

head against the prior head's gap rule: 33 differ

| site | predicate | was → head | count | tests |
|---|---|---|---|---|
| wedge | `pm_census_overlap_corner_turn` | Refused → Zero | 30 | `census::arc_interiors::a_lens_across_the_band_is_never_read_apart` 27; `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug` 2; `validate::tests::a_straight_corner_beside_an_edge_answers_alike_within_the_band` 1 |
| rung | `sector_gap_row` | Refused → Zero | 1 | `sector_shape::tests::a_pair_carries_the_gap_between_its_rays` 1 |
| wedge | `sector_gap_row` | Refused → Zero | 1 | `sector_shape::tests::a_pair_carries_the_gap_between_its_rays` 1 |
| wedge | `pinch_corner_after_leaving` | Refused → Positive | 1 | `validate::tests::a_placed_side_carries_the_gap_between_its_ray_and_the_others` 1 |

head against the merge base's lever: 26 differ

| site | predicate | was → head | count | tests |
|---|---|---|---|---|
| middle | `pm_census_overlap_corner_after_leaving` | Negative → Zero | 8 | `coincident_line_wedges::a_prism_leaning_into_a_brick_refuses_the_axis_beside_its_caps` 8 |
| rung | `sector_gap_row` | Positive → Refused | 2 | `sector_shape::tests::a_pair_carries_the_gap_between_its_rays` 1; `sector_shape::tests::an_arm_placed_from_another_point_decides_past_its_gap` 1 |
| wedge | `pm_census_overlap_corner_after_leaving` | Negative → Refused | 2 | `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug` 2 |
| wedge | `pm_census_overlap_corner_before_arriving` | Negative → Refused | 2 | `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug` 2 |
| wedge | `pm_census_overlap_corner_after_leaving` | Positive → Refused | 2 | `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug` 2 |
| wedge | `pm_census_overlap_corner_before_arriving` | Positive → Refused | 2 | `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug` 2 |
| rung | `sector_reflex` | Refused → Negative | 2 | `validate::tests::a_horn_past_a_half_turn::a_horn_dipping_past_a_half_turn_reads_reflex_which_is_false` 2 |
| wedge | `pinch_corner_after_leaving` | Positive → Refused | 2 | `validate::tests::a_placed_side_carries_the_gap_between_its_ray_and_the_others` 2 |
| wedge | `sector_gap_row` | Positive → Refused | 1 | `sector_shape::tests::a_pair_carries_the_gap_between_its_rays` 1 |
| cut | `bool_fate_corner_after_leaving` | Negative → Refused | 1 | `star::corner::tests::a_placed_direction_is_read_with_its_gap` 1 |
| rung | `bool_sector_within` | Positive → Zero | 1 | `star::departure::tests::a_curved_bound_is_levered_at_its_reach_from_the_vertex` 1 |
| rung | `bool_sector_within` | Positive → Refused | 1 | `star::departure::tests::a_curved_bound_is_levered_at_its_reach_from_the_vertex` 1 |

## ε = 1e-12

decisions 1661108 ({'wedge': 1193628, 'rung': 312727, 'cut': 52266, 'middle': 102487}); malformed 0

head against the prior head's gap rule: 39 differ

| site | predicate | was → head | count | tests |
|---|---|---|---|---|
| wedge | `pm_census_overlap_corner_turn` | Refused → Zero | 36 | `census::arc_interiors::a_lens_across_the_band_is_never_read_apart` 27; `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug` 8; `validate::tests::a_straight_corner_beside_an_edge_answers_alike_within_the_band` 1 |
| rung | `sector_gap_row` | Refused → Zero | 1 | `sector_shape::tests::a_pair_carries_the_gap_between_its_rays` 1 |
| wedge | `sector_gap_row` | Refused → Zero | 1 | `sector_shape::tests::a_pair_carries_the_gap_between_its_rays` 1 |
| wedge | `pinch_corner_after_leaving` | Refused → Positive | 1 | `validate::tests::a_placed_side_carries_the_gap_between_its_ray_and_the_others` 1 |

head against the merge base's lever: 26 differ

| site | predicate | was → head | count | tests |
|---|---|---|---|---|
| middle | `pm_census_overlap_corner_after_leaving` | Negative → Zero | 8 | `coincident_line_wedges::a_prism_leaning_into_a_brick_refuses_the_axis_beside_its_caps` 8 |
| rung | `sector_gap_row` | Positive → Refused | 2 | `sector_shape::tests::a_pair_carries_the_gap_between_its_rays` 1; `sector_shape::tests::an_arm_placed_from_another_point_decides_past_its_gap` 1 |
| wedge | `pm_census_overlap_corner_after_leaving` | Negative → Refused | 2 | `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug` 2 |
| wedge | `pm_census_overlap_corner_before_arriving` | Negative → Refused | 2 | `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug` 2 |
| wedge | `pm_census_overlap_corner_after_leaving` | Positive → Refused | 2 | `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug` 2 |
| wedge | `pm_census_overlap_corner_before_arriving` | Positive → Refused | 2 | `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug` 2 |
| rung | `sector_reflex` | Refused → Negative | 2 | `validate::tests::a_horn_past_a_half_turn::a_horn_dipping_past_a_half_turn_reads_reflex_which_is_false` 2 |
| wedge | `pinch_corner_after_leaving` | Positive → Refused | 2 | `validate::tests::a_placed_side_carries_the_gap_between_its_ray_and_the_others` 2 |
| wedge | `sector_gap_row` | Positive → Refused | 1 | `sector_shape::tests::a_pair_carries_the_gap_between_its_rays` 1 |
| cut | `bool_fate_corner_after_leaving` | Negative → Refused | 1 | `star::corner::tests::a_placed_direction_is_read_with_its_gap` 1 |
| rung | `bool_sector_within` | Positive → Zero | 1 | `star::departure::tests::a_curved_bound_is_levered_at_its_reach_from_the_vertex` 1 |
| rung | `bool_sector_within` | Positive → Refused | 1 | `star::departure::tests::a_curved_bound_is_levered_at_its_reach_from_the_vertex` 1 |
