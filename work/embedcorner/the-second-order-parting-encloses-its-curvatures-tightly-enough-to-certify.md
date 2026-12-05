---
id: the-second-order-parting-encloses-its-curvatures-tightly-enough-to-certify
kind: issue
title: Spike: does the second-order parting, with its relative curvature enclosed over the walk's cells, pass the band on the plane-tangent-to-a-hole witness?
status: closed
opened: 2026-12-03
priority: P0
cost: M
refs: [a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth, the-second-order-arm-certifies-a-declared-wedge-0-edge, 8059]
branch: embedcorner/second-order-spike
closed: 2026-12-03
---

## What

Decided on PR 8059 (Ev, 2026-12-03): the parting at a tangent contact is read at second order, half
the run squared times the relative curvature passing by more than the
band, with the two curvatures decided apart. Both designers were unsure
whether enclosing the curvatures over the walk's cells is tight enough
to certify the bodies the rows name, and both asked for a spike before
the arm is built.

## The spike

A measurement lane, merging nothing. On the plane-tangent-to-a-hole
witness (`a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local`)
and on EMBEDSMOOTH's `wedge_end_doors` census bodies, at `f64` and
`Interval`: enclose κ_rel over the cells that hold the contact, at the
depths the walk reaches, and report the depth at which
½·κ_rel·run² first passes K·ε (or that it never does), against the
conceded ball √(2·K·ε/κ_rel).

The report decides how the arm is built:
- the enclosure as is;
- a tighter one (the mean-value form about the contact);
- or κ_rel taken from tier 3's fact.


## Result (2026-12-03)

Measured on `embedcorner/second-order-spike` (`d05bbd1aea`,
`measure/second-order-spike.md`). Answer (i): the per-cell enclosure as it is,
levered at tier 3's run. It suffices on every valid witness at both scalars.
The arm's row (`a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth`)
carries the numbers and the five ways an arm would refuse valid bodies.
