---
id: one-run-per-pair-is-levered-at-the-least-sine-in-a-cell
kind: issue
title: one run per pair is levered at the least sine in a cell, so a part near the shared edge where the angle is wide can refuse a valid body
status: closed
opened: 2026-12-05
closed: 2026-12-24
pr: 8537
priority: P2
cost: M
design: true
---


The embedding question levers a cell beside what two faces share at
one run for the pair (how far the narrower face runs out to where it
first ends) times the least sine of the angle between the faces over
the cell. The run's nearest part and the cell's shallowest angle need
not be at the same place: a part that stands near the shared edge
where the faces meet at a wide angle, and far from it where they meet
at a shallow one, gives a product under the band on a body whose
faces are well apart everywhere.

Found by both designers of the near-run resolution fork (2026-12-05,
`a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision`),
by reading `injective::extent_of` and `parts`. **No body is known**:
the first step is to build one (a wedge whose angle opens along its
edge, with a hole near the wide end) and read its verdict.

The cure would read the run per cell of the shared edge, and
`[topology.tiers]` says the run is "never a cell of the question's own
subdivision", so this is a design question before it is a unit.

## Parked (2026-12-24, tracker clean-up)

On `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`: it takes out the lever that this row is about. Read this row again when that lands, and close it if nothing is left of it.

## Closed (2026-12-24)

No sine is multiplied by a run, so a near part and a shallow angle at two
places make no product.
