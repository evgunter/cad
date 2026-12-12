---
id: the-census-cannot-settle-a-curved-edge-edge-count-on-a-splits-sliver-sides
kind: issue
title: The census cannot settle the meeting count of two curved edges on a split's sliver, graze and near-seam sides (CensusUnsupported NotCertifiable)
status: closed
opened: 2026-10-28
priority: P1
cost: M
closed: 2026-12-09
pr: 8804
branch: atrest/census-curved-edge-edge-count
---


Filed by SPLITDOOR from the tier-3′ gate measurement (`splitdoor/split-gate-3prime`, 2026-10-28), cause C. It blocks SPLITDOOR's `the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime`, which is why it is banded P1.

## What

When a split's sides are run through tier 3′, the census reports `CensusUnsupported` (ContactLane, NotCertifiable) with one of two messages:
- "the meeting reading of two curved edges could not settle a count";
- "ran past its budget".

Where it happens: sliver, graze, near-seam and apex poses. Tier 3 passes on these sides, the edges share end keys and nearly coincide, and the sides are not shown unsound.

Tests, by ε:
- **1e-9:**
  - `a_cylinder_split_just_off_its_rim_vertex::a_sliver_just_off_the_rim_vertex_builds…`;
  - `a_rigid_turn_keeps_a_slivers_volume`;
  - `a_vertex_on_a_grazing_plane::an_unresolved_section_reading_keeps_the_offsets_verdict`;
  - `section_end_poses` ×3.
- **1e-6:**
  - the rim sliver;
  - `a_plane_moved_to_a_cone_apex::a_plane_moved_to_the_apex_band_plans_the_ellipse_it_cuts`;
  - `section_end_poses` ×1.
- **1e-12:**
  - `at_1e_12_the_sliver_builds_and_its_wall_stops_at_its_floor`;
  - `m5_pr5_tilted_cut::even_crossing_belly_cut_at_interval`;
  - `section_ellipse_seam_poses` ×2;
  - `section_end_poses` ×3.

PR 5956's review saw the same refusal on a cone near-axial cut at 1e-12.

## Open

Whether the count is decidable at these poses, so the census needs more reach, or whether it is a true in-band case that should refuse as an escalation.

## Evidence: an ordinary tilted cut of a frustum (2026-12-07, HELDRECORDS `heldrecords/split-3prime-gate`)

Measured with the split's finish running the whole census over each side
(scratch `heldrecords/split-3prime-gate-measure` 21401b2af). The class
reaches past slivers, grazes and seams. A frustum revolved a full turn
about `y`, split by a tilted plane (`crates/sweep/tests/self_intersection_proves_injectivity.rs`,
`split_cone`), is one plain solid with no touch. Its side refuses at
the default ε and at 1e-6, and the census cannot settle the section's
curved edge against the wall's:

- `CensusEscalated { Indeterminate { margin [0, 2.97] }, predicate "curve_pair_pose_root_gap" }`
  in six rows (`a_cone_cut_out_through_its_base_holds_in_every_placement`
  and five siblings);
- `CensusUnsupported { MeetUnread(Unsettled(Meter "curve_pair_pose_level_arc")) }`
  in `a_split_cone_refuses_on_a_pair_holding_its_wall` (since PR 8806
  `a_split_cone_holds_through_its_wall_and_out_through_its_cap`).

The margin enclosure is wide, not in band, so this is reach, not an
escalation in band. Also seen in the same measurement:
`a_plane_near_a_needle_cones_apex` (`curve_pair_pose_basin`, default
and 1e-6); a seam split 2e-7 off tangency (`an_aimed_ray_from_far_reads_a_split_side_right`,
`curve_carrier_straddle`, escalated, default ε); the turned cylinder
sliver at 1e-12 (`a_rigid_turn_keeps_a_slivers_volume`,
`curve_pair_pose_one_curve`, escalated in band).

## Closed (2026-12-09, ATREST `atrest/census-curved-edge-edge-count`, PR 8804)

**Answer to Open:** the frustum's count was decidable, and the census
lacked reach. The cause was one site.
`geom::curves::conic::anchored_roots` took the sign of its square root
through `select_le_zero` on the slope `Q` at the arc's anchor. The
split's section arc is anchored where its residual crests, so `Q`'s
`Interval` enclosure straddles zero there. The select hulled both
sides, and each root's enclosure became most of the turn. The sign is
a choice of conditioning, not a reading, and is now
`k_stats::choose("conic_anchored_root_side", .., "F49")`. Ledger row F49
in `docs/predicate-dimension-audit.md` is the one home of why. No
tolerance or margin moved.

**Measured** with hosted `probe.yml`, slow set, under the
census-at-split scaffold (21401b2af on main 2850691e6), with and without
F49. Failing tests went from 13 to 6 at the default ε, 12 to 5 at 1e-6,
and 21 to 18 at 1e-12. No test fails with F49 that passed without it.

- **Settled at the default ε and 1e-6:** the frustum class, seven tests.
  - `a_ball_at_the_base_cuts_rim_corner_is_never_read_embedded`
  - `a_ball_through_a_cut_cones_wall_at_its_rim_corner_never_reads_embedded`
  - `a_base_tipped_through_a_cut_cones_wall_never_reads_embedded`
  - `a_cone_below_a_steep_cut_is_embedded_by_its_line_corner_alone`
  - `a_cone_cut_out_through_its_base_holds_in_every_placement`
  - `a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`
  - `a_split_cone_refuses_on_a_pair_holding_its_wall`
- **Settled at 1e-12:** the first three. The other four fail at 1e-12
  on plain main too, on findings that are not the census.
- **Pins:**
  - `a_cone_cut_out_through_its_base_holds_in_every_placement`, which
    now also checks each placed side's census;
  - `a_cone_cut_out_through_its_cap_settles_its_census_in_every_placement`;
  - `geom` `curves::conic::door_rows::roots_symmetric_about_the_anchor_read_tight_where_its_slope_straddles_zero`;
  - `geom` `curves::conic::door_rows::a_straddling_slope_encloses_every_members_roots`.

**The 2026-10-28 list, re-measured** under the same scaffold:
- **At the default ε and 1e-6, none refuses on the census, with or
  without F49.** That covers the rim sliver, the rigid turn, the
  grazing vertex's unresolved reading and `section_end_poses`; work
  since 2026-10-28 settled them.
- **At 1e-12**, those of the list that fail do so on findings that are
  not the census, or on census escalations in band. Each is identical
  without F49.

**Where each remainder lives:**
- **The needle cone's apex** (`a_needle_cone_cut_off_its_apex_lands_its_closed_forms`,
  every ε): `Unsettled(Meter "curve_pair_pose_basin")`, which F49 does
  not move. Lives at
  `work/splitdoor/tier-3-prime-cannot-settle-a-ruling-against-an-ellipse-it-ends-at-on-a-needle-cone.md`.
- **The seam split 2e-7 off tangency** (default ε only):
  `Unsettled(Tangency)` beside its in-band `curve_carrier_straddle`
  escalations. Lives at
  `work/atrest/a-seam-split-a-hair-off-tangency-refuses-its-curved-pair-on-unsettled-tangency.md`.
  At 1e-12 those poses fail instead on a pcurve's certification, which
  is main's red.
- **The turned sliver at 1e-12**
  (`a_rigid_turn_keeps_a_slivers_volume::a_turned_sliver_validates_and_measures_its_own_volume`,
  VACUOUS: all 8 splits refused). Under the scaffold its payload is
  byte-identical with and without F49 (runs 48480193183 and
  48480201193):
  - two are `ResultEscalated`, `curve_pair_pose_one_curve`, margin
    `3.55e-12` in the band `(1e-12, 1e-11)`. These are in band, already
    escalations by `work/heldrecords/a-split-side-whose-census-escalates-in-band-refuses-as-not-at-rest.md`'s
    mapping;
  - two are `ResultNotAtRest` on `Pcurve { Certify { ResidualExceeded { MapResidual } } }`;
  - four are `Join(SectionUnresolved)`, refused before any census.
  
  None is this row's. On plain main the split runs no census at its
  door.
- **Other escalations in band at 1e-12:**
  - `curve_pair_pose_one_curve`, in
    `the_side_readers_reach_bounds_a_section_arc_not_its_ellipse`;
  - `curve_pair_coplanar_sub_side`, in the pencil and flap rows.

  Each refuses `ResultEscalated`, as this row asks of an in-band case.
- **The base cut's on-grid `Interval` leg at 1e-12** reads `Embedded`
  against its `Departure` pin, on plain main too. Lives at
  `work/green/main-red-the-base-cuts-on-grid-interval-leg-reads-embedded-at-1e-12-against-its-departure-pin.md`.
- **The class** (a sign choice spelled as a hulling select, at four
  unmeasured sites). Lives at
  `work/germ/a-sign-choice-spelled-as-a-hulling-select-is-unmeasured-at-four-sites.md`.
