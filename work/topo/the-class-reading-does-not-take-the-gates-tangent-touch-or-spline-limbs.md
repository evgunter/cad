---
id: the-class-reading-does-not-take-the-gates-tangent-touch-or-spline-limbs
kind: issue
title: The class reading takes the gate's residual and within-band readings, not the chart arm, the new pair's limbs, or the other face's reading
status: closed
opened: 2026-12-10
priority: P3
cost: E
closed: 2026-12-26
branch: sectarms/a-spline-end-on-a-plane-is-met
---


Found by the TOPO band-edge lane (branch `topo/band-edge-cert`, 2026-12-10), widened in PR 8924's review. The finding is from reading the code; no fixture shows it.

`one_record::worst_cell` (`crates/topo/src/one_record.rs`) reads each moved cell with these of the write gate's own instruments, each spelled once for the gate and the class:
- the residual at each vertex, and at every certification sample of each certified edge (`attach::edge_sample_residuals`, `crates/topo/src/attach.rs`). The edge certificate's per-sample check (`certify.rs` Check 4) reads that residual of a carried edge, and the re-chart's boundary check (`Body::edge_on_plane`) reads it of an unvouched side on a plane;
- a carried edge's stored witness, which `attach::rekeyed` keeps verbatim and Check 5 (`certify.rs` ~6290) reads against each surface of the pair;
- each certified edge whole by the edge certificate's reading of one operand (`geom_brep::edge_operand`, which `analytic_edge_limbs`, `analytic_rung3` and `tangent_witness_limb` call).

So a cell the class holds passes those readings at `Body::one_record`'s gate. The gate can still refuse a restated description by a reading the class does not take, and that refusal is typed `OneRecordUncertified` with the kernel-defect wording. `Body::one_record`'s doc and README `[topo.one-record.act]` list these readings:

- **a collapsed edge's chart arm**: `pcurve_map_residual`, `|C(t) − S(P(t))|` on the chart the act derives (`certify.rs` ~5917–5935). The class holds `C(t)`'s residual against the kept record, but not the rounding of the image `S(P(t))`;
- **a carried edge's new pair, read again whole**:
  - its transversality at the interior samples (`wedge_decided`);
  - a `TangentIntersection`'s touch (`edge_nurbs::tangent_touch_limb`) and orientation;
  - the uniqueness tube;
  - a spline carrier's composite: `analytic_edge_limbs` routes a `Curve3::Nurbs` carrier to `analytic_rung3`, which reads the operands through the same `edge_operand` and then reads the tube;
- **its reading against the edge's other face**, which the edge passed before the act. Where the act restates the description at rest (`rest_locus`) rather than carrying it, the other face is read under a description the edge did not have before.

A fixture would show one of these. Two candidates:
- a pair of strips at the band edge whose shared edge collapses onto a tilted kept chart, so that `S(P(t))`'s rounding tips the chart arm (the PR 8924 review's probes A and u1 scanned this and found none);
- a cylinder face moved onto a twin record, bounded by a tangent edge to a plane, with its touch at the band edge.

If none is reachable, close the row with that argument. If one is reachable, either the class reads that limb too, or the gate's refusal for a limb the class does not take is typed as a limit rather than a defect.

## Closed: the refusal is typed by which reading refused

A fixture shows one: a brick reaching 0.97 zeros into a cut loft's face, first
in a union, moves its side onto the cut's plane, and the one-arc proof of the
edge between that plane and the wall stops short
(`crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs`
`a_brick_moved_onto_a_cut_whose_edge_is_not_shown_one_arc_is_a_limit`). It
refused `OneRecordUncertified` as a kernel defect.

`EulerOpError::past_the_class_reading` (`crates/topo/src/one_record.rs`) now
types as a limit a refusal of how the edge's two surfaces meet
(`CertifyError::of_the_pair`: the angle, the touch, the tube), and of the
chart arm in band. Still a defect:

- a residual or a bound of one, which the class reads;
- a chart arm past the band, which no rounding of an image reaches;
- a miss against the edge's other face, which passed before the act. No pose
  shows one, and typing it a limit would hide a carrier that had moved.
