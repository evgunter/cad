---
id: a-corners-divider-along-the-partners-edge-in-band-refuses-the-corner
kind: issue
title: A corner divided past a half turn refuses where the dividing ray, no edge of either solid, leaves within the band of along the partner's edge
status: open
opened: 2026-12-24
priority: P0
cost: M
---


Found by the lane on `a-ball-cut-by-a-rod-combines-with-neither-again`,
2026-12-24.

## What

A cylinder of radius 1 about `y` (from -2 to 2) less a rod of radius 0.4
along `z` at `(0.3, 0.1)` builds, 11.631373. **The same rod subtracted
again refuses**:
`Escalated { decision: Coincidence(SectorSide, Moot), .. }` on
`geom_brep::EntersRead::Enters`, its margin -1.5e-6 at ε 1e-6 and 2.9e-9
at 1e-9. At 1e-12 the cylinder refuses `CurvedSectorSideUnsupported`, which
is not followed.

A ball of radius 1 at the origin, by the rod at `(0.3, 0)`, refuses the
same `SectorSide` reading at 1e-12 (margin 1.4e-12; 6.0e-12 with the rod
from 0 to 2). It builds at 1e-6 and 1e-9, where the fit's error falls in the zero
band: at that pose the answer turns on the fit's error, not on the bodies.
The rows are in
`crates/sweep/tests/a_cut_body_answers_its_own_tool_again.rs`.

## Why

The refusing call is followed in a run: `sector_overlap`,
`bounds_overlap`, `within_curve_signs`, `curve_side`, `charged_side`.
What the two bounds are is read from the pose and the code, not from the
run. The rod's wall is one face with a seam, so at a point of the seam its
sector is a half turn, and the star divides it by the ray square to the
seam (`BoundSupport::Bisector`). The hole's edge leaves the
seam along `y`, the direction of the cylinder's rulings, square to the
seam too, up to the error of the edge's fit, which is of the band's size.
So one sector's edge and the other's divider leave along each other within
the band and not within its zero, and nothing else decides whether the two
sectors overlap: they share a quarter turn whichever side the divider
falls.

The divider is no edge of either solid. The star may put it anywhere
strictly inside the sector, and a question whose answer turns on where it
lies is posed on the wrong ray.

## Done when

Both poses answer `A ∖ B` again at 1e-6, 1e-9 and 1e-12, by a
dividing ray that is not near the partner's bounds (or lies on one of
them by construction), or by an overlap read on the undivided sectors.
Past this corner the pose may meet
`the-uncut-shell-witness-reads-no-curved-face-interior`, which stopped it
in a run whose sector readings were loosened by hand.
