---
id: the-class-reading-does-not-take-the-gates-tangent-touch-or-spline-limbs
kind: issue
title: The class reading takes the gate's residual and within-band readings, not a tangent edge's touch or a spline carrier's composite
status: open
opened: 2026-12-10
priority: P3
cost: E
---


Found by the TOPO band-edge lane (branch `topo/band-edge-cert`, 2026-12-10). The finding is from reading the code; no fixture shows it.

`one_record::worst_cell` (`crates/topo/src/one_record.rs`) now reads each moved cell with the write gate's own instruments:
- the residual at vertices and interior certification samples, as the re-chart's boundary check (`Body::edge_on_plane`, `crates/topo/src/attach.rs`) reads them;
- each certified edge by the within-band reader at the face's locus (`geom_brep::ScalarLanes::edge_within_band`), as `geom_brep::analytic_edge_limbs` reads each analytic operand.

So a cell the class holds passes those readings at `Body::one_record`'s gate. The gate can still certify a restated description with a reading the class does not take, and a refusal there is typed `OneRecordUncertified` with the kernel-defect wording:

- **a `TangentIntersection`'s touch** (`geom_brep::edge_nurbs::tangent_touch_limb`), a separate enclosure of the pair's signed separation that is decided at ε;
- **a spline carrier's composite**: `analytic_edge_limbs` routes a `Curve3::Nurbs` carrier to `analytic_rung3`, not to the within-band reader that the class applies to every carrier;
- **a reading against the edge's other face** where the act restates the description at rest (`rest_locus`) rather than carrying it, so the other face is read under a description the edge did not have before.

A fixture would show one of these: a cylinder face moved onto a twin record, bounded by a tangent edge to a plane, with its touch at the band's edge. If none is reachable, close the row with that argument. If one is, the class reads that limb too, or the gate's refusal for a limb the class does not take is typed as a limit rather than a defect.
