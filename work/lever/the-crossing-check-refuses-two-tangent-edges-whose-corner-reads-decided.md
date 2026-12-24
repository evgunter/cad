---
id: the-crossing-check-refuses-two-tangent-edges-whose-corner-reads-decided
kind: issue
title: The crossing check refuses two edges that leave a shared corner tangent, where the corner's own reading decides them
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by the implementer of
`a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`
(2026-12-23), measured on `curve_pair::meet` on PR 7948's branch at f64,
ε 1e-9: two edges out of one shared end, relative curvature 0.5 per metre,
by how far the tilt's side peaks before the edges cross back. No whole body
was run.

| pair | 1e-12 | 0.25e-9 | 0.8e-9 | 2.5e-9 | 1e-7 |
|---|---|---|---|---|---|
| line/circle, circle/circle, ellipse/circle, circle/spline | silent | silent | refuses | refuses | the true crossing |
| ellipse/ellipse, line/spline, spline/spline | refuses | refuses | refuses | refuses | not reported |

- The refusal at 0.8e-9 is within ε: the end rule's band is narrowed by √2.
- The second row refuses even at 1e-12 (`curve_pair_meet_stretch`):
  `run_on_curve` takes only a line or circle partner, and a line only with a
  line or conic run.

The at-rest gate (tier 3′) asks this check, so a corner that
`crates/geom-core/README.md`, "*Two edges out of one point*", reads as
decided is refused there. The stretch before either edge stands clear is
the corner's own, and the corner has already read it.

## Done when

The check takes the corner's reading for the stretch out to its known
point, and starts past it.
