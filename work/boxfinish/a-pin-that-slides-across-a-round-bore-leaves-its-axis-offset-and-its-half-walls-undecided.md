---
id: a-pin-that-slides-across-a-round-bore-leaves-its-axis-offset-and-its-half-walls-undecided
kind: issue
title: A pin whose axis may move across the bore's reads two unanswered questions: which way the axes stand off, and whether two half walls part
status: open
opened: 2026-12-27
priority: P1
cost: M
---

A ring's bore of radius 0.25 and a pin of radius 0.2495, both extruded, assembled, and the assembly taken by a union. The
pin's axis is off the bore's along y by a variable over ± 1e-4, a concentricity tolerance. Every member has parts that stand
clear by 0.4 mm or more. Of four leaves the two that hold zero refuse, at any width; those that do not certify. Measured at ε
1e-9, 1e-6 and 1.37e-12.

**What is open**, on a leaf that holds zero, all in the assembly:

- `topo::DepthGapRead::Across`, sixteen times on ± 1e-4, on `[0, 1e-4]`: the offset between the two axes is asked for a direction
  to aim along (`topo/src/census/depth_gap.rs`, `across`). At the nominal the axes are one, and there is none. It only
  proposes: the gap along whatever is proposed is the certificate.
- `topo::SeparatingRead::Apart`, four times, on `[-1.0002e-4, 9.998e-5]`: the offset less the pad. The two half walls that face
  away from each other part along y where the pin has moved one way, and not where it has moved the other
  (`topo/src/separating.rs`, `parted_by`).

With the pin 0.1 mm off the bore's axis along x as well, the first is gone and the second stays. A pin 10 mm under the bore
reads the same.

The `f64` records of the members 0, 1e-6, 2e-5 and ± 1e-4 are one record. So a leaf that left neither question would certify.
At 1e-9 and 1e-8 the record is longer by eight.

Main certifies the assembly alone, since nothing there asks whether its parts fit. A document that keeps that record at the
assembly's own node loses it.
