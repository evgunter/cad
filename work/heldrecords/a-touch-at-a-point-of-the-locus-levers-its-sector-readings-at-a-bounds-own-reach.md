---
id: a-touch-at-a-point-of-the-locus-levers-its-sector-readings-at-a-bounds-own-reach
kind: issue
title: A glued tangency whose faces share no length of the locus levers its sector readings at a bound's own reach (stand-in)
status: open
opened: 2026-12-18
---


Found in the fix pass of PR 9565 (`heldrecords/tangent-lump-shared-run`,
2026-12-18), on the designers' probe (branch
`heldrecords/design-zero-run-A`, `PROBE_SPLIT=1`).

## What

Two glued faces whose interiors share no length of the tangent line
cross it at a point. `boolean::touch_reach_of` reads them
`geom_brep::SharedRun::NoLength`, split from a run that is Zero (two
faces sharing a length of the locus and running off it on opposite
sides). On the probe, all 152 readings that the previous head took as
Zero in sweep `sheets_part_on_slanted_rims` were this case, and all 5
rows build after the split.

The sector readings take `NoLength` down `sectors::SecondArm::OwnReach`:
each bound is read at its own reach, as before the run was read.
`GluedPairs::beside` hands no touch, so the first-order bound readings
read the bound's own departure. That is a stand-in, the same as a pair
the door kept no locus for
(`a-tangency-the-door-keeps-no-locus-for-levers-its-sector-readings-at-a-bounds-own-reach`).
The at-rest table keeps its verdict there: `contact_verify::table_extent`
reads `NoLength` as no second order along the locus, as it did.

## Owed

Lever each bound's direction at how far both faces run that way. The
remedy is a per-bound arm: min(the own face's first exit along d, the
other face's first exit along d). It is never the bound's reach. This
covers `NoLength` and the no-locus routes alike (tier 3′: "Two faces that
hold no length of the locus in common do not touch along it; they touch
at a point, and each direction off it is levered at how far both faces
run that way").
