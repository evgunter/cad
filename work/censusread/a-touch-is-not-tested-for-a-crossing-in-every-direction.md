---
id: a-touch-is-not-tested-for-a-crossing-in-every-direction
kind: issue
title: A tangency is not tested for a gap of both signs over all directions, and only an unwritten argument says that no built case needs it
status: open
opened: 2026-12-23
priority: P3
cost: H
---

## What

`crates/topo/README.md:133` (C1) calls a touch whose gap takes both
signs interference. `contact_verify` reads the relative curvature only
across the locus's tangent, and its module doc
(`crates/topo/src/boolean/contact_verify.rs:53`) says that a gap which
is negative only in another direction passes every arm.

Read while filing, and not reviewed: no case built today seems able to
reach it.

- Along a curve on which the surfaces stay tangent, the gap and its
  gradient are both zero, so its second derivatives along the curve are
  zero too, the mixed one included. What is left is the curvature
  across, which is the one sampled.
- At a point, the records are of planes and spheres
  (`crates/topo/src/census/point.rs:36`), whose relative curvature is
  the same in every direction.

A new kind of point touch, such as a saddle on a plane, would break the
second.

It is latent: no body is known to show it, which is why this ranks below
P1.

## Done when

The argument is checked and stands on the page in place of the *Not
yet*, or the sign is decided over all directions. A new point lane owes
the test before it lands.
