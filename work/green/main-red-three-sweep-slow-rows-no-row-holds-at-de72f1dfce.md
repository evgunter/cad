---
id: main-red-three-sweep-slow-rows-no-row-holds-at-de72f1dfce
kind: issue
title: Three sweep slow rows are red on main at de72f1dfce with payloads no open row holds
status: closed
opened: 2026-12-06
closed: 2026-12-24
---


Found by BOXFINISH's constructed-loop fix pass (PR 8472), confirming
its head's sweep slow-set reds against its merge base with `origin/main`
(`de72f1dfce`): each of these is red there with the same text, and
PR 8472's diff does not reach them (it touches none of their files or
the code under them). Run: `cargo nextest run -p sweep -E
'test(=<name>)'`, opt 1, default ε.

- `a_curved_keel_in_the_plane::a_curved_keel_in_the_plane_splits_sound_and_sections_with_no_spur`:
  "the V turned -20°, its tip 0 ε off the plane, the plane's normal 1 y:
  splits: Finish(ResultNotAtRest { side: Above, findings: NotFinished {
  findings: [TiedVertexUnread { .., cause: CurveAlike }] } })".
  Rows that name the test describe other failures:
  `work/heldrecords/the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime.md`
  (a pseudomanifold failure after an `Ok` split) and
  `work/onedoor/a-planar-faces-volume-term-reads-its-unweighted-mean-vertex-so-in-band-vertices-lever-over-the-face.md`
  (a volume gap at a 0.6 ε tip).
- `a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`:
  "θ = 0.5, ρ = 0.1, the boss's vertex at 0: A ∪ B: ResultInvalid {
  findings: NotFinished { findings: [TiedVertexUnread { .., cause:
  CurveAlike }, TiedVertexUnread { .., cause: Cu…". The row naming the
  test, `work/heldrecords/a-union-touching-along-a-coincident-rim-records-only-its-vertex-pair.md`,
  is about what the union records, not this refusal.
- `section_end_poses::a_torus_section_read_square_refuses_as_the_inputs_and_its_lever_builds`
  (93 s): "h0 ab U: got Some(Join(BooleanJoin(RingHoming(Escalated {
  .., decision: Plane, escalation: Margin, diag: Indeterminate { margin:
  MarginDiag(Value(1.000000108688064e-9, ..)), .., band: Band { zero:
  1e-9, escalate: 1e-8 }, predicate: Some(\"point_…", and the same for
  `h0 ab I`. `work/orbit/the-torus-square-lever-row-reads-one-tilt-one-order.md`
  names the test for its pinned `GermSectionSpiric` stage, not this
  escalation.

The CurveAlike `TiedVertexUnread` pair (the first two) may be one cause;
not looked into.

## Closed (2026-12-24, tracker clean-up): fixed

The rim row's refusal is pinned (`work/embedcorner/a-rim-shared-along-an-arc-ties-its-ends-at-higher-order-and-the-union-refuses.md`, closed 2026-12-10), and the torus square was re-stated by PR 9006 (`main-red-a-torus-section-read-square-refuses-on-a-ring-homing-escalation-at-the-default-eps`'s closing). The keel's `CurveAlike` stop is gone: `a_curved_keel_in_the_plane_splits_sound_and_sections_with_no_spur` asks that each split finish on the lips' record, and its sister row says tier 3 hands the pair on.
