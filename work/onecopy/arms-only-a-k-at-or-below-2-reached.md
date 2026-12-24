---
id: arms-only-a-k-at-or-below-2-reached
kind: issue
title: Arms that only a band of K ≤ 2 reached stand unreached now that no run admits one
status: open
opened: 2026-12-24
priority: P4
cost: M
---

Left by `ks-admitted-floor-rises-above-2`: K is admitted strictly above 2
(`geom_core::tolerance::K_FLOOR`), and each arm below is, by the
argument beside it, reached only at a band of K ≤ 2. A caller can still
hand such a band to the doors that take a `Band`, and some unit rows do,
so none is dead code to the compiler. For each: keep it as the typed
answer for a hand-built band, or retire it to the row-4 panic (DESIGN
D2) with the argument, and its test with it.

## The arms

- `sweep`'s `RevolveError::WallRadius` with `RadiusRefusal::Band`
  (`revolve/axis.rs`, the pinned start of a wall parallel to the axis).
  Its one row,
  `revolve_errors::a_wall_parallel_to_the_axis_from_a_pinned_vertex_has_no_radius`,
  ran at K = 1.5 through admission and is retired. The variant and its
  Python tag `wall_radius` remain.
- `topo`'s `WallBend::Flat` arm in `splitting/rules.rs`, after a decided
  osculation margin.
- `splitting/rules.rs`, a plane face read parallel to the plane whose
  sense reads zero: K < √2. Row
  `a_plane_face_too_short_to_read_its_sense_escalates_its_zero`; the same
  reading in `geom-brep/src/enters.rs`, row
  `a_normal_decided_parallel_reads_its_sense_through_the_nonzero_gate`.
- `geom-brep/src/dihedral.rs` `MATERIAL_PAIRING`, a decided Zero: K < √2,
  as its doc says. Rows
  `splitting/finish.rs::a_refused_pairing_ends_as_the_pairing_decision`
  and
  `tier3_tests.rs::material_reads_stop_with_their_decided_margin_and_end_as_their_decision`.
  The in-band refusal beside it is reached at any K.
- `geom-brep/src/pair_section/cylinders.rs`, `SectionError::Pinched` on
  `CcDecision::AxesMeet`: the gap is within two zeros. Its comment gives
  the argument and says that `Band::new` admits such a band. No row.
- `geom-brep/src/carrier_eq.rs`, `PlaneReachStraddle` and
  `SphereReachStraddle`: two data each Zero, their sum past the band.
  The sphere has a row in `boolean/carrier_pair.rs`, the plane none.
  (`CylReachStraddle` and
  `ConeReachStraddle` sum three, so a K under 3 reaches them.)
- `geom-brep/src/curve_pair.rs` `one_meeting_holds_one_end`: two ends
  both Zero from one meeting and past the band from each other.
- A great circle's polar rate read Zero on a circle that lies on the
  sphere: K < √2. Row
  `chart_incidence::a_class_rate_read_zero_takes_the_general_lane_unless_shown_off`.
- `boolean/sectors.rs` `bisector_zero_refusal`, read from
  `vtxfac::resolve_on_entries` and `recl::resolve_bisector_graze`.
- `boolean/factored_crossing.rs`, the definite sign of `InBisector`.
- `contain::ArcEndGaps` where every end lies at a corner (the band's own
  parting), with its arm of `validate::arc_end_clear_of_corners`.
- `geom_core::BandError::Empty` from the tolerance-coupled constructors:
  a run's K collapses no scale. `Band::new` still returns it.

`census.rs::a_far_arc_at_k_near_one_reads_its_end_where_certification_pinned_it`
runs at K = 1.001 and 1.2, and its own doc says that most of its arms are
not reached: at ε above 1e-12 the arc stands past the session box. What
it holds beyond that is a parting of `(K − 1)·zero` below rounding, which
no admitted K has.

## Looked at, and not of this class

An admitted K between 2 and the bound reaches each of these, and most
of the rows beside them stand at a lower K:

- `PlaneCylinderGapFloor`'s straddle
  (`axis_rows_read_as_one_sum::a_straddling_reach_escalates_on_the_floor`,
  which stood at K = 1.2). The far and near readings stand two swings
  apart, each swing within the zero band, so K < 3 reaches it, and the
  row stands at K = 2.1.
- `tori_coincide`'s straddle: K < 4.
- `EdgePairPose::SlantTight`: K < 2.33.
- The slack of a tie (`link::Reading::tied`): K < 3. The K = 1.4 and 1.5
  rows of `link`, `bound_side`, `vtxfac`, `recl` and `sectors` read it.

A row that wants only a narrow band to tell two levers apart
(`curve_pair/lever_rows.rs`, `star/`, `sector_shape.rs`) is not a claim
about an arm.

## The sweep

```
git grep -nP 'Band::new\([^)]*,\s*\(?(1\.[0-9]+|2(\.0)?) \*' -- 'crates/*.rs'
git grep -n 'Band::new(' -- 'crates/*.rs' | perl -ne 'print if /new\(([\d.e_-]+), ([\d.e_-]+)\)/ && ($a=$1)=~tr/_//dr>0 && ($2=~tr/_//dr) <= 2.0001*($a=~tr/_//dr)'
git grep -nE 'within twice (its|the) zero|twice its zero|K ?(<|≤) ?(√2|2\b)|√φ|crossover|K under two|K near one' -- 'crates/*.rs'
git grep -nE 'no run admits|no run.s is|which .Band::new. admits' -- 'crates/*.rs'
git grep -nE 'Straddle|data_beneath_sum' -- 'crates/*/src'                  # sums of data each read Zero
```

An arm whose argument is written nowhere is not found by these.
