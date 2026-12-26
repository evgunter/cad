---
id: a-half-edges-row-proves-again-what-its-edge-proved
kind: issue
title: A half-edge's row on a spline wall proves again what its edge's certificate proved
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [plane-nurbs-certificate-bound-does-not-refine-with-eps]
---

`crates/geom-brep/README.md` C2 says that limbs 1 and 2 on a spline chart are
the certificate of the chart's pcurve row (Ev, PR 8918: "one proof"). There is
one reading of it (`ssi::certify::ImageOnChart`), and it is still run twice for
one edge:

- by the edge's certificate, over the carrier's whole span
  (`edge_nurbs::spline_door`, or the search that found the curve);
- by the mint, for the half-edge on that wall, which derives the image again
  and bounds it again (`FittedLane::general_image`, from
  `topo::pcurves::mint`'s `admit_general_image`).

The image function reads the carrier, the wall and the band, so for a spline
carrier the two hold one net and one bound. A closed-form carrier is imaged over
the edge's own interval at both.

**Wanted:** the second run gone. Two ways, not weighed:

- The mint reads the image and the bound that the edge's locus certificate
  holds, where its support is the row's (O5). The certificate holds one bound
  over both surfaces, so it would keep one for each chart.
- The two doors share one derivation by its support, as other readings do
  (`geom_brep::memo`).

**What the row states that the edge's limb 2 does not**, and so still owes: the
residuals at the edge's own stations, the interval that runs forward, and the
placed copy (`chart_cover::off_placement`).

An edge whose row has an exact class (`Pcurve::IsoLine`, `Pcurve::IsoArc`)
stores another image and is no part of this.
