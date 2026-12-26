---
id: a-point-on-the-cut-between-two-pieces-is-on-at-neither-over-a-box
kind: issue
title: A point on the cut between two pieces is on at neither over a box, at any width
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Where a spline's foot is found over pieces (`Curve3::foot_within`, folded by
`Foot::least`, `crates/geom/src/curves/on_carrier.rs`) and the point lies
exactly where two pieces meet, the box is not on at its own foot, at any width
and at none, though the member is on at its. The search over each piece is left
open there: the residual at the shared end is zero, so the end is not shown to
be the foot, and no bracket about it lies in the piece. What is kept is a seed
that nothing admitted (`CarrierRead::Unadmitted`), and the walk may answer
(`CarrierRead::OnRestarted`). main reads the same, and it is no tie: neither foot
was found.

`CarriedComponent::witness` (`crates/geom-brep/src/pair_section.rs`) folds such
pieces, the runs of a component's tube, and takes their ends as places on the
carrier. So a site exactly on a run's cut may never be certified there by its
own foot, however small the leaf.

**What was looked at**: a zigzag cubic cut at the point, folded, at widths from
0 (a review of PR 11169, by reading and by its probes); and by reading, the
readers of `Foot::least`, of which `witness` is the one that folds pieces that
meet, and `topo`'s `passes_nearest`, which folds a spline's knot spans and
asks no certificate. No body was looked for, and none is known. The counts that
PR 11169 took over the suites say nothing of it: they count feet that a search
admitted.

**A cure to look at**: pieces that overlap by more than the box, or a foot
searched once over the hull of the consecutive pieces that hold the point.
