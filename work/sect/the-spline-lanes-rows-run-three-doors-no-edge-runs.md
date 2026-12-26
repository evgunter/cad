---
id: the-spline-lanes-rows-run-three-doors-no-edge-runs
kind: issue
title: The spline lanes' rows run three public doors that no edge runs, so drift between them and an edge's own door shows nowhere
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the review of PR 10717 (its first style point), and sized in the
fix pass: 61 calls in 16 files.

An edge on a spline wall is certified by `LocusCertificate::of_spline_edge`
(`crates/geom-brep/src/locus_certificate.rs`). It levers the tube by the
whole net's extent and the crossing angle by the edge's own. The public
`plane_nurbs_limbs`, `curved_nurbs_limbs` and `nurbs_pair_limbs`
(`crates/geom-brep/src/edge_nurbs.rs`, over `spline_edge_limbs`) compose
the same parts and lever both by one extent. Only tests and the doctests of
`certify::NurbsLane` call them. So the edge's rule stands in two places,
and the older rows hold the one that no edge runs: a drift between the two
would turn none of them red.

**What to do.** Take the three doors, `residual_nurbs_limbs`,
`spline_edge_limbs` and `PlaneNurbsLimbs` out, and point their rows at the
door an edge runs. What makes it more than a rename:

- the rows pass a lever of their own (`fixture_lever`), and
  `of_spline_edge` derives the tube's from the net, so a row whose subject
  is the lever needs `spline_door` or a stated reading;
- most are integration tests, and one is `topo`'s
  (`crates/topo/tests/rigid_map_near_eps_plane_nurbs.rs`), which reach no
  crate-private door: `EdgeCurve::certify`, or a `test-support` one;
- rows read `min_sin_theta`, which no certificate keeps;
- `NurbsLane`'s compile-fail doctests spell a made-up lane in the doors'
  types.

**What falls out with it**, from the same review: `spline_edge_limbs` hands
its sine out of a callback through a `Cell`, and a `SplinePair` is unpacked
again at each reader, with an `unreachable!` in `sides`, in `limbs_on` and
in `spline_crossing`. A pair that held its `Partner` and its images would
have no such arm.

**Until then** a row on an edge's own certificate belongs in
`locus_certificate`'s tests, on `of_spline_edge`.
