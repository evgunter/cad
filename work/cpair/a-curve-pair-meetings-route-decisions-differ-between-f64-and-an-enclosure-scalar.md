---
id: a-curve-pair-meetings-route-decisions-differ-between-f64-and-an-enclosure-scalar
kind: issue
title: "A curve-pair meeting's route decisions differ between f64 and an enclosure scalar, so a logged caller of meet can part the two lanes' vectors"
status: open
opened: 2026-12-08
priority: P2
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

The census now reads its meetings off the log (ledger row F49,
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
`meet_unlogged`, whose escalations stay on the log (F49). Not
measured: every logged `meet` caller over the corpus, `f64` against
`Interval`, with the vectors compared per predicate. The parked
`work/boxfinish/the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same.md`
is the same class from the build-record side.
