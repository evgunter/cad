---
id: the-census-escalates-in-band-on-curved-pairs-doors-build
kind: issue
title: The census escalates in band on curved pairs the doors build (curve-pair span, pose and carrier-gap predicates), so the flipped gate refuses rows that build today
status: closed
opened: 2026-12-07
closed: 2026-12-24
priority: P2
cost: M
---

Found by the gate-flip re-measurement (`heldrecords/gate-flip-measure`, 2026-12-07; the flip and its variants are in `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).

## What

With `AtRestBody::validate` (`crates/topo/src/validate.rs`) running the
whole census (`census::census_and_certify`) and refusing every finding
inside one solid, these rows refuse `CensusEscalated { Indeterminate }`
on a curved pair, where today's gate (`census::confirm_only`) reads
nothing and they build or refuse as they pin. By predicate, variant
(ii), every ε measured:

- `curve_pair_span_past_reach_straddle` (11 rows, 1e-6 and 1e-12):
  `a_lune_on_a_cap_reads_at_its_width` ×2, `a_shallow_dome_holds_at_its_circle`
  ×2, `band_open_mixed_chain_shapes::a_kinked_junction_refuses_chain_not_g1`,
  `bisector_nodes` ×3, `shell_curved_mouth::a_dome_short_of_tangent_shells_at_its_upper_root`
  (all `crates/sweep/tests/`). One shape of it is held by
  `work/onehome/a-level-root-past-a-span-on-a-shared-stretch-escalates-the-census.md`.
- `curve_pair_pose_root_gap` (6 rows, 1e-6):
  `self_intersection_proves_injectivity`'s cut-cone rows
  (`a_cone_cut_out_through_its_base_holds_in_every_placement` and five
  more). `work/conic/a-chord-of-one-far-centred-conic-is-decided-on-two-points-each-summed-from-the-centre.md`
  holds the predicate at 1e-12 far from the origin, not this.
- `curve_pair_span_end_chord`, `curve_carrier_gap`, `curve_pair_pose_offset`
  (2 rows, every ε): `crates/topo/tests/a_doubled_line_does_not_revert.rs`
  `bricks_a_hair_apart_on_one_line_escalate_with_the_move_that_builds`,
  `a_minted_edges_in_band_gap_is_the_operands_own` (the bricks a
  hair apart; the row pins the op's escalation, the gate's comes first).
- `curve_pair_pose_one_curve` (2 rows, 1e-12):
  `session_box_reach::line_and_arc_edges_in_the_box_read_their_exact_reach`,
  `a_torus_whose_bulge_no_edge_rides_is_refused_past_the_box`.
- `pm_census_ef_curved_residual`: `band_mixed_corner_reach::the_bracket_builds_at_the_witness_sizes_and_up_to_its_real_limit`.
- `curve_pair_meet_window`: `degree1_loft_slabs::the_output_stage_merge_keeps_every_slab_wall`.

Also: `cross_solid_apart`'s two rows (`a_cube_on_its_corner_inside_a_plates_top_refuses`,
`a_wedge_footed_beside_a_plates_edge_over_its_top_refuses`) escalate
on a pair between two solids, and refuse under (ii) only because an
escalation names no pair (`census_finding_solids` answers `None`,
`work/censusread/an-escalated-census-finding-names-no-pair.md`).

## Owed

For each predicate, either the census decides the pair outside the
band for these shapes, or the escalation is the right answer and the
row that pins a build is rewritten (an in-band body refuses typed). The
flip waits on it.

## Closed (2026-12-24, tracker clean-up): moot

Its evidence is what the census refuses inside one solid under the flip's variant (ii). Ev's PR 9621 and PR 9881 rule that the flip is not built through the census: `finish` asks the embedding question (`work/embedgate/the-at-rest-gate-certifies-embedding.md`), and the census's in-solid sweeps go. The findings between two solids are `work/censusread/an-escalated-census-finding-names-no-pair.md`'s.
