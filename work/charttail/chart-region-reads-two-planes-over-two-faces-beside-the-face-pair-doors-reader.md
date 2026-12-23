---
id: chart-region-reads-two-planes-over-two-faces-beside-the-face-pair-doors-reader
kind: issue
title: chart_region's carrier_agreement reads two planes over two faces by each face's cover, beside the face-pair door's boundary reader of the same fact
status: open
opened: 2026-12-11
priority: P3
cost: E
refs: [8935]
---


Found by TOPO's lane `topo/merge-face-pair-door` (PR 8935), in review.

`crates/topo/src/chart_region.rs`, `carrier_agreement` (row
`chart_region_carrier_tilt`): reads, over both faces of a plane pair,
the larger of each point's offset off each plane, `|(p − o_a)·n_a|` and
`|(p − o_b)·n_b|`, each over the face's whole cover (`pair_cover`, its
range along each normal).

The face-pair door now reads the same fact, how far two planes part
over two faces, by the two planes' gap over the faces' boundaries
(`geom_brep::plane_gap::PlaneGap`, `FacesReach`, built from
`topo::one_record::boundary_pieces`): exact at vertices and line ends,
a curved edge by its cover. So one fact is read two ways (DESIGN
`[one-way.readings]`). They differ in two places:
- what is read: each face's points off each plane, against the gap
  between the planes;
- where: the face's whole cover, against its boundary.

PR 8935 routes `carrier_agreement`'s range arithmetic through the one
spelling (`geom_brep::extent::cover_range_from`), and leaves the reading
itself alone.

**Ask.** Decide whether the chart's honesty question reads the door's
gap over the boundary pieces. That reading is what makes a point built
on the world carrier lie on both planes. If it does, `carrier_agreement`
calls the shared reader. If it does not, say here why the two readings
answer different questions.
