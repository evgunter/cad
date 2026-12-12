---
id: valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main
kind: issue
title: The verdict door reads Crosses at d below 3e-15 on valid bodies (the fillet line-arc junction boxes, row 3's six plane pairs), where main of 12-10 refused them Uncertified
status: dispatched
opened: 2026-12-12
priority: P0
cost: M
branch: embedcorner/crosses-trace
---


## Finding

Measured by designer A of the line–arc junction design fork (2026-12-12), read-only. Nothing was pushed, and the logs were in A's scratchpad.

- **Instrument:** main `61a3c92f1` with EMBEDWALK's gate-log instrument cherry-picked on top (`embedwalk/budget-remeasure-instrument`: `c35a079c5`, `e8fce50e3`, `d134adc17`).
- **What it reads:** `clearance::embedded` reports **`Crosses`** at a distance between 0 and 2.7e-15 on valid bodies:
  - `sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_the_junction_at_rest`: 12 asks;
  - `…::a_box_along_the_junction_turned`: 12 asks;
  - `…::a_box_along_an_inflection_ruling`: 20 asks.
- **Which pairs:** all Plane/Plane, on the six face pairs of `an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator` (`6v3/12v5`, `5v1/12v5`, `4v1/12v5`, `3v3/10v3`, `5v3/12v5`, `4v1/6v3`). On main `2ec87308a4` (12-10) the same asks refused `Uncertified { Departure }`.
- **A distance inside the band is reported as a crossing:** a wrong finding about a valid body.
- **A second set:** on the inflection ruling, 20 more asks read `Crosses` at d ≈ 2.28e-10, Plane/Cylinder at the cylinder `6v1`. These are forms 2 and 3 of `a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`. They are not traced.
- **Unverified suspects:** PR 8991 (`embedwalk/loft-crosses`, "the verdict door passes over a self pair its face joins within the band", merged 12-12 01:26Z) and PR 8948 (`embedwalk/radial-depth`, merged 12-11).
- **Not yet confirmed:**
  - whether the instrument's hook still asks what main's gate asks;
  - whether any finishing verb on main returns this `Crosses` to a caller (that decides whether it is a live wrong answer, and so P0).

A's stand-in for the second-order line reading (fix 1 of the design fork) turns all 44 Plane/Plane asks `Embedded`. The fix for the wrong verdict itself is the door's, and that comes first.

## Next

A trace lane: bisect between `2ec87308a4` and `61a3c92f1`, find the mechanism, and say who owns the fix.
