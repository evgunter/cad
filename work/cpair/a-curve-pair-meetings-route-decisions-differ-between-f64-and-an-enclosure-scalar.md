---
id: a-curve-pair-meetings-route-decisions-differ-between-f64-and-an-enclosure-scalar
kind: issue
title: A curve-pair meeting's route decisions differ between f64 and an enclosure scalar, so a logged caller of meet can part the two lanes' vectors
status: open
opened: 2026-12-08
priority: P1
cost: M
---

Filed by `heldrecords/census-log` (2026-12-08).

## What

`geom_brep::curve_pair::meet` logs the decisions of the route it
takes to a meeting, and that route is the scalar's. A closed-form
arm's pose polishes its roots and asks which piece a root is held on
(`pose::Polish::closest` → `Side::held`, `curve_pair_pose_held_one_piece`),
and a walk asks where a step ends and in what order its spans run
(`walk.rs`, `curve_pair_walk_held_end`, `curve_pair_walk_span_order`;
`span.rs`, `curve_pair_span_held_end`). At `Interval` the polish and
the steps land elsewhere than at `f64`, so the two lanes ask other
questions about one meeting.

Measured with the census run at every finish (the gate flip's variant
(ii), `heldrecords/census-log-base-flip-d`), on `cut_cylinder`'s `f64`
extrude leaf against its `Interval` replay: `curve_pair_pose_held_one_piece`
24 against 0, `curve_pair_span_held_end` 72 against 40,
`curve_pair_walk_held_end` 72 against 64, `curve_pair_walk_span_order`
46 against 16, every other predicate equal. The backtrace runs
`topo::census::curved::interior_meeting` → `curve_pair::meet` →
`closed` → `pose::closed` → `Polish::closest` → `Side::held`.

The census now reads its meetings off the log (ledger row F54,
`topo/src/census/curved.rs` `meet_unlogged`), whose argument is the
census's own: what it decides of a meeting reaches the node as the
finish's findings. That argument does not carry to a caller whose
meeting steers what is built.

## Owed

Whether any other logged caller of `meet` parts the two lanes' vectors
on this route, and if so whether the route's decisions belong on the
log at all. The production callers outside the census (2026-12-08):
`topo` `boolean/reduce.rs` (two sites), `boolean/slit.rs`,
`ring_path.rs` and `splitting/section_loops.rs`; `sweep`
`loft/stacking.rs`; `geom-brep` `curve_face.rs` (its edge members);
and
`step-import` `knot_split.rs` and `normalize/singularity.rs`. The
census's own sites go through `topo/src/census/curved.rs`
`meet_unlogged`, whose escalations stay on the log (F54). Not
measured: every logged `meet` caller over the corpus, `f64` against
`Interval`, with the vectors compared per predicate. The parked
`work/boxfinish/the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same.md`
is the same class from the build-record side.

## 2026-12-08 — the escalation side (PR 8751's delta review)

- **`Ok` ⇒ superseded is a blanket rule at the census.** `topo`'s
  `meet_unlogged` drops a meeting's escalations wherever `meet` returns
  `Ok` (`k_stats::unlogged_but_escalations`, F54), on the reading that
  every meeting an `Ok` reports is decided. That is measured for two
  predicates only (`curve_carrier_piece_clear_by`,
  `curve_pair_walk_held_end`); `k_stats::splice_superseded`'s doc puts
  the argument per site, and no row pins it across `meet`. A future
  curve-pair site that defaults on an escalation and still returns `Ok`
  would have it dropped silently at the census. What curve-pair owes
  is the contract: an `Ok` rests on no escalation it raised.
- **On main, `meet` splices live escalations on a clear.**
  `geom-brep/src/curve_pair/span.rs` `Span::clear_by` splices its piece
  walk's whole record (`k_stats::splice`) where the ball clears, the
  walk's in-band escalations among them, and supersedes it only where
  it does not. A clear is a decided answer, so every logged caller of
  `meet` outside the census hands the subdivision driver escalations it
  cannot act on: refining the box does not change an answer that
  already decided.

## 2026-12-23 — a logged caller parts the corpus (BOXES' axis-key unit)

`axis_projection`, driven at its nominal, is where the first item owed
is answered yes, and the parity test pins it here
(`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`;
`curve_pair_walk_held_end` Positive at `f64`, Zero at the box lane). It
parted earlier, at the narrow phase's axis set, until that was repaired.

Every walk that asks `held` there is reached from the Boolean's
reduction: `topo` `boolean/reduce.rs` `curved_face_arm`, through
`boolean/carrier_cross.rs` `read_boundary`. Both lanes ask 106 times, so
the lanes make the same calls and their steps land differently: a step
that is an end's own parameter at one lane is not at the other. Counts,
`f64` against the box lane, of every predicate that differs in the
document:

- `curve_pair_pose_held_one_piece` 30:42, `curve_pair_walk_held_end`
  177:165, `curve_pair_walk_span_order` 83:95;
- `pcurve_chart_placement` 572:580, `pcurve_chart_cut_side` 455:459,
  `pcurve_chart_radial_moving` 286:290, `pcurve_chart_orientation`
  188:192, `pcurve_cylinder_chart_axial` 188:192,
  `pcurve_cylinder_chart_incident` 192:196, `pcurve_envelope` 168:170,
  `pcurve_interval_forward` 168:170. Not traced: whether these follow
  from the walk or are a second cause.

Raised to P1: `work/attempts/a-parted-leaf-panics-once-its-known-causes-are-closed.md`
waits on it.
