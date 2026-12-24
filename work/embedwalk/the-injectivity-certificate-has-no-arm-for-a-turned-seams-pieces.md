---
id: the-injectivity-certificate-has-no-arm-for-a-turned-seams-pieces
kind: issue
title: The self-intersection certificate reads no departure at a crease that closes at both ends, so a loft with a turned seam is Uncertified
status: open
opened: 2026-12-24
priority: P2
cost: M
---

A loft's seam that turns from convex to concave is two edges, with a
vertex where its walls lie flat (DESIGN `[topology.conventions]`). The
upper piece of one that ends on a smooth joint of the section closes at
both of its ends: at the turn, and at the joint. The certificate has no
arm for how the two walls depart from it.

**Measured** (2026-12-24, default ε). `sweep`'s
`test_support::rectangle_to_split_circle(-30.0)`, a sound body: tier 3 and
the census pass it, and it is measured, meshed, cut and exported.
`topo::clearance::embedded` at a cell depth of `DEFAULT_MAX_CELL_DEPTH`
and 65 536 pairs answers `Refused(Uncertified { shared: Edge(..), arm:
Departure })` between two neighbouring walls, at one of the four seams.

A tilted circle elbow, whose rim on a cap is parted the same way, is the
nearest neighbour
(`work/embedwalk/a-tilted-circle-elbows-cap-against-its-wall-refuses-departure-at-1e-12.md`).
